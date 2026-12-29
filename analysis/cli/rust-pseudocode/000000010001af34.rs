// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010001af34; symbol: delta::run

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta3run(mut a0: *mut *mut *mut *mut *mut *mut i64, mut a1: *mut [u8; 16]) // return-dupe, ternary x2
{
  let mut v1: *mut u8; // stack - 0x120 | x8
  let mut v2: bool; // tmp
  let mut v3: *mut *mut *mut *mut *mut i64; // x22
  let mut v4: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x438 | x28
  let mut v5: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x438 | stack - 0x440 | x0 | x27 | x9
  let mut v6: *mut *mut *mut *mut *mut i64; // x24
  let mut v7: i32; // stack - 0x4f0 | w23 | w8 | w9
  let mut v8: u8; // stack - 0x120 | stack - 0x5e0 | stack - 0x600 | w21 | w23 | w28 | w8
  let mut v9: bool; // tmp
  let mut v10: [u8; 16]; // q0 | ram 0x10067b548 | ram 0x10067b549 | ram 0x10067b54a | ram 0x10067b54b | ram 0x10067b54c | ram 0x10067b54d | ram 0x10067b54e | ram 0x10067b54f | ram 0x10067b550 | ram 0x10067b551 | ram 0x10067b552 | ram 0x10067b553 | ram 0x10067b554 | ram 0x10067b555 | ram 0x10067b556 | ram 0x10067b557
  let mut v11: [u8; 16]; // q1 | ram 0x10067b590 | ram 0x10067b591 | ram 0x10067b592 | ram 0x10067b593 | ram 0x10067b594 | ram 0x10067b595 | ram 0x10067b596 | ram 0x10067b597 | ram 0x10067b598 | ram 0x10067b599 | ram 0x10067b59a | ram 0x10067b59b | ram 0x10067b59c | ram 0x10067b59d | ram 0x10067b59e | ram 0x10067b59f
  let mut v12: [u8; 16]; // q0 | ram 0x10067b59c | ram 0x10067b59d | ram 0x10067b59e | ram 0x10067b59f | ram 0x10067b5a0 | ram 0x10067b5a1 | ram 0x10067b5a2 | ram 0x10067b5a3 | ram 0x10067b5a4 | ram 0x10067b5a5 | ram 0x10067b5a6 | ram 0x10067b5a7 | ram 0x10067b5a8 | ram 0x10067b5a9 | ram 0x10067b5aa | ram 0x10067b5ab
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x4b0
  let mut v14: [u8; 8]; // q0 | q1 | ram 0x100680d98 | stack - 0x111 | stack - 0x116 | stack - 0x118 | stack - 0x120 | stack - 0x1af | stack - 0x1b0 | stack - 0x2c0 | stack - 0x4f0 | w8 | x1 | x21 | x24 | x26 | x8
  let mut v15: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x10067e890 | ram 0x10067e8d0 | stack - 0x118 | stack - 0x1a0 | stack - 0x1af | stack - 0x1b0 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2c0 | stack - 0x4d8 | stack - 0x528 | stack - 0x530 | w10 | w9 | x1 | x26 | x27 | x28 | x8 | x9
  let mut v16: [u8; 16]; // tmp
  let mut v17: [u8; 16]; // stack - 0x29f
  let mut v18: [u8; 16]; // stack - 0x29f
  let mut v19: [u8; 16]; // stack - 0x29f
  let mut v20: [u8; 16]; // q0 | stack - 0x118 | stack - 0x120 | stack - 0x290 | stack - 0x2a0 | x1:x0
  let mut v21: [u8; 16]; // tmp
  let mut v22: [u8; 16]; // tmp
  let mut v23: [u8; 16]; // stack - 0x290 | stack - 0x2a8
  let mut v24: [u8; 16]; // tmp
  let mut v25: [u8; 16]; // tmp
  let mut v26: [u8; 16]; // tmp
  let mut v27: [u8; 16]; // tmp
  let mut v28: [u8; 16]; // tmp
  let mut v29: [u8; 16]; // tmp
  let mut v30: [u8; 16]; // tmp
  let mut v31: [u8; 16]; // tmp
  let mut v32: bool; // tmp
  let mut v33: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x120 | stack - 0x1c0 | stack - 0x2b8 | stack - 0x2c0 | x1 | x22 | x8 | x9
  let mut v34: u64; // s0 | stack - 0x119 | stack - 0x11b | stack - 0x11c | stack - 0x120 | stack - 0x4cc | w8
  let mut v35: [u8; 8]; // q1 | stack - 0x4d0 | w8 | x1 | x10 | x22 | x25 | x8
  let mut v36: [u8; 7]; // q0 | stack - 0x2bc | stack - 0x43c | stack - 0x440 | stack - 0x4ec | stack - 0x4ed | stack - 0x4f0 | w0 | w23 | w24 | w8 | x20 | x22 | x8
  let mut v37: u32; // stack - 0x120 | stack - 0x43c | stack - 0x440 | stack - 0x4f0 | w8
  let mut v38: u16; // stack - 0x118
  let mut v39: [u8; 16]; // q0 | q1 | stack - 0x4c0 | x1 | x28
  let mut v40: *mut [u8; 6]; // stack - 0x26f | stack - 0x538 | stack - 0x560 | w8 | x0 | x10 | x8 | x9
  let mut v41: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x138 | stack - 0x238 | stack - 0x98
  let mut v42: *mut i64; // q0 | stack - 0x119 | stack - 0x198 | stack - 0x297 | stack - 0x298 | stack - 0x2b8 | stack - 0x440 | stack - 0x620 | x0 | x1 | x20 | x22 | x23 | x24 | x28 | x8 | x9
  let mut v43: u64; // stack - 0x4f8 | x0
  let mut v44: [*mut *mut *mut *mut *mut *mut *mut i64; 2]; // stack - 0x548 | x8
  let mut v45: [u8; 8]; // d0 | q0 | q1 | stack - 0x2a0 | stack - 0x2c0 | w11 | x8
  let mut v46: *mut *mut *mut *mut *mut *mut i64; // d1 | q1 | stack - 0x110 | stack - 0x180 | stack - 0x288 | stack - 0x438 | stack - 0x608 | stack - 0xd8 | stack - 0xe0 | x1 | x10 | x21 | x22
  let mut v47: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | q1 | stack - 0x170 | stack - 0x178 | stack - 0x278 | stack - 0x628 | stack - 0xc8 | stack - 0xd0 | stack - 0xd8 | x13 | x24 | x8
  let mut v48: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x118 | stack - 0x1b8 | stack - 0x2b0 | stack - 0x2c0 | x21 | x8 | x9
  let mut v49: u8; // stack - 0x1b0
  let mut v50: [*mut *mut *mut *mut *mut *mut *mut i64; 3]; // stack - 0x278 | stack - 0x78 | x24 | x8
  let mut v51: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x118 | stack - 0x120 | stack - 0x2b8 | x0 | x21 | x22 | x24 | x28 | x8
  let mut v52: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x4c8 | w8 | x1 | x21 | x23 | x27 | x8
  let mut v53: i64; // stack - 0x80 | x26
  let mut v54: *mut u64; // stack - 0x500 | x0 | x8
  let mut v55: bool; // cy | tmpcy | w28
  let mut v56: bool; // tmpzr | zr
  let mut v57: bool; // tmpzr | w20 | w28 | w8 | zr
  let mut v58: u32; // w0 | w8 | w9
  let mut v59: *mut *mut *mut *mut *mut i64; // stack - 0x2b0 | x0 | x20 | x21 | x22 | x23 | x28
  let mut v60: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x1b8 | stack - 0x278 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x438 | stack - 0x440 | stack - 0x5e0 | stack - 0x600 | stack - 0x78 | x0 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v61: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x100 | stack - 0x110 | stack - 0x119 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x270 | stack - 0x290 | stack - 0x298 | stack - 0x2a0 | stack - 0x2b8 | stack - 0x438 | stack - 0x440 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x5c8 | stack - 0x5e8 | x0 | x1 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v62: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x280 | stack - 0x438 | stack - 0x440 | stack - 0x610 | x0 | x12 | x27 | x8 | x9
  let mut v63: u64; // x0
  let mut v64: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x118 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x278 | stack - 0x2b8 | stack - 0x438 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x5e0 | stack - 0x638 | stack - 0x680 | x0 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  let mut v65: *mut u64; // stack - 0x440 | stack - 0x4f0 | stack - 0x600 | x0 | x20 | x21 | x8 | x9
  let mut v66: u64; // stack - 0x118 | stack - 0x440 | stack - 0x4c0 | stack - 0x4d0 | stack - 0x4f0 | x0 | x1 | x2 | x22 | x24 | x27 | x28
  let mut v67: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x298 | stack - 0x440 | stack - 0x620 | x0 | x1 | x20 | x22 | x23 | x24 | x28 | x9
  let mut v68: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x2b8 | stack - 0x5e0 | stack - 0x680 | x0 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x28 | x9
  let mut v69: u8; // w1
  let mut v70: i64; // stack - 0x118 | stack - 0x120 | stack - 0x2b8 | stack - 0x440 | stack - 0x558 | stack - 0x80 | tmp_ldxn | x0 | x1 | x10 | x20 | x21 | x26 | x27 | x8 | x9
  let mut v71: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x288 | stack - 0x2a8 | stack - 0x438 | stack - 0x440 | stack - 0x608 | stack - 0x620 | stack - 0x680 | x0 | x1 | x10 | x20 | x21 | x22 | x23 | x24 | x26 | x28 | x8
  let mut v72: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x2a0 | stack - 0x438 | stack - 0x678 | x1 | x23 | x24 | x27 | x28
  let mut v73: u64; // stack - 0x120 | stack - 0x2c0 | x0 | x1 | x2 | x25 | x27
  let mut v74: u8; // w8
  let mut v75: u16; // stack - 0x118 | w8
  let mut v76: u32; // w8
  let mut v77: *mut *mut *mut *mut *mut *mut i64; // stack - 0x2b8 | x1 | x11 | x20 | x21 | x23 | x8
  let mut v78: *mut *mut *mut *mut *mut *mut i64; // stack - 0x2b8 | stack - 0x600 | x1 | x11 | x20 | x21 | x28 | x8 | x9
  let mut v79: *mut [u8; 16]; // x20 | x8
  let mut v80: u64; // x22 | x8 | x9
  let mut v81: i64; // x0 | x1 | x10 | x20 | x26 | x8 | x9
  let mut v82: u8; // w9
  let mut v83: u8; // w9
  let mut v84: u8; // stack - 0x290 | stack - 0x2b0 | stack - 0x5e8 | w12 | w9
  let mut v85: u16; // w9
  let mut v86: u32; // w9
  let mut v87: *mut u8; // stack - 0x2a8 | x0 | x8 | x9
  let mut v88: u64; // x9
  let mut v89: *mut [u8; 6]; // stack - 0x560 | x9
  let mut v90: u64; // stack - 0x2a8 | stack - 0x5e8 | x20 | x22 | x27 | x8 | x9
  let mut v91: *mut *mut *mut *mut *mut *mut *mut i64; // x10
  let mut v92: bool; // w11
  let mut v93: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v94: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v95: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v96: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v97: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v98: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v99: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v100: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v101: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x278 | stack - 0x628 | x13
  let mut v102: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v103: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v104: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v105: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v106: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v107: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v108: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v109: *mut *mut *mut *mut *mut *mut *mut i64; // x13
  let mut v110: i32; // stack - 0x4f0 | stack - 0x5e8 | w20 | w23 | w8 | w9
  let mut v111: *mut *mut *mut *mut *mut i64; // x21
  let mut v112: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1b8 | stack - 0x1c0 | stack - 0x278 | stack - 0x2b8 | stack - 0x440 | stack - 0x620 | x0 | x1 | x20 | x21 | x22 | x23 | x24 | x8
  let mut v113: *mut *mut *mut *mut *mut *mut *mut i64; // x12 | x22 | x26
  let mut v114: u8; // stack - 0x270 | stack - 0x600 | w13 | w23 | w26 | w27 | w9
  let mut v115: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x440 | stack - 0x620 | x0 | x1 | x10 | x20 | x21 | x22 | x23 | x9
  let mut v116: u32; // stack - 0x548 | w24 | w26 | w9
  let mut v117: [u8; 8]; // stack - 0x2b0 | stack - 0x2c0 | stack - 0x4d0 | x1 | x21 | x22 | x24 | x25 | x26
  let mut v118: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x2a0 | stack - 0x438 | x24 | x28
  let mut v119: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x290 | stack - 0x438 | stack - 0x440 | stack - 0x5c8 | x0 | x20 | x21 | x23 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v120: [u8; 12]; // w1:x0
  let mut v121: [u8; 12]; // w1:x0
  let mut v122: u64; // d0 | stack - 0x4d0 | stack - 0x608 | x12 | x8
  let mut v123: i64; // stack - 0x558 | x1 | x10 | x8
  let mut v124: u32; // stack - 0x26f | stack - 0x538 | stack - 0x560 | w8
  let mut v125: [u8; 3]; // stack - 0x534
  let mut v126: u64; // d0 | d1 | stack - 0x530
  let mut v127: u64; // q0 | q1 | stack - 0x528
  let mut v128: u64; // d0 | stack - 0x520 | x8
  let mut v129: u64; // q0 | stack - 0x518
  let mut v130: u64; // stack - 0x290 | stack - 0x510 | x8 | x9
  let mut v131: [u8; 9]; // stack - 0x4e8 | stack - 0x4e9 | x21
  let mut v132: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x430 | stack - 0x4e0 | x8
  let mut v133: u32; // stack - 0x28f | stack - 0x2af | stack - 0x4d8 | w10 | w8
  let mut v134: [u8; 3]; // stack - 0x4d4
  let mut v135: u64; // d1 | q0 | stack - 0x188 | stack - 0x420 | stack - 0x4a0 | stack - 0xe8 | x9
  let mut v136: u64; // q1 | stack - 0x498
  let mut v137: u64; // d0 | stack - 0x490
  let mut v138: u64; // q0 | stack - 0x488
  let mut v139: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x100 | stack - 0x1a0 | stack - 0x1b8 | stack - 0x2a8 | stack - 0x438 | stack - 0x440 | stack - 0x608 | x0 | x1 | x10 | x21 | x22 | x24 | x27 | x28 | x8 | x9
  let mut v140: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x110 | stack - 0x430 | x8 | x9
  let mut v141: *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x190 | stack - 0x428 | stack - 0xf0
  let mut v142: u64; // q0 | stack - 0x188 | stack - 0x420 | stack - 0xe8 | x9
  let mut v143: [u8; 8]; // d1 | q2 | stack - 0x28f | stack - 0x290 | stack - 0x2af | stack - 0x2b0 | stack - 0x4d4 | stack - 0x4d5 | stack - 0x4d8 | w10 | w8 | w9 | x8
  let mut v144: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | q1 | stack - 0x178 | stack - 0x180 | stack - 0x280 | stack - 0x610 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x0 | x12 | x8
  let mut v145: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | q1 | stack - 0x168 | stack - 0x170 | stack - 0x270 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x25 | x9
  let mut v146: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x168 | stack - 0x268 | stack - 0xb8 | stack - 0xc8
  let mut v147: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x160 | stack - 0x260 | stack - 0xb0 | stack - 0xc0
  let mut v148: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x158 | stack - 0x258 | stack - 0xa8 | stack - 0xb8
  let mut v149: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x150 | stack - 0x250 | stack - 0xa0 | stack - 0xb0
  let mut v150: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x148 | stack - 0x248 | stack - 0x98 | stack - 0xa8
  let mut v151: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x140 | stack - 0x240 | stack - 0x90 | stack - 0xa0 | w8 | x8
  let mut v152: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x130 | stack - 0x230 | stack - 0x90 | x8 | x9
  let mut v153: *mut u8; // stack - 0x220
  let mut v154: u64; // stack - 0x218
  let mut v155: [u8; 7]; // stack - 0x1af
  let mut v156: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x108 | stack - 0x1a8
  let mut v157: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x100 | stack - 0x1a0 | stack - 0x2a0 | stack - 0x438
  let mut v158: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | stack - 0x198 | stack - 0x298 | stack - 0x2a0 | stack - 0xf8
  let mut v159: *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | q1 | stack - 0x190 | stack - 0x290 | stack - 0x298 | stack - 0x428 | stack - 0xf0
  let mut v160: u64; // q0 | q1 | stack - 0x188 | stack - 0x288 | stack - 0x420 | stack - 0xe8 | x9
  let mut v161: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x180 | stack - 0xe0 | x10
  let mut v162: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | q1 | stack - 0x178 | stack - 0x288 | stack - 0xd8
  let mut v163: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q1 | stack - 0x170 | stack - 0x280 | stack - 0xd0
  let mut v164: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x168 | stack - 0x278 | stack - 0xc8 | x9
  let mut v165: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x160 | stack - 0x270 | stack - 0xc0
  let mut v166: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x158 | stack - 0x268 | stack - 0xb8
  let mut v167: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x150 | stack - 0x260 | stack - 0xb0
  let mut v168: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x148 | stack - 0x258 | stack - 0xa8
  let mut v169: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x140 | stack - 0x250 | stack - 0xa0
  let mut v170: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x138 | stack - 0x248 | stack - 0x98
  let mut v171: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x130 | stack - 0x240 | stack - 0x90 | x8 | x9
  let mut v172: [u8; 5]; // stack - 0x116
  let mut v173: u8; // stack - 0x111
  let mut v174: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x110 | stack - 0x1b0 | stack - 0x2c0 | stack - 0x4c8 | stack - 0x5e0 | x1 | x10 | x22 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  let mut v175: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | q1 | stack - 0x108 | stack - 0x1a8 | stack - 0x2b8 | stack - 0x440 | x23
  let mut v176: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x100 | stack - 0x1a0 | stack - 0x2b0 | stack - 0x438 | x23
  let mut v177: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | stack - 0x198 | stack - 0x2a8 | stack - 0x430 | stack - 0x4b0 | stack - 0xf8 | x8
  let mut v178: *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | q1 | stack - 0x190 | stack - 0x2a0 | stack - 0x428 | stack - 0xf0
  let mut v179: u64; // q0 | q1 | stack - 0x188 | stack - 0x298 | stack - 0x420 | stack - 0xe8 | x9
  let mut v180: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x180 | stack - 0x290 | stack - 0xe0 | x10
  let mut v181: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x178 | stack - 0x288 | stack - 0xd8
  let mut v182: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x170 | stack - 0x280 | stack - 0xd0
  let mut v183: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x168 | stack - 0x278 | stack - 0xc8
  let mut v184: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x160 | stack - 0x270 | stack - 0xc0
  let mut v185: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x158 | stack - 0x268 | stack - 0xb8
  let mut v186: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x150 | stack - 0x260 | stack - 0xb0
  let mut v187: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x148 | stack - 0x258 | stack - 0xa8
  let mut v188: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x140 | stack - 0x250 | stack - 0xa0
  let mut v189: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x138 | stack - 0x248 | stack - 0x98
  let mut v190: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x130 | stack - 0x240 | stack - 0x90 | x8 | x9
  
  v119 = &mut a1[3][8] as *mut *mut *mut *mut *mut *mut *mut i64;
  v77 = *v119;
  if v77 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
    if a1[3][3] & 1 != 0 {
      /* kuna: unstructured goto to label_10001afb8 */ panic!("kuna: unstructured goto to label_10001afb8");
    }
// label_10001b024:
    v57 = 0;
    v70 = *(&mut a1[1][8] as *mut i64);
// label_10001b090:
    if v70 != -1 {
      if *(&mut a1[2][8] as *mut i64) != 0 {
        __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v33,*(a1[2] as *mut u64),*(&mut a1[2][8] as *mut i64));
        if v33 as *mut *mut *mut *mut *mut *mut *mut i64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
          v139 = *(&mut a1[2][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
          v68 = v48 as *mut *mut *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_10001bb3c */ panic!("kuna: unstructured goto to label_10001bb3c");
        }
        v174 = CONCAT71(v155,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
        v34._7_1_ = ((v33 as u64) >> 0x38) as u8;
        v34._5_2_ = ((v33 as u64) >> 0x28) as u16;
        v34._4_1_ = ((v33 as u64) >> 0x20) as u8;
        v34._0_4_ = v33 as u32;
        v173 = ((v48 as u64) >> 0x38) as u8;
        v172 = ((v48 as u64) >> 0x10) as [u8; 5];
        v38 = v48 as u16;
        if a1[3][3] & 1 == 0 {
          v114 = a1[3][0];
          /* kuna: unstructured goto to label_10001b5f4 */ panic!("kuna: unstructured goto to label_10001b5f4");
        }
// label_10001b0f8:
        v77 = 0x2 as *mut *mut *mut *mut *mut *mut i64;
        v72 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
        v68 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
        v64 = v174;
        /* kuna: unstructured goto to label_10001b108 */ panic!("kuna: unstructured goto to label_10001b108");
      }
      v139 = core::ptr::null_mut__;
      v68 = 0x1007602d8 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_10001bb3c:
      v37._4_4_ = ((*(a1[2] as *mut u64) as u64) >> 0x20) as u32;
      v37._0_4_ = *(a1[2] as *mut u64) as u32;
      v52 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut *mut *mut *mut *mut i64;
      v35._0_8_ = &mut v37 as [u8; 8];
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,v35);
      v68 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v68,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_10001b628:
      a0[1] = v68 as *mut *mut *mut *mut *mut i64;
      *(a0 as *mut u8) = 1;
      /* kuna: unstructured goto to label_10001b64c */ panic!("kuna: unstructured goto to label_10001b64c");
    }
    v114 = a1[3][0];
    if v114 & 1 != 0 { // branch-flip
      v66 = 0;
// label_10001b0c4:
      __RNvNtCsf6Ugp14WWaS_9delta_app5paths22channel_data_directory(v14,v66);
      v68 = v51;
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&mut v34,v51,v15._0_8_);
      if v14._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v14._0_8_,1);
      }
      if v57 {
        /* kuna: unstructured goto to label_10001b0f8 */ panic!("kuna: unstructured goto to label_10001b0f8");
      }
    }
    else {
      if a1[3][1] & 1 != 0 {
        v66 = 1;
        /* kuna: unstructured goto to label_10001b0c4 */ panic!("kuna: unstructured goto to label_10001b0c4");
      }
      if a1[3][2] == 0x1 {
        v66 = 2;
        /* kuna: unstructured goto to label_10001b0c4 */ panic!("kuna: unstructured goto to label_10001b0c4");
      }
      __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v14);
      v68 = v51;
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&mut v34,v51,v15._0_8_);
      if v14._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v14._0_8_,1);
      }
      if v57 {
        /* kuna: unstructured goto to label_10001b0f8 */ panic!("kuna: unstructured goto to label_10001b0f8");
      }
      v114 = 0;
    }
// label_10001b5f4:
    v77 = ((((v70 != -1) | v114 | a1[3][1] | a1[3][2]) as u8 & 1) as u64) as *mut *mut *mut *mut *mut *mut i64;
    v72 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
    v68 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
    v64 = v174;
// label_10001b108:
    v174 = v64;
    if v72 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
      /* kuna: unstructured goto to label_10001b628 */ panic!("kuna: unstructured goto to label_10001b628");
    }
    v78 = *v119;
    if v78 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
      v61 = &mut v33 as *mut *mut *mut *mut *mut *mut *mut i64;
      v70 = v78 as i64 + 0x7fffffffffffffea;
      if v78 <= (0x8000000000000015 as *mut *mut *mut *mut *mut *mut i64) {
        v70 = 5;
      }
      v110 = v77 as i32; // branch-flip
      if 4 <= v70 {
        if v70 <= 5 {
          if v70 != 4 {
            if 0 <= (v78 as i64) {
              v78 = 0x14 as *mut *mut *mut *mut *mut *mut i64;
            }
            (*(((0x10067ad62 as *mut u16)[v78 as i64] as u64 * 4 + 0x10001ba9c) as *mut *const ()))(); // jump-as-call
            return;
          }
          v70 = *(a1[4] as *mut i64);
          v66 = *(*(&mut a1[4][8] as *mut [u8; 16]) as *mut u64);
          v114 = a1[5][8];
          v8 = a1[5][9];
          v35._0_6_ = *(&mut a1[5][10] as *mut [u8; 6]);
          if *(*a1 as *mut i64) != -1 { // branch-flip
            v87 = 0x10067bb83 as *mut u8;
            v73 = 0x23;
          }
          else {
            v61 = *(a1[6] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v73 = *(&mut a1[6][8] as *mut u64);
            if (v70 == -1 || (v114 != 0)) {
              if v70 == -1 {
                v112 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
                v84 = 0xff;
                v60 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
                v71 = v68;
// label_10001c540:
                if 3 <= v114 { // branch-flip
                  if v114 != 3 { // branch-flip
                    if v114 == 4 {
                      v45._0_8_ = 0x8000000000000004;
                      /* kuna: unstructured goto to label_10001cd20 */ panic!("kuna: unstructured goto to label_10001cd20");
                    }
                    v34._4_1_ = SUB161(v35._0_16_,3);
                    v34._1_3_ = SUB163(v35._0_16_,0);
                    v34._0_4_ = CONCAT31(v34._1_3_,v8);
                    v34._5_2_ = v35._4_2_;
                    v172 = ((v61 as u64) >> 0x18) as [u8; 5];
                    v38 = ((v61 as u64) >> 8) as u16;
                    v34._7_1_ = SUB81(v61,0);
                    v173 = v73 as u8;
                    __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCsghpBqRFaYSg_4uuid4UuidNtB5_12SpecToString14spec_to_stringCs40CL2fjZNU_5delta(v14,&mut v34);
                    v134 = SUB163(v15._0_16_,5);
                    v61 = v51;
                    v133 = v15._1_4_;
                    v84 = v15[0];
                  }
                  else {
                    v84 = v8 & 1;
                    v14._0_8_ = 0x8000000000000003;
                  }
// label_10001cd0c:
                  v45._0_8_ = v14._0_8_;
                }
                else {
                  if v114 == 0 {
                    v14._0_8_ = 0x8000000000000000;
                    /* kuna: unstructured goto to label_10001cd0c */ panic!("kuna: unstructured goto to label_10001cd0c");
                  }
                  v45._0_8_ = if v114 != 1 { 0x8000000000000002 } else { 0x8000000000000001 }; // branch-flip
                }
// label_10001cd20:
                v51 = v112;
                v14._0_8_ = 0x800000000000000c;
                v15._8_8_ = v71 as u64;
                v15._0_8_ = v60 as u64;
                v42 = v61;
                v143._1_4_ = v133;
                v143[0] = v84;
                v143._5_3_ = v134;
                v143[4] = v133._3_1_;
                v153 = _db_;
                v154 = 2;
                v34._7_1_ = 0;
                v34._5_2_ = 0;
                v34._4_1_ = 1;
                v34._0_4_ = 0x7e0408;
                __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v33,v14,_db_,2,v68,v64,v77,&mut v34);
                if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
                  v174 = CONCAT71(v155,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v173 = ((v48 as u64) >> 0x38) as u8;
                  v172 = ((v48 as u64) >> 0x10) as [u8; 5];
                  v38 = v48 as u16;
                  v34._7_1_ = ((v33 as u64) >> 0x38) as u8;
                  v34._5_2_ = ((v33 as u64) >> 0x28) as u16;
                  v34._4_1_ = ((v33 as u64) >> 0x20) as u8;
                  v34._0_4_ = v33 as u32;
                  /* kuna: unstructured goto to label_10001bd70 */ panic!("kuna: unstructured goto to label_10001bd70");
                }
                a0[1] = v48 as *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_10001cdac */ panic!("kuna: unstructured goto to label_10001cdac");
              }
              v20._0_16_ = *(&mut a1[4][8] as *mut [u8; 16]);
              v174 = SUB168(v20._0_16_,8);
              v173 = SUB161(v20._0_16_,7);
              v172 = SUB165(v20._0_16_,2);
              v38 = SUB162(v20._0_16_,0);
              v34._7_1_ = ((v70 as u64) >> 0x38) as u8;
              v34._5_2_ = ((v70 as u64) >> 0x28) as u16;
              v34._4_1_ = ((v70 as u64) >> 0x20) as u8;
              v34._0_4_ = v70 as u32;
              if v174 != core::ptr::null_mut__ { // branch-flip
                __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(v14,SUB168(v20._0_16_,0),v174);
              }
              else {
                v51 = 0x1007602d8 as *mut *mut *mut *mut *mut *mut *mut i64;
                v14._0_8_ = 0xffffffffffffffff;
              }
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs82bWklYMk3w_3std4path7PathBufNtNtNtBD_2io5error5ErrorEINtB5_7ContextB1a_B1J_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCNvCs40CL2fjZNU_5delta22current_cli_executable0EB3p_(&mut v33,v14,&mut v34);
              v84 = v82;
              if v70 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                v84 = v83;
              }
              if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                v60 = v48 as *mut *mut *mut *mut *mut *mut *mut i64;
                v112 = v33 as *mut *mut *mut *mut *mut *mut *mut i64;
                v71 = CONCAT71(v155,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_10001c540 */ panic!("kuna: unstructured goto to label_10001c540");
              }
              a0[1] = v48 as *mut *mut *mut *mut *mut i64;
              v57 = 0;
              *(a0 as *mut u8) = 1;
              v2 = 1;
              /* kuna: unstructured goto to label_10001ee70 */ panic!("kuna: unstructured goto to label_10001ee70");
            }
            v87 = 0x10067bba6 as *mut u8;
            v73 = 0x39;
          }
          a0[1] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(v87,v73) as *mut *mut *mut *mut *mut i64;
          *(a0 as *mut u8) = 1;
          if 0xfffffffffffffffe <= ((v70 - 1) as u64) { // branch-flip
            v57 = 0;
            v56 = 1;
          }
          else {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
            v57 = 0;
            v56 = 1;
          }
// label_10001e008:
          v32 = 1;
          v92 = 1;
          /* kuna: unstructured goto to label_10001f7c8 */ panic!("kuna: unstructured goto to label_10001f7c8");
        }
        if v70 == 6 {
          v13._0_16_ = a1[6];
          v135 = *(a1[7] as *mut u64);
          v136 = *(&mut a1[7][8] as *mut u64);
          v137 = *(a1[8] as *mut u64);
          v138 = *(&mut a1[8][8] as *mut u64);
          v35._0_16_ = a1[4];
          v39._0_16_ = a1[5];
          v61 = 0x10067eb58 as *mut *mut *mut *mut *mut *mut *mut i64;
          v33 = 0x10067eb58 as *mut *const ();
          v48 = 0x8 as *mut *const ();
          if *(*a1 as *mut i64) != -1 { // branch-flip
            v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
            v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
            v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
            v34._0_4_ = &mut v33 as u32;
            v66 = 0x10072c15a;
// label_10001df88:
            v173 = b'\0';
            v172 = 0x10008;
            v38 = 0xadcc;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&mut v34);
            v46._0_2_ = 0xf00;
            v143._0_8_ = 0x12;
            v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
            v21._8_8_ = 0;
            v21._0_8_ = v51 as u64;
            v14._0_16_ = v21._0_16_ << 0x40;
            a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
            *(a0 as *mut u8) = 1;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta15WorktreeCommandEBD_(v35);
          }
          else {
            if v110 == 2 {
              v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
              v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
              v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
              v34._0_4_ = &mut v33 as u32;
              v66 = 0x10072c175;
              /* kuna: unstructured goto to label_10001df88 */ panic!("kuna: unstructured goto to label_10001df88");
            }
            v78 = *(a1[4] as *mut *mut *mut *mut *mut *mut *mut i64);
            v117 = *(&mut a1[4][8] as *mut [u8; 8]);
            v60 = *(a1[5] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v4 = *(&mut a1[5][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v112 = *(a1[6] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v5 = *(&mut a1[6][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v71 = *(a1[7] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v62 = *(&mut a1[7][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v101 = *(a1[8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v114 = a1[8][8];
            v115 = (v114 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
            v80 = v78 as u64 ^ 0x8000000000000000;
            v90 = v80;
            if 0 <= (v78 as i64) {
              v90 = 5;
            }
            v67 = v112; // branch-flip
            v118 = v4;
            if 3 <= (v90 as i64) {
              if v90 == 3 {
                v78 = 0x8000000000000003 as *mut *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_10001dbb4 */ panic!("kuna: unstructured goto to label_10001dbb4");
              }
              if v90 == 4 {
                if v71 != core::ptr::null_mut__ { // branch-flip
                  __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v34,v5,v71);
                  v67 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v115 = v174;
                  if v67 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                    /* kuna: unstructured goto to label_100020958 */ panic!("kuna: unstructured goto to label_100020958");
                  }
                }
                else {
                  v61 = 0x1007602d8 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_100020958:
                  v37._4_4_ = ((v5 as u64) >> 0x20) as u32;
                  v37._0_4_ = v5 as u32;
                  v33 = &mut v37 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v48 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                  v139 = v71;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,&mut v33);
                  v61 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v61,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v67 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
                  v115 = v91;
                }
                v71 = v115;
                v115 = v112;
                if v112 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v112,1);
                  v115 = v61;
                }
                if v67 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                  v78 = ((v62 as u64 & 1) + 0x8000000000000004) as *mut *mut *mut *mut *mut *mut i64;
                  v62 = v113;
                  /* kuna: unstructured goto to label_10001dbb4 */ panic!("kuna: unstructured goto to label_10001dbb4");
                }
                if v117 == 0 {
                  /* kuna: unstructured goto to label_10001df50 */ panic!("kuna: unstructured goto to label_10001df50");
                }
                /* kuna: unstructured goto to label_10001def4 */ panic!("kuna: unstructured goto to label_10001def4");
              }
              if v5 != core::ptr::null_mut__ { // branch-flip
                __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v34,v112,v5);
                v118 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                v67 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                v61 = v174;
                if v118 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                  /* kuna: unstructured goto to label_100020a0c */ panic!("kuna: unstructured goto to label_100020a0c");
                }
              }
              else {
                v67 = 0x1007602d8 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_100020a0c:
                v37._4_4_ = ((v112 as u64) >> 0x20) as u32;
                v37._0_4_ = v112 as u32;
                v33 = &mut v37 as *mut *mut *mut *mut *mut *mut *mut i64;
                v48 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                v139 = v5;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,&mut v33);
                v67 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v67,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                v118 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
                v61 = v119;
              }
              if v4 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v112,v4,1);
              }
              if v118 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                if v78 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
                  /* kuna: unstructured goto to label_10001dbd8 */ panic!("kuna: unstructured goto to label_10001dbd8");
                }
              }
              else {
                if v78 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v78,1);
                }
                v61 = v67;
                if ((v71 as i64 + -1) as *mut u8) <= (0xfffffffffffffffd as *mut u8) {
// label_10001df40:
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v71,1);
                  v61 = v67;
                }
// label_10001df50:
                v117 = v61 as [u8; 8];
              }
              a0[1] = v117 as *mut *mut *mut *mut *mut i64;
              *(a0 as *mut u8) = 1;
            }
            else {
              v61 = v5;
              if v90 != 0 {
                if v90 == 1 {
                  v36._0_3_ = SUB43(*(&mut a1[8][9] as *mut u32),0);
                  v36._3_4_ = *(&mut a1[8][0xc] as *mut u32);
                  v78 = 0x8000000000000001 as *mut *mut *mut *mut *mut *mut i64;
                  /* kuna: unstructured goto to label_10001dbb4 */ panic!("kuna: unstructured goto to label_10001dbb4");
                }
                if v4 != core::ptr::null_mut__ { // branch-flip
                  __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v34,v60,v4);
                  v113 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v118 = v174;
                  if v113 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                    /* kuna: unstructured goto to label_1000209b0 */ panic!("kuna: unstructured goto to label_1000209b0");
                  }
                }
                else {
                  v61 = 0x1007602d8 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_1000209b0:
                  v37._4_4_ = ((v60 as u64) >> 0x20) as u32;
                  v37._0_4_ = v60 as u32;
                  v33 = &mut v37 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v48 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                  v139 = v4;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,&mut v33);
                  v61 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v61,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v113 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
                  v118 = v4;
                }
                if v117 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v117,1);
                }
                if v113 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                  v78 = 0x8000000000000002 as *mut *mut *mut *mut *mut *mut i64;
                  v60 = v61;
                  v61 = v5;
                  v115 = v112;
                  v117 = v113 as [u8; 8];
                  /* kuna: unstructured goto to label_10001dbb4 */ panic!("kuna: unstructured goto to label_10001dbb4");
                }
                if ((v112 as i64 + -1) as *mut u8) > (0xfffffffffffffffd as *mut u8) {
                  /* kuna: unstructured goto to label_10001df50 */ panic!("kuna: unstructured goto to label_10001df50");
                }
                v60 = v5;
                v117 = v112 as [u8; 8];
// label_10001def4:
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v117,1);
                /* kuna: unstructured goto to label_10001df50 */ panic!("kuna: unstructured goto to label_10001df50");
              }
              if v4 != core::ptr::null_mut__ { // branch-flip
                __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(v14,v60,v4);
                v115 = v112;
              }
              else {
                v51 = 0x1007602d8 as *mut *mut *mut *mut *mut *mut *mut i64;
                v14._0_8_ = 0xffffffffffffffff;
              }
              if v117 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v117,1);
              }
              if v14._0_8_ == 0xffffffffffffffff {
                v67 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v51) as *mut *mut *mut *mut *mut *mut *mut i64;
                v61 = v67;
                if v112 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_10001df50 */ panic!("kuna: unstructured goto to label_10001df50");
                }
                v62 = v5;
                v71 = v112;
                /* kuna: unstructured goto to label_10001df40 */ panic!("kuna: unstructured goto to label_10001df40");
              }
              v78 = 0x8000000000000000 as *mut *mut *mut *mut *mut *mut i64;
              v60 = v51;
              v117 = v14._0_8_;
              v118 = v15._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
// label_10001dbb4:
              v114 = v115 as u8;
              v40._0_7_ = SUB167(v36._0_16_,0);
              v80 = v78 as u64 & 0x7fffffffffffffff;
// label_10001dbd8:
              v125 = ((v40 as u64) >> 0x20) as [u8; 3];
              v70 = 6;
              if 0 <= (v78 as i64) {
                v80 = 6;
              }
              v124 = v40._0_4_; // branch-flip
              if 4 <= (v80 as i64) {
                if 2 <= v80 - 4 { // branch-flip
                  if v80 != 6 {
                    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_internal_error__entered_unreachable_code__thread_mounts_have_their_own_subcommandsspecify_only_one_path_or_URLorgcurrentswitchinvitecalled__Result::unwrap____on_an__Err__valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed_,0xa5,0x10075d558);
                    v77 = v78;
                    v72 = v118;
                    v119 = v61;
                    v68 = v117 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v60 = a0 as *mut *mut *mut *mut *mut *mut *mut i64;
                    /* kuna: unstructured goto to label_100021854 */ panic!("kuna: unstructured goto to label_100021854");
                  }
                  v89 = 0x10067ba3c as *mut [u8; 6];
                  v70 = 7;
                }
                else {
                  v89 = 0x10067ba37 as *mut [u8; 6];
// label_10001dc6c:
                  v70 = 5;
                }
              }
              else if 2 <= (v80 as i64) { // branch-flip
                if v80 != 2 { // branch-flip
                  v89 = 0x10067ebb8 as *mut [u8; 6];
                  v70 = 4;
                }
                else {
                  v89 = 0x10067ba2b as *mut [u8; 6];
                  v70 = 6;
                }
              }
              else {
                if v80 != 0 {
                  v89 = 0x10067ba43 as *mut [u8; 6];
                  /* kuna: unstructured goto to label_10001dc6c */ panic!("kuna: unstructured goto to label_10001dc6c");
                }
                v89 = 0x10067ba31 as *mut [u8; 6];
              }
              v15._8_8_ = v60 as u64;
              v15._0_8_ = v117;
              v42 = v67;
              v45._0_8_ = v118 as [u8; 8];
              v46 = v71;
              v143._0_8_ = v61 as [u8; 8];
              v145._0_5_ = CONCAT41(v40._0_4_,v114);
              v145 = CONCAT44(((v40 as u64) >> 0x18) as i32,v145 as u32) as *mut *mut *mut *mut *mut *mut *mut i64;
              v51 = v78 as *mut *mut *mut *mut *mut *mut *mut i64;
              v14._0_8_ = 0x8000000000000004;
              v131._1_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
              v36._0_8_ = &mut v40;
              v40 = v89;
              v123 = v70;
              v144 = v62;
              v47 = v101;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v37,0x10072c4a6,v36);
              v60 = v139;
              v70 = CONCAT44(v37._4_4_,v37 as u32);
              v37._4_4_ = 1;
              v37._0_4_ = 0x7e0408;
              __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v34,v14,v139,v140,v68,v64,v77,&mut v37);
              v64 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
              v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                v167 = v186;
                v168 = v187;
                v169 = v188;
                v170 = v189;
                v171 = v190;
                v159 = v178;
                v160 = v179;
                v161 = v180;
                v162 = v181;
                v165 = v184;
                v166 = v185;
                v163 = v182;
                v164 = v183;
                v158 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
                v157 = v176;
                v156 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
                v155 = ((v174 as u64) >> 8) as [u8; 7];
                v49 = v174 as u8;
                v33 = v64 as *mut *const ();
                v48 = v61 as *mut *const ();
                if v70 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
                }
                if v64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                  if 0x8000000000000006 <= v64 { // branch-flip
                    a0[1] = __RNvCs40CL2fjZNU_5delta17unexpected_result(_worktreecontractkeywordsquestionKEYWORDSQUESTIONMESSAGESREVISIONLOGIN_IDdatabaseDATABASEcode_r_,8) as *mut *mut *mut *mut *mut i64;
                    *(a0 as *mut u8) = 1;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(&mut v33);
                  }
                  else {
                    v147 = v165;
                    v148 = v166;
                    v149 = v167;
                    v150 = v168;
                    v151 = v169;
                    v41 = v170;
                    v152 = v171;
                    v42 = v158;
                    v45._0_8_ = v157 as [u8; 8];
                    v46 = v160 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v143._0_8_ = v159 as [u8; 8];
                    v144 = v161;
                    v47 = v162;
                    v145 = v163;
                    v146 = v164;
                    v51 = v48 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v14._0_8_ = v33 as [u8; 8];
                    v15._1_7_ = v155;
                    v15[0] = v49;
                    v15._8_8_ = v156 as u64;
                    v59 = __RNvCs40CL2fjZNU_5delta24validate_worktree_result(v40,v123,v33) as *mut *mut *mut *mut *mut i64;
                    if v59 != core::ptr::null_mut__ { // branch-flip
                      a0[1] = v59;
                      *(a0 as *mut u8) = 1;
                    }
                    else {
                      v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(0);
                      v37._4_4_ = ((v66 as u64) >> 0x20) as u32;
                      v37._0_4_ = v66 as u32;
                      v66 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&mut v37);
                      v36._0_8_ = v66 as *mut *mut [u8; 6];
                      __RNvCs40CL2fjZNU_5delta22render_worktree_result(&mut v34,v14,a1[0xc][1]);
                      v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                      v59 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut i64;
                      if v70 != -1 { // branch-flip
                        v81 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(v36,v59,v174);
                        if v81 == 0 {
                          if v70 != 0 {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v70,1);
                          }
                          v110 = *(&mut v36._0_8_[2] as *mut i32);
                          *(&mut v36._0_8_[2] as *mut i32) = v110 + -1;
                          if v110 + -1 == 0 {
                            v36._0_8_[1] = core::ptr::null_mut__;
                            __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v36._0_8_);
                          }
                          *(a0 as *mut u16) = 0;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(v14);
                          /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                        }
                        a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v81) as *mut *mut *mut *mut *mut i64;
                        *(a0 as *mut u8) = 1;
                        if v70 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v70,1);
                        }
                      }
                      else {
                        a0[1] = v59;
                        *(a0 as *mut u8) = 1;
                      }
                      v110 = *(&mut v36._0_8_[2] as *mut i32);
                      *(&mut v36._0_8_[2] as *mut i32) = v110 + -1;
                      if v110 + -1 == 0 {
                        v36._0_8_[1] = core::ptr::null_mut__;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v36._0_8_);
                      }
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(v14);
                  }
                }
                else {
                  a0[1] = __RNvCs40CL2fjZNU_5delta17unexpected_result(_worktreecontractkeywordsquestionKEYWORDSQUESTIONMESSAGESREVISIONLOGIN_IDdatabaseDATABASEcode_r_,8) as *mut *mut *mut *mut *mut i64;
                  *(a0 as *mut u8) = 1;
                }
              }
              else {
                a0[1] = v61 as *mut *mut *mut *mut *mut i64;
                *(a0 as *mut u8) = 1;
                if v70 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
                }
              }
            }
          }
          v56 = 0;
// label_10001dfe4:
          v57 = 1;
          /* kuna: unstructured goto to label_10001e008 */ panic!("kuna: unstructured goto to label_10001e008");
        }
        if v70 != 7 { // branch-flip
          if *(a1[4] as *mut i64) != -1 {
            v92 = 0;
            v32 = 1;
            /* kuna: unstructured goto to label_10001b9bc */ panic!("kuna: unstructured goto to label_10001b9bc");
          }
          v9 = 0;
          v55 = 1;
          v79 = &mut a1[4][8] as *mut [u8; 16];
          v70 = *(*v79 as *mut i64);
          v66 = *(a1[5] as *mut u64);
          if *(*a1 as *mut i64) != -1 {
            /* kuna: unstructured goto to label_10001bea0 */ panic!("kuna: unstructured goto to label_10001bea0");
          }
// label_10001b194:
          v174 = *(v79[1] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
          v34._7_1_ = ((v70 as u64) >> 0x38) as u8;
          v34._5_2_ = ((v70 as u64) >> 0x28) as u16;
          v34._4_1_ = ((v70 as u64) >> 0x20) as u8;
          v34._0_4_ = v70 as u32;
          v173 = ((v66 as u64) >> 0x38) as u8;
          v172 = ((v66 as u64) >> 0x10) as [u8; 5];
          v38 = v66 as u16;
          __RNvCs40CL2fjZNU_5delta21normalize_open_target(&mut v33,&mut v34);
          if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
            v15._9_7_ = v155;
            v15[8] = v49;
            v51 = v33 as *mut *mut *mut *mut *mut *mut *mut i64;
            v14._0_8_ = 0x8000000000000000;
            v15._0_8_ = v48 as u64;
            v45[0] = a1[0xc][0] ^ 1;
            v153 = 0x10067ebbc as *mut u8;
            v154 = 4;
            v34._7_1_ = 0;
            v34._5_2_ = 0;
            v34._4_1_ = 1;
            v34._0_4_ = 0x7e0408;
            __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v33,v14,0x10067ebbc,4,v68,v64,v77,&mut v34);
            if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
              v184 = v165;
              v185 = v166;
              v186 = v167;
              v187 = v168;
              v188 = v169;
              v189 = v170;
              v190 = v171;
              v176 = v157;
              v177 = v158 as *mut *const ();
              v178 = v159;
              v179 = v160;
              v180 = v161;
              v181 = v162;
              v182 = v163;
              v183 = v164;
              v174 = CONCAT71(v155,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
              v173 = ((v48 as u64) >> 0x38) as u8;
              v172 = ((v48 as u64) >> 0x10) as [u8; 5];
              v38 = v48 as u16;
              v34._7_1_ = ((v33 as u64) >> 0x38) as u8;
              v34._5_2_ = ((v33 as u64) >> 0x28) as u16;
              v34._4_1_ = ((v33 as u64) >> 0x20) as u8;
              v34._0_4_ = v33 as u32;
              v175 = v156 as *mut *const ();
              if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                v87 = (v33 as i64 + 0x7ffffffffffffffa) as *mut u8;
                if v33 <= (0x8000000000000005 as *mut *mut *mut *mut *mut *mut *mut i64) {
                  v87 = 0x5 as *mut u8;
                }
                if 4 <= (v87 as i64) { // branch-flip
                  if v87 != 0x4 as *mut u8 { // branch-flip
                    if v87 == 0x5 as *mut u8 {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v33);
                    }
                  }
                  else {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
                  }
                }
                else if v87 != 0x2 as *mut u8 { // branch-flip
                  if v87 == 0x3 as *mut u8 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
                  }
                }
                else {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
                }
              }
              *(a0 as *mut u16) = 0;
            }
            else {
              a0[1] = v48 as *mut *mut *mut *mut *mut i64;
              *(a0 as *mut u8) = 1;
            }
            /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
          }
          a0[1] = v48 as *mut *mut *mut *mut *mut i64;
          *(a0 as *mut u8) = 1;
        }
        else {
          v55 = 0;
          v9 = 1;
          v79 = &mut a1[4];
          v70 = *(*v79 as *mut i64);
          v66 = *(&mut a1[4][8] as *mut u64);
          if *(*a1 as *mut i64) == -1 {
            /* kuna: unstructured goto to label_10001b194 */ panic!("kuna: unstructured goto to label_10001b194");
          }
// label_10001bea0:
          a0[1] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(_specify_only_one_path_or_URLorgcurrentswitchinvitecalled__Result::unwrap____on_an__Err__valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed_,0x1c) as *mut *mut *mut *mut *mut i64;
          *(a0 as *mut u8) = 1;
          if ((v70 - 1) as u64) <= 0xfffffffffffffffd {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
          }
        }
        v32 = 1;
        v2 = 1;
        v56 = 1;
        v57 = 1;
        v92 = 1;
      }
      else {
        if v70 <= 1 {
          if v70 != 0 { // branch-flip
            v114 = a1[4][0];
            v70 = *(*a1 as *mut i64);
            v8 = a1[0xc][1];
            v59 = (v8 as u64) as *mut *mut *mut *mut *mut i64;
            if 2 <= v114 { // branch-flip
              if v114 == 2 {
                v78 = *(&mut a1[4][8] as *mut *mut *mut *mut *mut *mut *mut i64);
                v61 = *(a1[5] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
                v90 = *(&mut a1[5][8] as *mut u64);
                v33 = 0x10067b39c as *mut *const ();
                v48 = 0x9 as *mut *const ();
                if v70 != -1 { // branch-flip
                  v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                  v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                  v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                  v34._0_4_ = &mut v33 as u32;
                  v66 = 0x10072c15a;
// label_1000204c4:
                  v173 = b'\0';
                  v172 = 0x10008;
                  v38 = 0xadcc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&mut v34);
                  v46._0_2_ = 0xf00;
                  v143._0_8_ = 0x12;
                  v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v24._8_8_ = 0;
                  v24._0_8_ = v51 as u64;
                  v14._0_16_ = v24._0_16_ << 0x40;
                  a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
                  *(a0 as *mut u8) = 1;
                }
                else {
                  if v110 == 2 {
                    v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                    v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                    v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                    v34._0_4_ = &mut v33 as u32;
                    v66 = 0x10072c175;
                    /* kuna: unstructured goto to label_1000204c4 */ panic!("kuna: unstructured goto to label_1000204c4");
                  }
                  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs40CL2fjZNU_5delta(v14,v90,0,1,1);
                  v60 = v51;
                  if v14._0_8_ == 1 {
// label_100021854:
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v60,v15._0_8_);
                    v112 = v77 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v64 = v68;
                    v78 = v60 as *mut *mut *mut *mut *mut *mut i64;
// label_100021860:
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v112,v15._0_8_);
                    v68 = v64;
                    a0 = v78;
// label_10002186c:
                    v61 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b712,0x2c) as *mut *mut *mut *mut *mut *mut *mut i64;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCslVgUnQAawMN_9delta_ipc9IpcResultEECs40CL2fjZNU_5delta(&mut v33);
// label_10001c968:
                    a0[1] = v61 as *mut *mut *mut *mut *mut i64;
                    /* kuna: unstructured goto to label_10001c96c */ panic!("kuna: unstructured goto to label_10001c96c");
                  }
                  if v90 != 0 {
                    memcpy(v15._0_8_ as *mut (),v61,v90);
                  }
                  v15._8_8_ = v90;
                  v14._0_8_ = 0x8000000000000008;
                  v35._0_8_ = INSTANCE as [u8; 8];
                  __RNvCs40CL2fjZNU_5delta20request_auth_attempt(&mut v34,v14,_auth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,9,v68,v64,v77,v35);
                  v64 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v60 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                    v155 = ((v174 as u64) >> 8) as [u8; 7];
                    v49 = v174 as u8;
                    v156 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v158 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v157 = v176;
                    v160 = v179;
                    v159 = v178;
                    v161 = v180;
                    v33 = v64 as *mut *const ();
                    v48 = v60 as *mut *const ();
                    __RNvCs40CL2fjZNU_5delta19finish_auth_attempt(a0,&mut v33,v8);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v33);
                  }
                  else {
                    a0[1] = v60 as *mut *mut *mut *mut *mut i64;
                    *(a0 as *mut u8) = 1;
                  }
                }
                if v78 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                }
// label_100020590:
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v78,1);
                /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
              }
              if v114 == 3 {
                v78 = *(&mut a1[4][8] as *mut *mut *mut *mut *mut *mut *mut i64);
                v61 = *(a1[5] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
                v60 = *(&mut a1[5][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
                v33 = 0x10067b3c0 as *mut *const ();
                v48 = 0xb as *mut *const ();
                if v70 != -1 { // branch-flip
                  v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                  v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                  v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                  v34._0_4_ = &mut v33 as u32;
                  v66 = 0x10072c15a;
// label_100020538:
                  v173 = b'\0';
                  v172 = 0x10008;
                  v38 = 0xadcc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&mut v34);
                  v46._0_2_ = 0xf00;
                  v143._0_8_ = 0x12;
                  v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v25._8_8_ = 0;
                  v25._0_8_ = v51 as u64;
                  v14._0_16_ = v25._0_16_ << 0x40;
                  a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
                  *(a0 as *mut u8) = 1;
                }
                else {
                  if v110 == 2 {
                    v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                    v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                    v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                    v34._0_4_ = &mut v33 as u32;
                    v66 = 0x10072c175;
                    /* kuna: unstructured goto to label_100020538 */ panic!("kuna: unstructured goto to label_100020538");
                  }
                  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs40CL2fjZNU_5delta(v14,v60,0,1,1);
                  v112 = v51;
                  if v14._0_8_ == 1 {
                    /* kuna: unstructured goto to label_100021860 */ panic!("kuna: unstructured goto to label_100021860");
                  }
                  if v60 != core::ptr::null_mut__ {
                    memcpy(v15._0_8_ as *mut (),v61,v60 as u64);
                  }
                  v15._8_8_ = v60 as u64;
                  v14._0_8_ = 0x8000000000000009;
                  v35._0_8_ = INSTANCE as [u8; 8];
                  v66 = __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v34,v14,_auth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xb,v68,v64,v77,v35);
                  v75 = v38;
                  v64 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v112 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                    v167 = v186;
                    v168 = v187;
                    v169 = v188;
                    v170 = v189;
                    v171 = v190;
                    v159 = v178;
                    v160 = v179;
                    v161 = v180;
                    v162 = v181;
                    v165 = v184;
                    v166 = v185;
                    v163 = v182;
                    v164 = v183;
                    v158 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v157 = v176;
                    v156 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v155 = ((v174 as u64) >> 8) as [u8; 7];
                    v49 = v174 as u8;
                    v33 = v64 as *mut *const ();
                    v48 = v112 as *mut *const ();
                    if v64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                      v112 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b6e6,0x2c) as *mut *mut *mut *mut *mut *mut *mut i64;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCslVgUnQAawMN_9delta_ipc9IpcResultEECs40CL2fjZNU_5delta(&mut v33);
                      /* kuna: unstructured goto to label_10001b8bc */ panic!("kuna: unstructured goto to label_10001b8bc");
                    }
                    if v64 != 0x800000000000000c as *mut *mut *mut *mut *mut *mut *mut i64 {
                      v112 = __RNvCs40CL2fjZNU_5delta17unexpected_result(_auth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xb) as *mut *mut *mut *mut *mut *mut *mut i64;
                      if 0x8000000000000006 <= v64 { // branch-flip
                        if -0x7ffffffffffffff6 <= (v64 as i64) { // branch-flip
                          if v64 != 0x800000000000000a as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                            if v64 == 0x800000000000000b as *mut *mut *mut *mut *mut *mut *mut i64 {
                              /* kuna: unstructured goto to label_100021550 */ panic!("kuna: unstructured goto to label_100021550");
                            }
                          }
                          else {
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v48);
                          }
                        }
                        else if v64 != 0x8000000000000008 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                          if v64 == 0x8000000000000009 as *mut *mut *mut *mut *mut *mut *mut i64 {
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v48);
                          }
                        }
                        else {
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v48);
                        }
                      }
                      else {
// label_100021550:
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v33);
                      }
                      /* kuna: unstructured goto to label_10001b8bc */ panic!("kuna: unstructured goto to label_10001b8bc");
                    }
                    v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v66);
                    v36._0_8_ = v66 as *mut *mut [u8; 6];
                    v40 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v36) as *mut [u8; 6];
                    v37._4_4_ = ((v61 as u64) >> 0x20) as u32;
                    v37._0_4_ = v61 as u32;
                    v139 = v60; // branch-flip
                    if v8 & 1 != 0 {
                      v49 = v75 as u8 & 1;
                      v33 = v61 as *mut *const ();
                      v48 = v60 as *mut *const ();
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                      if v70 == 0 {
                        /* kuna: unstructured goto to label_100022380 */ panic!("kuna: unstructured goto to label_100022380");
                      }
                      v34._7_1_ = 0;
                      v34._5_2_ = 0;
                      v34._4_1_ = 0;
                      v34._0_4_ = 0x80;
                      v173 = ((v70 as u64) >> 0x38) as u8;
                      v172 = ((v70 as u64) >> 0x10) as [u8; 5];
                      v38 = v70 as u16;
                      v174 = core::ptr::null_mut__;
                      v51 = 0x10067aea8 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v14._0_8_ = &mut v34 as [u8; 8];
                      v15._0_16_ = dat_10067e8d0;
                      v19[0xf] = 0;
                      v19._0_15_ = v45._1_15_;
                      v45._0_16_ = v19._0_16_ << 8;
                      __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(&mut v34,__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,1);
                      v35._0_2_ = 0x100;
                      v52 = v14 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v70 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeReECs40CL2fjZNU_5delta(v35,_login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed_,8,&mut v33);
                      if v70 != 0 { // branch-flip
// label_1000211cc:
                        v81 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                        if v81 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v81,1);
                        }
                      }
                      else {
                        if v35[0] == 0x1 {
                          v70 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value();
                          /* kuna: unstructured goto to label_1000211cc */ panic!("kuna: unstructured goto to label_1000211cc");
                        }
                        v70 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryebECs40CL2fjZNU_5delta(v35,_cancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,9,&mut v49);
                        if v70 != 0 {
                          /* kuna: unstructured goto to label_1000211cc */ panic!("kuna: unstructured goto to label_1000211cc");
                        }
                        if (v35[0] & 1 == 0 && (v35[1] != b'\0')) {
                          v64 = v52;
                          v111 = *v52 as *mut *mut *mut *mut *mut i64;
                          v59 = (v52[3] as i64 + -1) as *mut *mut *mut *mut *mut i64;
                          v52[3] = v59 as *mut *mut *mut *mut *mut *mut i64;
                          if (*(&mut v52[4] as *mut u8) == 0x1 && (__RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(v111,__n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,1), v59 != core::ptr::null_mut__)) {
                            v3 = v64[1] as *mut *mut *mut *mut *mut i64;
                            v6 = v64[2] as *mut *mut *mut *mut *mut i64;
                            loop {
                              __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(v111,v3,v6);
                              v59 = (v59 as i64 + -1) as *mut *mut *mut *mut *mut i64;
                              if !(v59 != core::ptr::null_mut__) {
                                break;
                              }
                            }
                          }
                          __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(v111,___credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,1);
                        }
                        v70 = CONCAT17(v173,CONCAT52(v172,v38));
                        if CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) != -1 {
                          v52 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut *mut *mut *mut *mut i64;
                          v35._0_8_ = &mut v34 as [u8; 8];
                          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072bd8a,v35);
                          v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                          if v70 == 0 {
                            /* kuna: unstructured goto to label_10001f558 */ panic!("kuna: unstructured goto to label_10001f558");
                          }
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                          v117 = v14._0_8_;
                          v64 = v51;
                          if v14._0_8_ != 0xffffffffffffffff {
                            /* kuna: unstructured goto to label_10001f568 */ panic!("kuna: unstructured goto to label_10001f568");
                          }
                          /* kuna: unstructured goto to label_10001d82c */ panic!("kuna: unstructured goto to label_10001d82c");
                        }
                      }
                      v64 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v70) as *mut *mut *mut *mut *mut *mut i64;
                      v51 = v64;
                      v14._0_8_ = 0xffffffffffffffff;
// label_10001d82c:
                      a0[1] = v64 as *mut *mut *mut *mut *mut i64;
                      *(a0 as *mut u8) = 1;
// label_10001d83c:
                      v58 = *(&mut v40[2] as *mut u32);
                      *(&mut v40[2] as *mut u32) = v58 - 1;
                      if v58 - 1 == 0 {
                        *(&mut v40[1] as *mut u64) = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(v40 as *mut u64));
                      }
                    }
                    else {
                      v34._4_1_ = ((&mut v37 as u64) >> 0x20) as u8; // branch-flip
                      v34._7_1_ = ((&mut v37 as u64) >> 0x38) as u8;
                      v34._5_2_ = ((&mut v37 as u64) >> 0x28) as u16;
                      v34._0_4_ = &mut v37 as u32;
                      v66 = if v75 & 1 != 0 { 0x10072c07d } else { 0x10072c044 };
                      v173 = b'\0';
                      v172 = 0x10008;
                      v38 = 0xadcc;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,v66,&mut v34);
// label_10001f558:
                      v117 = v14._0_8_;
                      v64 = v51;
                      if v14._0_8_ == 0xffffffffffffffff {
                        /* kuna: unstructured goto to label_10001d82c */ panic!("kuna: unstructured goto to label_10001d82c");
                      }
// label_10001f568:
                      v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&mut v40,v64,v15._0_8_);
                      if v70 != 0 {
                        a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70) as *mut *mut *mut *mut *mut i64;
                        *(a0 as *mut u8) = 1;
                        if v117 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                        }
                        /* kuna: unstructured goto to label_10001d83c */ panic!("kuna: unstructured goto to label_10001d83c");
                      }
                      if v117 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                      }
                      v58 = *(&mut v40[2] as *mut u32);
                      *(&mut v40[2] as *mut u32) = v58 - 1;
                      if v58 - 1 == 0 {
                        *(&mut v40[1] as *mut u64) = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(v40 as *mut u64));
                      }
                      *(a0 as *mut u16) = 0;
                    }
                  }
                  else {
// label_10001b8bc:
                    a0[1] = v112 as *mut *mut *mut *mut *mut i64;
                    *(a0 as *mut u8) = 1;
                  }
                }
                if v78 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                }
                /* kuna: unstructured goto to label_100020590 */ panic!("kuna: unstructured goto to label_100020590");
              }
              v33 = 0x10067b3cb as *mut *const ();
              v48 = 0xb as *mut *const ();
              if v70 != -1 {
                v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                v34._0_4_ = &mut v33 as u32;
                v66 = 0x10072c15a;
// label_1000205bc:
                v173 = b'\0';
                v172 = 0x10008;
                v38 = 0xadcc;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&mut v34);
                v46._0_2_ = 0xf00;
                v143._0_8_ = 0x12;
                v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                v26._8_8_ = 0;
                v26._0_8_ = v51 as u64;
                v14._0_16_ = v26._0_16_ << 0x40;
                a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
// label_10001c96c:
                *(a0 as *mut u8) = 1;
                /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
              }
              if v110 == 2 {
                v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                v34._0_4_ = &mut v33 as u32;
                v66 = 0x10072c175;
                /* kuna: unstructured goto to label_1000205bc */ panic!("kuna: unstructured goto to label_1000205bc");
              }
              v14._0_8_ = 0x800000000000000a;
              v35._0_8_ = INSTANCE as [u8; 8];
              __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v34,v14,_auth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xb,v68,v64,v77,v35);
              v64 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
              v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v64 == 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
                /* kuna: unstructured goto to label_10001c968 */ panic!("kuna: unstructured goto to label_10001c968");
              }
              v167 = v186;
              v168 = v187;
              v169 = v188;
              v170 = v189;
              v171 = v190;
              v159 = v178;
              v160 = v179;
              v161 = v180;
              v162 = v181;
              v165 = v184;
              v166 = v185;
              v163 = v182;
              v164 = v183;
              v158 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
              v157 = v176;
              v156 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
              v155 = ((v174 as u64) >> 8) as [u8; 7];
              v49 = v174 as u8;
              v33 = v64 as *mut *const ();
              v48 = v61 as *mut *const ();
              if v64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                /* kuna: unstructured goto to label_10002186c */ panic!("kuna: unstructured goto to label_10002186c");
              }
              if v64 != 0x8000000000000008 as *mut *mut *mut *mut *mut *mut *mut i64 {
                v61 = __RNvCs40CL2fjZNU_5delta17unexpected_result(_auth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xb) as *mut *mut *mut *mut *mut *mut *mut i64;
                if 0x8000000000000006 <= v64 { // branch-flip
                  if -0x7ffffffffffffff6 <= (v64 as i64) { // branch-flip
                    if v64 != 0x800000000000000a as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                      if v64 == 0x800000000000000b as *mut *mut *mut *mut *mut *mut *mut i64 {
                        /* kuna: unstructured goto to label_100021520 */ panic!("kuna: unstructured goto to label_100021520");
                      }
                    }
                    else {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v48);
                    }
                  }
                  else {
                    if v64 == 0x8000000000000008 as *mut *mut *mut *mut *mut *mut *mut i64 {
                      /* kuna: unstructured goto to label_100020e7c */ panic!("kuna: unstructured goto to label_100020e7c");
                    }
                    if v64 == 0x8000000000000009 as *mut *mut *mut *mut *mut *mut *mut i64 {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v48);
                    }
                  }
                }
                else {
// label_100021520:
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v33);
                }
                /* kuna: unstructured goto to label_10001c968 */ panic!("kuna: unstructured goto to label_10001c968");
              }
              if v61 != 0x8000000000000000 as *mut *mut *mut *mut *mut *mut *mut i64 {
                v61 = __RNvCs40CL2fjZNU_5delta17unexpected_result(_auth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xb) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_100020e7c:
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v48);
                /* kuna: unstructured goto to label_10001c968 */ panic!("kuna: unstructured goto to label_10001c968");
              }
              v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v48));
              v37._4_4_ = ((v66 as u64) >> 0x20) as u32;
              v37._0_4_ = v66 as u32;
              v65 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&mut v37) as *mut u64;
              v36._0_8_ = v65 as *mut *mut [u8; 6];
              if v8 & 1 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                if v70 == 0 {
                  /* kuna: unstructured goto to label_100022380 */ panic!("kuna: unstructured goto to label_100022380");
                }
                v34._7_1_ = 0;
                v34._5_2_ = 0;
                v34._4_1_ = 0;
                v34._0_4_ = 0x80;
                v173 = ((v70 as u64) >> 0x38) as u8;
                v172 = ((v70 as u64) >> 0x10) as [u8; 5];
                v38 = v70 as u16;
                v174 = core::ptr::null_mut__;
                v51 = 0x10067aea8 as *mut *mut *mut *mut *mut *mut *mut i64;
                v14._0_8_ = &mut v34 as [u8; 8];
                v15._0_16_ = dat_10067e890;
                v17[0xf] = 0;
                v17._0_15_ = v45._1_15_;
                v45._0_16_ = v17._0_16_ << 8;
                v64 = __RINvXNvCslVgUnQAawMN_9delta_ipcs11_1__NtB5_10AuthStatusNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB1N_15PrettyFormatterEECs40CL2fjZNU_5delta(0x10067b5b0,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                if v64 != core::ptr::null_mut__ { // branch-flip
                  v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                  if v70 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                  }
// label_100021194:
                  v64 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v64) as *mut *mut *mut *mut *mut *mut i64;
                }
                else {
                  v61 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v64 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v61 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                    /* kuna: unstructured goto to label_100021194 */ panic!("kuna: unstructured goto to label_100021194");
                  }
                  v155 = ((v174 as u64) >> 8) as [u8; 7];
                  v49 = v174 as u8;
                  v51 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut *mut *mut *mut *mut i64;
                  v14._0_8_ = &mut v33 as [u8; 8];
                  v33 = v61 as *mut *const ();
                  v48 = v64 as *mut *const ();
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v35,0x10072bd8a,v14);
                  if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v33,1);
                  }
                  v117 = v35._0_8_;
                  v64 = v52;
                  if v35._0_8_ != 0xffffffffffffffff {
                    v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(v36,v52,v39._0_8_);
                    if v70 != 0 {
                      /* kuna: unstructured goto to label_100020fc8 */ panic!("kuna: unstructured goto to label_100020fc8");
                    }
                    if v117 != 0 {
                      /* kuna: unstructured goto to label_10001ef84 */ panic!("kuna: unstructured goto to label_10001ef84");
                    }
                    /* kuna: unstructured goto to label_10001ef94 */ panic!("kuna: unstructured goto to label_10001ef94");
                  }
                }
                a0[1] = v64 as *mut *mut *mut *mut *mut i64;
                *(a0 as *mut u8) = 1;
// label_1000211a8:
                v110 = *(&mut v65[2] as *mut i32);
                *(&mut v65[2] as *mut i32) = v110 + -1;
                if v110 + -1 == 0 {
                  v65[1] = 0;
                  __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                }
                /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2c,1) as *mut *mut *mut *mut *mut *mut i64;
              if v64 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1000223b0 */ panic!("kuna: unstructured goto to label_1000223b0");
              }
              v11[0xc] = s_10067ae99[0x703];
              v11[0xd] = s_10067ae99[0x704];
              v11[0xe] = s_10067ae99[0x705];
              v11[0xf] = s_10067ae99[0x706];
              v11[0] = s_10067ae99[0x6f7];
              v11[1] = s_10067ae99[0x6f8];
              v11[2] = s_10067ae99[0x6f9];
              v11[3] = s_10067ae99[0x6fa];
              v11[4] = s_10067ae99[0x6fb];
              v11[5] = s_10067ae99[0x6fc];
              v11[6] = s_10067ae99[0x6fd];
              v11[7] = s_10067ae99[0x6fe];
              v11[8] = s_10067ae99[0x6ff];
              v11[9] = s_10067ae99[0x700];
              v11[10] = s_10067ae99[0x701];
              v11[0xb] = s_10067ae99[0x702];
              *v64 = s_10067ae99._1767_8_ as *mut *mut *mut *mut *mut *mut i64;
              v64[1] = s_10067ae99._1775_8_ as *mut *mut *mut *mut *mut *mut i64;
              *(&mut v64[2] as *mut [u8; 16]) = v11._0_16_;
              v12[4] = s_10067ae99[0x707];
              v12[5] = s_10067ae99[0x708];
              v12[6] = s_10067ae99[0x709];
              v12[7] = s_10067ae99[0x70a];
              v12[8] = s_10067ae99[0x70b];
              v12[9] = s_10067ae99[0x70c];
              v12[10] = s_10067ae99[0x70d];
              v12[0xb] = s_10067ae99[0x70e];
              v12[0xc] = s_10067ae99[0x70f];
              v12[0xd] = s_10067ae99[0x710];
              v12[0xe] = s_10067ae99[0x711];
              v12[0xf] = s_10067ae99[0x712];
              v12[0] = s_10067ae99[0x703];
              v12[1] = s_10067ae99[0x704];
              v12[2] = s_10067ae99[0x705];
              v12[3] = s_10067ae99[0x706];
              *((v64 as i64 + 0x1c) as *mut [u8; 16]) = v12._0_16_;
              v117 = 0x2c;
              v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(v36,v64,0x2c);
              if v70 != 0 {
// label_100020fc8:
                a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70) as *mut *mut *mut *mut *mut i64;
                *(a0 as *mut u8) = 1;
                if v117 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                }
                v65 = v36._0_8_ as *mut u64;
                /* kuna: unstructured goto to label_1000211a8 */ panic!("kuna: unstructured goto to label_1000211a8");
              }
// label_10001ef84:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
// label_10001ef94:
              v110 = *(&mut v36._0_8_[2] as *mut i32);
              *(&mut v36._0_8_[2] as *mut i32) = v110 + -1;
              if v110 + -1 == 0 {
                v36._0_8_[1] = core::ptr::null_mut__;
                __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v36._0_8_);
              }
// label_10001efb4:
              *(a0 as *mut u16) = 0;
            }
            else {
              if v114 != 0 {
                v114 = a1[4][2];
                v84 = a1[4][3];
                v33 = 0x10067b3b6 as *mut *const ();
                v48 = 0xa as *mut *const ();
                if v70 != -1 { // branch-flip
                  v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                  v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                  v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                  v34._0_4_ = &mut v33 as u32;
                  v66 = 0x10072c15a;
// label_100020674:
                  v173 = b'\0';
                  v172 = 0x10008;
                  v38 = 0xadcc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&mut v34);
                  v46._0_2_ = 0xf00;
                  v143._0_8_ = 0x12;
                  v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v28._8_8_ = 0;
                  v28._0_8_ = v51 as u64;
                  v14._0_16_ = v28._0_16_ << 0x40;
                  a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
                }
                else {
                  if v110 == 2 {
                    v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                    v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                    v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                    v34._0_4_ = &mut v33 as u32;
                    v66 = 0x10072c175;
                    /* kuna: unstructured goto to label_100020674 */ panic!("kuna: unstructured goto to label_100020674");
                  }
                  v60 = v64;
                  if a1[4][1] & 1 != 0 {
                    v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio5stdin();
                    v37._4_4_ = ((v66 as u64) >> 0x20) as u32;
                    v37._0_4_ = v66 as u32;
                    v66 = __RNvMs1_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_5Stdin4lock(&mut v37);
                    v52._0_1_ = v69 & 1;
                    v35._0_8_ = v66 as [u8; 8];
                    __RNvNtNtCs82bWklYMk3w_3std2io5stdio5stdin();
                    if isatty(0) != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v87 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x6c,1) as *mut u8;
                      v20._0_16_ = v143._0_16_;
                      if v87 != core::ptr::null_mut__ {
                        *(&mut v87[0x40] as *mut u64) = s_10067ae99._1533_8_;
                        *(&mut v87[0x48] as *mut u64) = s_10067ae99._1541_8_;
                        *(&mut v87[0x50] as *mut u64) = s_10067ae99._1549_8_;
                        *(&mut v87[0x58] as *mut u64) = CONCAT44(s_10067ae99._1561_4_,s_10067ae99._1557_4_);
                        *(&mut v87[0x5c] as *mut u64) = CONCAT44(s_10067ae99._1565_4_,s_10067ae99._1561_4_);
                        *(&mut v87[100] as *mut u64) = s_10067ae99._1569_8_;
                        *(v87 as *mut u64) = s_10067ae99._1469_8_;
                        *(&mut v87[8] as *mut u64) = s_10067ae99._1477_8_;
                        *(&mut v87[0x10] as *mut u64) = s_10067ae99._1485_8_;
                        *(&mut v87[0x18] as *mut u64) = s_10067ae99._1493_8_;
                        *(&mut v87[0x20] as *mut [u8; 16]) = s_10067ae99._1501_16_;
                        *(&mut v87[0x30] as *mut [u8; 16]) = s_10067ae99._1517_16_;
                        v143._0_8_ = 0x12;
                        v23._0_16_ = v143._0_16_;
                        v46._2_6_ = SUB166(v20._0_16_,10);
                        v143._0_9_ = SUB169(v23._0_16_,0);
                        v46._1_1_ = 0xf;
                        v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                        v45._0_8_ = 0x6c;
                        v143._0_9_ = 0x12 as [u8; 9];
                        v15._8_8_ = v87 as u64;
                        v15._0_8_ = 0x6c;
                        v29._8_8_ = 0;
                        v29._0_8_ = v51 as u64;
                        v14._0_16_ = v29._0_16_ << 0x40;
                        v59 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
                        /* kuna: unstructured goto to label_100020e54 */ panic!("kuna: unstructured goto to label_100020e54");
                      }
                      /* kuna: unstructured goto to label_100022398 */ panic!("kuna: unstructured goto to label_100022398");
                    }
                    v33 = core::ptr::null_mut__;
                    v48 = 0x1 as *mut *const ();
                    v155 = 0;
                    v49 = 0;
                    v51 = 0x10075d4e8 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v14._0_8_ = v35 as [u8; 8];
                    v15._8_8_ = 0x4001;
                    v15._0_8_ = 0x4001;
                    v20._0_16_ = __RINvNtCs82bWklYMk3w_3std2io19default_read_to_endINtNtNtCs8Mbv00yxnRz_4core2io4util4TakeQDNtB2_4ReadEL_EECs40CL2fjZNU_5delta(v14,&mut v33,0);
                    if SUB168(v20._0_16_,0) & 1 != 0 {
                      v59 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(SUB168(v20._0_16_,8),_reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0x1e) as *mut *mut *mut *mut *mut i64;
                      if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v33,1);
                      }
// label_100020e54:
                      v70 = -1;
                      v117 = v35._0_8_;
// label_100020e60:
                      if v52 as u8 & 1 == 0 {
                        if (dat_1007e0400 & 0x7fffffffffffffff != 0 && (__RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0)) {
                          *((v117 as i64 + 8) as *mut u8) = 1;
                        }
                      }
                      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(v117 as *mut u64));
                      if v70 != -1 {
                        /* kuna: unstructured goto to label_10001d51c */ panic!("kuna: unstructured goto to label_10001d51c");
                      }
                      a0[1] = v59;
                      *(a0 as *mut u8) = 1;
                      /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                    }
                    if 0x4000 < CONCAT71(v155,v49) {
                      v34._7_1_ = 0;
                      v34._5_2_ = 0;
                      v34._4_1_ = 1;
                      v34._0_4_ = 0x67eb40;
                      v173 = b'\0';
                      v172 = 0x10064;
                      v38 = 0xb080;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,0x10072c021,&mut v34);
                      v46._0_2_ = 0xf00;
                      v143._0_8_ = 0x12;
                      v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v30._8_8_ = 0;
                      v30._0_8_ = v51 as u64;
                      v14._0_16_ = v30._0_16_ << 0x40;
                      v59 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
                      v70 = -1;
// label_10001ca88:
                      if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v33,1);
                      }
                      v117 = v35._0_8_;
                      /* kuna: unstructured goto to label_100020e60 */ panic!("kuna: unstructured goto to label_100020e60");
                    }
                    v51 = CONCAT71(v155,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v14._0_8_ = v48 as [u8; 8];
                    v15._0_16_ = ZEXT816(0);
                    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc15AuthCredentialsECs40CL2fjZNU_5delta(&mut v34,v14);
                    v60 = v174;
                    v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                    v111 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut i64;
                    if v70 == -1 {
                      v59 = __RNCNvCs40CL2fjZNU_5delta18decode_credentials0B3_(v111) as *mut *mut *mut *mut *mut i64;
                      v60 = v64;
                      /* kuna: unstructured goto to label_10001ca88 */ panic!("kuna: unstructured goto to label_10001ca88");
                    }
                    v61 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v59 = v111;
                    if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs40CL2fjZNU_5delta(v111,v174),8) != 0 {
                      /* kuna: unstructured goto to label_10001ca88 */ panic!("kuna: unstructured goto to label_10001ca88");
                    }
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v87 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x35,1) as *mut u8;
                    if v87 != core::ptr::null_mut__ {
                      *(v87 as *mut u64) = s_10067ae99._1679_8_;
                      *(&mut v87[8] as *mut u64) = s_10067ae99._1687_8_;
                      *(&mut v87[0x10] as *mut [u8; 16]) = s_10067ae99._1695_16_;
                      v10[0xd] = s_10067ae99[0x6bc];
                      v10[0xe] = s_10067ae99[0x6bd];
                      v10[0xf] = s_10067ae99[0x6be];
                      v10[0] = s_10067ae99[0x6af];
                      v10[1] = s_10067ae99[0x6b0];
                      v10[2] = s_10067ae99[0x6b1];
                      v10[3] = s_10067ae99[0x6b2];
                      v10[4] = s_10067ae99[0x6b3];
                      v10[5] = s_10067ae99[0x6b4];
                      v10[6] = s_10067ae99[0x6b5];
                      v10[7] = s_10067ae99[0x6b6];
                      v10[8] = s_10067ae99[0x6b7];
                      v10[9] = s_10067ae99[0x6b8];
                      v10[10] = s_10067ae99[0x6b9];
                      v10[0xb] = s_10067ae99[0x6ba];
                      v10[0xc] = s_10067ae99[0x6bb];
                      *(&mut v87[0x20] as *mut [u8; 16]) = v10._0_16_;
                      *(&mut v87[0x2d] as *mut u64) = CONCAT53(s_10067ae99._1727_5_,s_10067ae99._1724_3_);
                      v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v45._0_8_ = 0x35;
                      v46._0_2_ = 0xf00;
                      v143._0_8_ = 0x12;
                      v15._8_8_ = v87 as u64;
                      v15._0_8_ = 0x35;
                      v31._8_8_ = 0;
                      v31._0_8_ = v51 as u64;
                      v14._0_16_ = v31._0_16_ << 0x40;
                      v59 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
                      if v70 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v70,1);
                      }
                      v70 = -1;
                      /* kuna: unstructured goto to label_10001ca88 */ panic!("kuna: unstructured goto to label_10001ca88");
                    }
                    /* kuna: unstructured goto to label_1000223a4 */ panic!("kuna: unstructured goto to label_1000223a4");
                  }
                  v70 = -1;
// label_10001d51c:
                  v20._0_16_ = v45._0_16_;
                  v15._8_8_ = v60 as u64;
                  v15._0_8_ = v59 as u64;
                  v42._0_1_ = (v70 == -1) & (v114 ^ 1);
                  v45._0_8_ = v61 as [u8; 8];
                  v42._2_6_ = SUB166(v20._0_16_,10);
                  v42._1_1_ = (v70 == -1) & v84 ^ 1;
                  v51 = v70 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v14._0_8_ = 0x8000000000000007;
                  v35._0_8_ = INSTANCE as [u8; 8];
                  __RNvCs40CL2fjZNU_5delta20request_auth_attempt(&mut v34,v14,_auth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,10,v68,v64,v77,v35);
                  v64 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                    v155 = ((v174 as u64) >> 8) as [u8; 7];
                    v49 = v174 as u8;
                    v156 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v158 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v157 = v176;
                    v160 = v179;
                    v159 = v178;
                    v161 = v180;
                    v33 = v64 as *mut *const ();
                    v48 = v61 as *mut *const ();
                    __RNvCs40CL2fjZNU_5delta19finish_auth_attempt(a0,&mut v33,v8);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v33);
                    /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                  }
                  a0[1] = v61 as *mut *mut *mut *mut *mut i64;
                }
                *(a0 as *mut u8) = 1;
                /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
              }
              v33 = 0x10067b3d6 as *mut *const ();
              v48 = 0xb as *mut *const ();
              if v70 != -1 { // branch-flip
                v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                v34._0_4_ = &mut v33 as u32;
                v66 = 0x10072c15a;
// label_100020618:
                v173 = b'\0';
                v172 = 0x10008;
                v38 = 0xadcc;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&mut v34);
                v46._0_2_ = 0xf00;
                v143._0_8_ = 0x12;
                v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
                v27._8_8_ = 0;
                v27._0_8_ = v51 as u64;
                v14._0_16_ = v27._0_16_ << 0x40;
                a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
              }
              else {
                if v110 == 2 {
                  v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                  v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                  v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                  v34._0_4_ = &mut v33 as u32;
                  v66 = 0x10072c175;
                  /* kuna: unstructured goto to label_100020618 */ panic!("kuna: unstructured goto to label_100020618");
                }
                v14._0_8_ = 0x8000000000000006;
                v36._0_8_ = INSTANCE as *mut *mut [u8; 6];
                __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v34,v14,_auth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xb,v68,v64,v77,v36);
                v64 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
                v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                if v64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
                  v167 = v186;
                  v168 = v187;
                  v169 = v188;
                  v170 = v189;
                  v171 = v190;
                  v159 = v178;
                  v160 = v179;
                  v161 = v180;
                  v162 = v181;
                  v165 = v184;
                  v166 = v185;
                  v163 = v182;
                  v164 = v183;
                  v158 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v157 = v176;
                  v156 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v155 = ((v174 as u64) >> 8) as [u8; 7];
                  v49 = v174 as u8;
                  v33 = v64 as *mut *const ();
                  v48 = v61 as *mut *const ();
                  if v64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                    v64 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b73e,0x2c) as *mut *mut *mut *mut *mut *mut *mut i64;
                    /* kuna: unstructured goto to label_10001b994 */ panic!("kuna: unstructured goto to label_10001b994");
                  }
                  if v64 != 0x8000000000000008 as *mut *mut *mut *mut *mut *mut *mut i64 {
                    v61 = __RNvCs40CL2fjZNU_5delta17unexpected_result(_auth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xb) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v87 = (v64 as i64 + 0x7ffffffffffffffa) as *mut u8;
                    if v64 <= (0x8000000000000005 as *mut *mut *mut *mut *mut *mut *mut i64) {
                      v87 = 0x5 as *mut u8;
                    }
                    if 4 <= (v87 as i64) { // branch-flip
                      if v87 != 0x4 as *mut u8 { // branch-flip
                        if v87 == 0x5 as *mut u8 {
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v33);
                        }
                      }
                      else {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v48);
                      }
                    }
                    else if v87 != 0x2 as *mut u8 { // branch-flip
                      if v87 == 0x3 as *mut u8 {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v48);
                      }
                    }
                    else {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v48);
                    }
                    /* kuna: unstructured goto to label_10001bdfc */ panic!("kuna: unstructured goto to label_10001bdfc");
                  }
                  v139 = v176;
                  v140 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v141 = v178;
                  v37._4_4_ = ((v175 as u64) >> 0x20) as u32;
                  v37._0_4_ = v175 as u32;
                  v142 = v179;
                  v64 = v174;
                  if v61 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                    /* kuna: unstructured goto to label_10001b994 */ panic!("kuna: unstructured goto to label_10001b994");
                  }
                  v39._8_8_ = v176 as u64;
                  v39._0_8_ = v175 as u64;
                  v13._8_8_ = v178 as u64;
                  v13._0_8_ = v177 as u64;
                  v135 = v179;
                  v52 = v174;
                  v35._0_8_ = v61 as [u8; 8];
                  if v8 & 1 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                    if v70 == 0 {
                      /* kuna: unstructured goto to label_100022380 */ panic!("kuna: unstructured goto to label_100022380");
                    }
                    v34._7_1_ = 0;
                    v34._5_2_ = 0;
                    v34._4_1_ = 0;
                    v34._0_4_ = 0x80;
                    v173 = ((v70 as u64) >> 0x38) as u8;
                    v172 = ((v70 as u64) >> 0x10) as [u8; 5];
                    v38 = v70 as u16;
                    v174 = core::ptr::null_mut__;
                    v51 = 0x10067aea8 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v14._0_8_ = &mut v34 as [u8; 8];
                    v15._0_16_ = dat_10067e890;
                    v18[0xf] = 0;
                    v18._0_15_ = v45._1_15_;
                    v45._0_16_ = v18._0_16_ << 8;
                    v64 = __RINvXNvCslVgUnQAawMN_9delta_ipcs11_1__NtB5_10AuthStatusNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB1N_15PrettyFormatterEECs40CL2fjZNU_5delta(v35,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                    if v64 == core::ptr::null_mut__ {
                      v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                      v64 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                      if v70 == -1 {
                        /* kuna: unstructured goto to label_1000213ec */ panic!("kuna: unstructured goto to label_1000213ec");
                      }
                      v37._4_4_ = ((v70 as u64) >> 0x20) as u32;
                      v37._0_4_ = v34 as u32;
                      v140 = v174;
                      v51 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut *mut *mut *mut *mut i64;
                      v14._0_8_ = &mut v37 as [u8; 8];
                      v139 = v64;
                      v64 = __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v33,0x10072bd8a,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                      v70 = CONCAT44(v37._4_4_,v37 as u32);
                      if v70 == 0 {
                        /* kuna: unstructured goto to label_100021280 */ panic!("kuna: unstructured goto to label_100021280");
                      }
                      v64 = v139;
                      v64 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v70,1) as *mut *mut *mut *mut *mut *mut *mut i64; // crossjump-dupe
                      /* kuna: unstructured goto to label_100021280 */ panic!("kuna: unstructured goto to label_100021280");
                    }
                    v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                    if v70 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                    }
// label_1000213ec:
                    v61 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v64) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_1000213f4:
                    a0[1] = v61 as *mut *mut *mut *mut *mut i64;
                    *(a0 as *mut u8) = 1;
// label_100021404:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(v35);
                    /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                  }
                  v90 = v61 as u64 ^ 0x8000000000000000;
                  if b'\0' <= v173 {
                    v90 = 3;
                  }
                  if 2 <= (v90 as i64) {
                    if v90 != 2 { // branch-flip
                      if v90 != 3 {
                        if v177 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                          v33 = v13 as *mut *mut *mut *mut *mut *mut *mut i64;
                          v51 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta as *mut *mut *mut *mut *mut *mut *mut i64;
                          v14._0_8_ = &mut v33 as [u8; 8];
                          v15._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
                          v15._0_8_ = &mut v52 as u64;
                          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v34,0x10072be2e,v14);
                        }
                        else {
                          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut v52);
                        }
                        v66 = 0x10072c0d1;
                        /* kuna: unstructured goto to label_100021260 */ panic!("kuna: unstructured goto to label_100021260");
                      }
                      v37._4_4_ = ((v35 as u64) >> 0x20) as u32;
                      v37._0_4_ = v35 as u32;
                      v1 = &mut v39[8];
                      v34._7_1_ = ((v1 as u64) >> 0x38) as u8;
                      v34._5_2_ = ((v1 as u64) >> 0x28) as u16;
                      v34._4_1_ = ((v1 as u64) >> 0x20) as u8;
                      v34._0_4_ = v1 as u32;
                      v51 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta as *mut *mut *mut *mut *mut *mut *mut i64;
                      v14._0_8_ = &mut v37 as [u8; 8];
                      v15._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta as u64;
                      v15._0_8_ = &mut v34 as u64;
                      v64 = __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v33,0x10072c0b0,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                    }
                    else {
                      if v177 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                        v33 = v13 as *mut *mut *mut *mut *mut *mut *mut i64;
                        v51 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta as *mut *mut *mut *mut *mut *mut *mut i64;
                        v14._0_8_ = &mut v33 as [u8; 8];
                        v15._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
                        v15._0_8_ = &mut v52 as u64;
                        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v34,0x10072be2e,v14);
                      }
                      else {
                        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut v52);
                      }
                      v66 = 0x10072c09d;
// label_100021260:
                      v51 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut *mut *mut *mut *mut i64;
                      v14._0_8_ = &mut v34 as [u8; 8];
                      v64 = __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v33,v66,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                      v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                      if v70 != 0 {
                        v64 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                        v64 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v70,1) as *mut *mut *mut *mut *mut *mut *mut i64;
                      }
                    }
// label_100021280:
                    v61 = v48 as *mut *mut *mut *mut *mut *mut *mut i64;
                    if v33 as *mut *mut *mut *mut *mut *mut *mut i64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                      /* kuna: unstructured goto to label_1000213f4 */ panic!("kuna: unstructured goto to label_1000213f4");
                    }
                    v66 = CONCAT71(v155,v49);
                    v60 = v33 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_100021294:
                    v73 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v64);
                    v14._0_8_ = v73 as [u8; 8];
                    v73 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v14);
                    v34._7_1_ = ((v73 as u64) >> 0x38) as u8;
                    v34._5_2_ = ((v73 as u64) >> 0x28) as u16;
                    v34._4_1_ = ((v73 as u64) >> 0x20) as u8;
                    v34._0_4_ = v73 as u32;
                    v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&mut v34,v61,v66);
                    if v70 != 0 { // branch-flip
                      a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70) as *mut *mut *mut *mut *mut i64;
                      *(a0 as *mut u8) = 1;
                      v65 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut u64;
                      v110 = *(&mut v65[2] as *mut i32);
                      *(&mut v65[2] as *mut i32) = v110 + -1;
                      if v110 + -1 == 0 {
                        v65[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                      }
                    }
                    else {
                      v65 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut u64;
                      v110 = *(&mut v65[2] as *mut i32);
                      *(&mut v65[2] as *mut i32) = v110 + -1;
                      if v110 + -1 == 0 {
                        v65[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                      }
                      *((a0 as i64 + 1) as *mut bool) = v35._0_8_ != 0x8000000000000002;
                      *(a0 as *mut u8) = 0;
                    }
                    if v60 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v60,1);
                    }
                    /* kuna: unstructured goto to label_100021404 */ panic!("kuna: unstructured goto to label_100021404");
                  }
                  if v90 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut *mut *mut *mut *mut *mut *mut i64;
                    if v64 == core::ptr::null_mut__ {
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                    }
                    *(&mut v64[1] as *mut u32) = 0xa2e6e69;
                    *v64 = dat_10067b618;
                    v66 = 0xc;
                    v33 = 0xc as *mut *const ();
                    v48 = v64 as *mut *const ();
                    v155 = 0;
                    v49 = 0xc;
                    v60 = 0xc as *mut *mut *mut *mut *mut *mut *mut i64;
                    v61 = v64;
                    /* kuna: unstructured goto to label_100021294 */ panic!("kuna: unstructured goto to label_100021294");
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,1) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v64 != core::ptr::null_mut__ {
                    *v64 = dat_10067b5e8;
                    v64[1] = dat_10067b5f0;
                    v64[2] = dat_10067b5f8;
                    v64[3] = dat_10067b600;
                    *(&mut v64[4] as *mut [u8; 16]) = dat_10067b608;
                    v66 = 0x30;
                    v33 = 0x30 as *mut *const ();
                    v48 = v64 as *mut *const ();
                    v155 = 0;
                    v49 = 0x30;
                    v60 = 0x30 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v61 = v64;
                    /* kuna: unstructured goto to label_100021294 */ panic!("kuna: unstructured goto to label_100021294");
                  }
                  /* kuna: unstructured goto to label_1000223bc */ panic!("kuna: unstructured goto to label_1000223bc");
                }
// label_10001bdfc:
                v64 = v61;
// label_10001b994:
                a0[1] = v64 as *mut *mut *mut *mut *mut i64;
              }
// label_10001cdac:
              *(a0 as *mut u8) = 1;
            }
          }
          else {
            v114 = a1[4][0];
            v8 = a1[0xc][1];
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v35,v68,v64,_cli_sockapp_busy_,8);
            v20._0_16_ = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
            v120 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(v20._0_16_,0),SUB168(v20._0_16_,8),0x1e,0,0x10075d410);
            v61 = v52;
            v66 = v39._0_8_;
// label_10001b30c:
            if v114 != 0 {
              v60 = __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(v14,v61,v66) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v14._0_4_ != 1 {
                v36._0_4_ = v14._4_4_;
                v70 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(v36,0x1e,0);
                if v70 == 0 {
                  /* kuna: unstructured goto to label_10001b38c */ panic!("kuna: unstructured goto to label_10001b38c");
                }
// label_10001f14c:
                v64 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v70) as *mut *mut *mut *mut *mut *mut *mut i64;
                v58 = close(v36._0_4_);
                v60 = (v58 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_10001f160 */ panic!("kuna: unstructured goto to label_10001f160");
              }
              v64 = v51;
              v90 = v51 as u64 & 3;
              if 2 <= v90 { // branch-flip
                v61 = ((v51 as u64) >> 0x20) as *mut *mut *mut *mut *mut *mut *mut i64;
                if v90 == 2 {
                  v60 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v61) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v61 = v60;
                }
              }
              else if v90 != 0 { // branch-flip
                v61 = (*((v51 as i64 + 0x1f) as *mut u8) as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
              }
              else {
                v61 = (*(&mut v51[2] as *mut u8) as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
              }
              if v61 as u64 & 0xfd != 0 { // branch-flip
                v60 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v64) as *mut *mut *mut *mut *mut *mut *mut i64;
                v57 = 1;
                v61 = v60;
              }
              else {
                if (2 <= v90 - 2 && (v90 != 0)) {
                  v51 = (v64 as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v14[0] = 3;
                  v60 = __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v51) as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                v57 = 0;
                v61 = &mut v34 as *mut *mut *mut *mut *mut *mut *mut i64;
              }
              /* kuna: unstructured goto to label_10001f170 */ panic!("kuna: unstructured goto to label_10001f170");
            }
            __RNvCs40CL2fjZNU_5delta20connect_or_start_app(&mut v37,v61,v66,v68,v64,2);
            if v37 as u32 & 1 != 0 {
              v64 = v139;
              v33 = v139 as *mut *const ();
              v14._0_16_ = dat_100680d98;
              v60 = (*((*v139)[4] as *mut *const ()))(v139,v14) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v60 == core::ptr::null_mut__ {
                v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                v34._0_4_ = &mut v33 as u32;
                v173 = b'\0';
                v172 = 0x10060;
                v38 = 0x374;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,0x10067ae93,&mut v34);
                v46._0_2_ = 0xe01;
                v143._0_8_ = 0xf;
                v42 = _app_unavailable__ErrorDocumentreasonmessageretryableretry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_ as *mut *mut *mut *mut *mut *mut *mut i64;
                v20._8_8_ = 0;
                v20._0_8_ = v51 as u64;
                v14._0_16_ = v20._0_16_ << 0x40;
                v64 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                v60 = __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v33) as *mut *mut *mut *mut *mut *mut *mut i64;
              }
              /* kuna: unstructured goto to label_10001f160 */ panic!("kuna: unstructured goto to label_10001f160");
            }
            v36._0_4_ = v37._4_4_;
            v70 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(v36,0x1e,0);
            if v70 != 0 {
              /* kuna: unstructured goto to label_10001f14c */ panic!("kuna: unstructured goto to label_10001f14c");
            }
// label_10001b38c:
            v70 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection17set_write_timeout(v36,0x1e,0);
            if v70 != 0 {
              /* kuna: unstructured goto to label_10001f14c */ panic!("kuna: unstructured goto to label_10001f14c");
            }
            v33 = INSTANCE;
            v14._0_8_ = *((v114 as u64 * 8 + 0x10067e6d8) as *mut *mut *mut *mut *mut *mut *mut i64) as [u8; 8];
            __RNvCs40CL2fjZNU_5delta16exchange_request(&mut v34,v36,v14,_daemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,6,v77,&mut v33);
            v58 = close(v36._0_4_);
            v60 = (v58 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
            v112 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
            if v112 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
              v64 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
              v42 = v179 as *mut *mut *mut *mut *mut *mut *mut i64;
              v45._0_8_ = v178 as [u8; 8];
              v46 = v181;
              v143._0_8_ = v180 as [u8; 8];
              v51 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
              v14._0_8_ = v174 as [u8; 8];
              v15._8_8_ = v177 as u64;
              v15._0_8_ = v176 as u64;
              /* kuna: unstructured goto to label_10001c618 */ panic!("kuna: unstructured goto to label_10001c618");
            }
            v60 = __RNvMs3_Cs40CL2fjZNU_5deltaNtB5_14CommandFailure10from_error(v14,&mut v38) as *mut *mut *mut *mut *mut *mut *mut i64;
            if (v143._0_8_ == 0xf && (*v42 == 0x76616e755f707061 as *mut *mut *mut *mut *mut *mut i64 && *((v42 as i64 + 7) as *mut i64) == 0x656c62616c696176)) {
              if v15._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15._8_8_,v15._0_8_,1);
              }
              v121 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
              v60 = SUB128(v121,0);
              if v60 != SUB128(v120,0) { // branch-flip
                if (SUB128(v120,0) as i64) <= (v60 as i64) {
                  /* kuna: unstructured goto to label_10001be18 */ panic!("kuna: unstructured goto to label_10001be18");
                }
              }
              else if SUB124(v120,8) <= SUB124(v121,8) {
                /* kuna: unstructured goto to label_10001be18 */ panic!("kuna: unstructured goto to label_10001be18");
              }
              v14._2_5_ = v172;
              v14._0_2_ = v38;
              v14[7] = v173;
              __RNvNtNtCs82bWklYMk3w_3std6thread9functions5sleep(0,50000000);
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v14);
              v90 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
              if 0xfffffffffffffffe <= v90 {
                /* kuna: unstructured goto to label_10001b30c */ panic!("kuna: unstructured goto to label_10001b30c");
              }
              v70 = v90 + 0x7ffffffffffffffa;
              if v90 <= 0x8000000000000005 {
                v70 = 5;
              }
              if 3 < v70 {
                if v70 != 4 {
                  if v70 != 5 {
                    /* kuna: unstructured goto to label_10001b30c */ panic!("kuna: unstructured goto to label_10001b30c");
                  }
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v34);
                  /* kuna: unstructured goto to label_10001b30c */ panic!("kuna: unstructured goto to label_10001b30c");
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v38);
                /* kuna: unstructured goto to label_10001b30c */ panic!("kuna: unstructured goto to label_10001b30c");
              }
              if v70 == 2 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v38);
                /* kuna: unstructured goto to label_10001b30c */ panic!("kuna: unstructured goto to label_10001b30c");
              }
              if v70 != 3 {
                /* kuna: unstructured goto to label_10001b30c */ panic!("kuna: unstructured goto to label_10001b30c");
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v38);
              /* kuna: unstructured goto to label_10001b30c */ panic!("kuna: unstructured goto to label_10001b30c");
            }
            if v15._0_8_ != 0 {
              v60 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15._8_8_,v15._0_8_,1) as *mut *mut *mut *mut *mut *mut *mut i64;
            }
// label_10001be18:
            v112 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
            v64 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
            v147 = v186;
            v148 = v187;
            v149 = v188;
            v150 = v189;
            v151 = v190;
            v42 = v179 as *mut *mut *mut *mut *mut *mut *mut i64;
            v45._0_8_ = v178 as [u8; 8];
            v46 = v181;
            v143._0_8_ = v180 as [u8; 8];
            v145 = v184;
            v146 = v185;
            v144 = v182;
            v47 = v183;
            v51 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
            v14._0_8_ = v174 as [u8; 8];
            v15._8_8_ = v177 as u64;
            v15._0_8_ = v176 as u64;
            if v112 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
// label_10001c618:
              v167 = v186;
              v168 = v187;
              v169 = v188;
              v170 = v189;
              v171 = v190;
              v159 = v45._0_8_ as *mut *mut *mut *mut *mut *mut i64;
              v160 = v42 as u64;
              v161 = v143._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
              v162 = v46;
              v165 = v184;
              v166 = v185;
              v163 = v182;
              v164 = v183;
              v158 = SUB168(v15._0_16_,8);
              v157 = SUB168(v15._0_16_,0);
              v156 = SUB168(v14._0_16_,8);
              v155 = SUB167(v14._0_16_,1);
              v49 = SUB161(v14._0_16_,0);
              v144 = v182;
              v47 = v183;
              v145 = v184;
              v146 = v185;
              v147 = v186;
              v148 = v187;
              v149 = v188;
              v150 = v189;
              v151 = v190;
              v33 = v112 as *mut *const ();
              v48 = v64 as *mut *const ();
              if v114 != 1 { // branch-flip
                if ((v112 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && (v112 == 0x8000000000000006 as *mut *mut *mut *mut *mut *mut *mut i64)) && (v64 as u64 & 1 == 0)) {
                  v110 = 0;
                  v57 = 0;
                  v61 = ((v64 as u64) >> 0x20) as *mut *mut *mut *mut *mut *mut *mut i64;
                  /* kuna: unstructured goto to label_10001f174 */ panic!("kuna: unstructured goto to label_10001f174");
                }
                v87 = _daemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
                v66 = 6;
// label_10001f03c:
                v60 = __RNvCs40CL2fjZNU_5delta17unexpected_result(v87,v66) as *mut *mut *mut *mut *mut *mut *mut i64;
                v57 = 1;
                v61 = v60;
              }
              else {
                if (v112 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 || (v112 != 0x8000000000000007 as *mut *mut *mut *mut *mut *mut *mut i64)) {
                  v87 = _daemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
                  v66 = 0xb;
                  /* kuna: unstructured goto to label_10001f03c */ panic!("kuna: unstructured goto to label_10001f03c");
                }
                __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System3new(v14,v60);
                v20._0_16_ = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
                v120 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(v20._0_16_,0),SUB168(v20._0_16_,8),0x1e,0,0x10075d428);
                loop {
                  v36._0_4_ = v64 as i32;
                  v34._7_1_ = 0;
                  v34._5_2_ = 0;
                  v34._4_1_ = 0;
                  v38 = 0;
                  v34._0_4_ = 0x1000000;
                  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System27refresh_processes_specifics(v14,v36,1,1,&mut v34);
                  v70 = __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System7process(v14,v64);
                  if (v70 == 0 || (__RNvMs5_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB5_7Process6status(v70) == 4)) {
                    break;
                  }
                  v121 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
                  if SUB128(v121,0) != SUB128(v120,0) { // branch-flip
                    if SUB128(v120,0) <= SUB128(v121,0) {
// label_10001c72c:
                      v61 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtCs6SvTSpOxgPN_6anyhow5ErrorEB6_(__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b76a,0x2a)) as *mut *mut *mut *mut *mut *mut *mut i64;
                      /* kuna: unstructured goto to label_10001c774 */ panic!("kuna: unstructured goto to label_10001c774");
                    }
                  }
                  else if SUB124(v120,8) <= SUB124(v121,8) {
                    /* kuna: unstructured goto to label_10001c72c */ panic!("kuna: unstructured goto to label_10001c72c");
                  }
                  __RNvNtNtCs82bWklYMk3w_3std6thread9functions5sleep(0,50000000);
                }
                v61 = core::ptr::null_mut__;
// label_10001c774:
                __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3PidNtBR_7ProcessEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut v41);
                if v151 as i32 != -2 { // branch-flip
                  __RNvXs_NtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple5macos6systemNtB4_20ProcessorCpuLoadInfoNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v47);
                  v70 = *v42 as i64;
                  *v42 = (v70 + -1) as *mut *mut *mut *mut *mut *mut i64;
                  LORelease();
                  if v70 != 1 {
                    /* kuna: unstructured goto to label_10001d124 */ panic!("kuna: unstructured goto to label_10001d124");
                  }
// label_10001c7a0:
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple3cpu7CpuDataE9drop_slowBO_(&mut v42);
                  v60 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                else {
                  v70 = *v42 as i64;
                  *v42 = (v70 + -1) as *mut *mut *mut *mut *mut *mut i64;
                  LORelease();
                  if v70 == 1 {
                    /* kuna: unstructured goto to label_10001c7a0 */ panic!("kuna: unstructured goto to label_10001c7a0");
                  }
// label_10001d124:
                  v60 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v14) as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                if v14._0_8_ != 0 {
                  v60 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v14._0_8_ as i64 * 0x60,8) as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                v57 = v61 != core::ptr::null_mut__;
              }
              if (v112 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && (v112 != 0x8000000000000006 as *mut *mut *mut *mut *mut *mut *mut i64)) {
                v87 = (v112 as i64 + 0x7ffffffffffffffa) as *mut u8;
                if v112 <= (0x8000000000000005 as *mut *mut *mut *mut *mut *mut *mut i64) {
                  v87 = 0x5 as *mut u8;
                }
                v110 = 1;
                if 4 <= (v87 as i64) { // branch-flip
                  if v87 != 0x4 as *mut u8 { // branch-flip
                    if v87 == 0x5 as *mut u8 {
                      v60 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v33) as *mut *mut *mut *mut *mut *mut *mut i64;
                    }
                  }
                  else {
                    v60 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v48) as *mut *mut *mut *mut *mut *mut *mut i64;
                  }
                }
                else if v87 != 0x2 as *mut u8 { // branch-flip
                  if v87 == 0x3 as *mut u8 {
                    v60 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v48) as *mut *mut *mut *mut *mut *mut *mut i64;
                  }
                }
                else {
                  v60 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v48) as *mut *mut *mut *mut *mut *mut *mut i64;
                }
              }
              else {
                v110 = 1;
              }
            }
            else {
// label_10001f160:
              v57 = 1;
              v61 = v64;
// label_10001f170:
              v110 = 1;
            }
// label_10001f174:
            if v35._0_8_ != 0 {
              v60 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v35._0_8_,1) as *mut *mut *mut *mut *mut *mut *mut i64;
            }
            if v57 {
              a0[1] = v61 as *mut *mut *mut *mut *mut i64;
              *(a0 as *mut u8) = 1;
            }
            else {
              v36._4_4_ = v61 as i32;
              v36._0_4_ = v110;
              v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v60);
              v35._0_8_ = v66 as [u8; 8];
              v65 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v35) as *mut u64;
              v37._4_4_ = ((v65 as u64) >> 0x20) as u32;
              v37._0_4_ = v65 as u32;
              if v8 & 1 != 0 { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                if v70 == 0 {
// label_100022380:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
// label_10002238c:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
// label_100022398:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x6c);
// label_1000223a4:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x35);
// label_1000223b0:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2c);
// label_1000223bc:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x30);
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
                }
                v51 = v70 as *mut *mut *mut *mut *mut *mut *mut i64;
                v14._0_8_ = 0x80;
                v23._8_8_ = 0;
                v23._0_8_ = v15._8_8_;
                v15._0_16_ = v23._0_16_ << 0x40;
                v33 = v14 as *mut *mut *mut *mut *mut *mut *mut i64;
                v64 = __RINvXNvCslVgUnQAawMN_9delta_ipcsL_1__NtB5_12DaemonStatusNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs40CL2fjZNU_5delta(v36,&mut v33) as *mut *mut *mut *mut *mut *mut i64;
                if v64 != core::ptr::null_mut__ { // branch-flip
                  if v14._0_8_ != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v14._0_8_,1);
                  }
                }
                else {
                  v64 = v51;
                  if v14._0_8_ != 0xffffffffffffffff {
                    v34._7_1_ = SUB161(v14._0_16_,7);
                    v34._5_2_ = SUB162(v14._0_16_,5);
                    v34._4_1_ = SUB161(v14._0_16_,4);
                    v34._0_4_ = SUB164(v14._0_16_,0);
                    v173 = SUB161(v14._0_16_,0xf);
                    v172 = SUB165(v14._0_16_,10);
                    v38 = SUB162(v14._0_16_,8);
                    v174 = v15._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
                    v33 = &mut v34 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v48 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072bd8a,&mut v33);
                    v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                    if v70 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                    }
                    /* kuna: unstructured goto to label_10001f2f4 */ panic!("kuna: unstructured goto to label_10001f2f4");
                  }
                }
                v51 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v64) as *mut *mut *mut *mut *mut *mut i64;
                v14._0_8_ = 0xffffffffffffffff;
                v64 = v51;
// label_10001f370:
                a0[1] = v64 as *mut *mut *mut *mut *mut i64;
                *(a0 as *mut u8) = 1;
                v110 = *(&mut v65[2] as *mut i32) + -1;
                *(&mut v65[2] as *mut i32) = v110;
              }
              else {
                if v110 != 0 { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut *mut *mut *mut *mut *mut i64;
                  if v64 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_10002238c */ panic!("kuna: unstructured goto to label_10002238c");
                  }
                  *(&mut v64[1] as *mut u8) = 10;
                  *v64 = dat_10067b82a as *mut *mut *mut *mut *mut *mut i64;
                  v117 = 9;
                  v51 = v64;
                  v14._0_8_ = 9;
                  v15._0_8_ = 9;
                  v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&mut v37,v64,9);
                  if v70 == 0 {
// label_10001f31c:
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                    /* kuna: unstructured goto to label_10001f32c */ panic!("kuna: unstructured goto to label_10001f32c");
                  }
                }
                else {
                  v33 = &mut v36[4] as *mut *mut *mut *mut *mut *mut *mut i64;
                  v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
                  v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
                  v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
                  v34._0_4_ = &mut v33 as u32;
                  v173 = b'\0';
                  v172 = 0x10008;
                  v38 = 0xaddc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c122,&mut v34);
// label_10001f2f4:
                  v117 = v14._0_8_;
                  v64 = v51;
                  if v14._0_8_ == 0xffffffffffffffff {
                    /* kuna: unstructured goto to label_10001f370 */ panic!("kuna: unstructured goto to label_10001f370");
                  }
                  v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&mut v37,v51,v15._0_8_);
                  if v70 == 0 {
                    if v117 != 0 {
                      /* kuna: unstructured goto to label_10001f31c */ panic!("kuna: unstructured goto to label_10001f31c");
                    }
// label_10001f32c:
                    v65 = CONCAT44(v37._4_4_,v37 as u32) as *mut u64;
                    v7 = *(&mut v65[2] as *mut i32);
                    *(&mut v65[2] as *mut i32) = v7 + -1;
                    if v7 + -1 == 0 {
                      v65[1] = 0;
                      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                    }
                    v7 = 0;
                    if v114 == 2 {
                      v7 = v110;
                    }
                    *((a0 as i64 + 1) as *mut u8) = v7 as u8;
                    *(a0 as *mut u8) = 0;
                    /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                  }
                }
                a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70) as *mut *mut *mut *mut *mut i64;
                *(a0 as *mut u8) = 1;
                if v117 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                }
                v65 = CONCAT44(v37._4_4_,v37 as u32) as *mut u64;
                v110 = *(&mut v65[2] as *mut i32) + -1;
                *(&mut v65[2] as *mut i32) = v110;
              }
              if v110 == 0 {
                v65[1] = 0;
                __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
              }
            }
          }
// label_100021410:
          if v72 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
          }
          v72 = *(*a1 as *mut *mut *mut *mut *mut *mut *mut *mut i64);
          if v72 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && v72 != core::ptr::null_mut__ {
            v68 = *(&mut (*a1)[8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1); // crossjump-dupe
          }
          /* kuna: unstructured goto to label_100021440 */ panic!("kuna: unstructured goto to label_100021440");
        }
        if v70 != 2 {
          v70 = *(a1[4] as *mut i64);
          v66 = *(&mut a1[4][8] as *mut u64);
          v81 = *(*(&mut a1[5][8] as *mut [u8; 16]) as *mut i64);
          v73 = *(a1[6] as *mut u64);
          v33 = s_10067bb79 as *mut u8;
          v48 = 0xa as *mut *const ();
          if *(*a1 as *mut i64) != -1 { // branch-flip
            v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
            v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
            v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
            v34._0_4_ = &mut v33 as u32;
            v63 = 0x10072c15a;
          }
          else {
            if v110 != 2 {
              v15._0_16_ = *(&mut a1[4][8] as *mut [u8; 16]);
              v45._0_16_ = *(&mut a1[5][8] as *mut [u8; 16]);
              v51 = *(a1[4] as *mut u64) as *mut *mut *mut *mut *mut *mut *mut i64;
              v14._0_8_ = 0x8000000000000020;
              v143._0_8_ = *(&mut a1[6][8] as *mut u64) as [u8; 8];
              v153 = s_10067bb79;
              v154 = 10;
              v34._7_1_ = 0;
              v34._5_2_ = 0;
              v34._4_1_ = 1;
              v34._0_4_ = 0x7e0408;
              __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v33,v14,s_10067bb79,10,v68,v64,v77,&mut v34);
              if v33 as *mut *mut *mut *mut *mut *mut *mut i64 == 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
                v64 = v48 as *mut *mut *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_10001b994 */ panic!("kuna: unstructured goto to label_10001b994");
              }
              v174 = CONCAT71(v155,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
              v173 = ((v48 as u64) >> 0x38) as u8;
              v172 = ((v48 as u64) >> 0x10) as [u8; 5];
              v38 = v48 as u16;
              v34._7_1_ = ((v33 as u64) >> 0x38) as u8;
              v34._5_2_ = ((v33 as u64) >> 0x28) as u16;
              v34._4_1_ = ((v33 as u64) >> 0x20) as u8;
              v34._0_4_ = v33 as u32;
// label_10001bd70:
              v175 = v156 as *mut *const ();
              v176 = v157;
              v177 = v158 as *mut *const ();
              v178 = v159;
              v179 = v160;
              v180 = v161;
              v181 = v162;
              v182 = v163;
              v183 = v164;
              v184 = v165;
              v185 = v166;
              v186 = v167;
              v187 = v168;
              v188 = v169;
              v189 = v170;
              v190 = v171;
              if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                v87 = (v33 as i64 + 0x7ffffffffffffffa) as *mut u8;
                if v33 <= (0x8000000000000005 as *mut *mut *mut *mut *mut *mut *mut i64) {
                  v87 = 0x5 as *mut u8;
                }
                if 4 <= (v87 as i64) { // branch-flip
                  if v87 != 0x4 as *mut u8 { // branch-flip
                    if v87 == 0x5 as *mut u8 {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v33);
                    }
                  }
                  else {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
                  }
                }
                else if v87 != 0x2 as *mut u8 { // branch-flip
                  if v87 == 0x3 as *mut u8 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
                  }
                }
                else {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
                }
              }
              /* kuna: unstructured goto to label_10001efb4 */ panic!("kuna: unstructured goto to label_10001efb4");
            }
            v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
            v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
            v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
            v34._0_4_ = &mut v33 as u32;
            v63 = 0x10072c175;
          }
          v173 = b'\0';
          v172 = 0x10008;
          v38 = 0xadcc;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v63,&mut v34);
          v46._0_2_ = 0xf00;
          v143._0_8_ = 0x12;
          v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
          v22._8_8_ = 0;
          v22._0_8_ = v51 as u64;
          v14._0_16_ = v22._0_16_ << 0x40;
          a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
          *(a0 as *mut u8) = 1;
          if ((v81 - 1) as u64) <= 0xfffffffffffffffd {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v81,1);
          }
          if v70 != 0 { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
            v2 = 0;
            v57 = 1;
          }
          else {
            v2 = 0;
            v57 = 1;
          }
// label_10001ee70:
          v32 = 1;
          v56 = 1;
          v55 = 1;
          v92 = 1;
          v9 = 1;
          /* kuna: unstructured goto to label_10001f7cc */ panic!("kuna: unstructured goto to label_10001f7cc");
        }
        v32 = 0;
        v92 = 1;
// label_10001b9bc:
        v65 = v39 as *mut u64;
        v122 = *(a1[4] as *mut u64);
        v35._0_16_ = a1[4];
        v39._0_16_ = a1[5];
        v13._0_16_ = a1[6];
        v33 = 0x10067c069 as *mut *const ();
        v48 = 0x3 as *mut *const ();
        if *(*a1 as *mut i64) != -1 { // branch-flip
          v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
          v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
          v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
          v34._0_4_ = &mut v33 as u32;
          v66 = 0x10072c15a;
// label_10001d1c8:
          v173 = b'\0';
          v172 = 0x10008;
          v38 = 0xadcc;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&mut v34);
          v46._0_2_ = 0xf00;
          v143._0_8_ = 0x12;
          v42 = 0x10067ae81 as *mut *mut *mut *mut *mut *mut *mut i64;
          v16._8_8_ = 0;
          v16._0_8_ = v51 as u64;
          v14._0_16_ = v16._0_16_ << 0x40;
          a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14) as *mut *mut *mut *mut *mut i64;
          *(a0 as *mut u8) = 1;
          v90 = v35._0_8_ as u64 ^ 0x8000000000000000;
          if 0 <= (v35._0_8_ as i64) {
            v90 = 4;
          }
          if (v90 != 2 && (v90 != 3)) {
            v122 = v35._0_8_ as u64;
            if v90 == 4 {
// label_10001f6bc:
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v35);
              if v122 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v122 * 0x18,8);
              }
              if 1 <= (v39._8_8_ as i64) {
                v65 = v13 as *mut u64;
                v77 = v39._8_8_ as *mut *mut *mut *mut *mut *mut i64;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v65,v77,1); // crossjump-dupe
              }
            }
          }
          else if v52 != core::ptr::null_mut__ {
// label_10001f724:
            v77 = v52 as *mut *mut *mut *mut *mut *mut i64;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v65,v77,1);
          }
        }
        else {
          if v110 == 2 {
            v34._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
            v34._5_2_ = ((&mut v33 as u64) >> 0x28) as u16;
            v34._4_1_ = ((&mut v33 as u64) >> 0x20) as u8;
            v34._0_4_ = &mut v33 as u32;
            v66 = 0x10072c175;
            /* kuna: unstructured goto to label_10001d1c8 */ panic!("kuna: unstructured goto to label_10001d1c8");
          }
          v90 = v122 ^ 0x8000000000000000;
          v123 = 4;
          if 0 <= (v122 as i64) {
            v90 = 4;
          }
          if 2 <= (v90 as i64) { // branch-flip
            if v90 != 2 { // branch-flip
              if v90 != 3 {
                v57 = 0;
                v2 = 0;
                v9 = 0;
                v128 = *(&mut a1[5][8] as *mut u64);
                v129 = *(a1[6] as *mut u64);
                v130 = *(&mut a1[6][8] as *mut u64);
                v126 = *(&mut a1[4][8] as *mut u64);
                v127 = *(a1[5] as *mut u64);
                v40 = 0x10067c079 as *mut [u8; 6];
                v123 = 6;
                v51 = v122 as *mut *mut *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_10001c03c */ panic!("kuna: unstructured goto to label_10001c03c");
              }
              v2 = 0;
              v126 = *(&mut a1[4][8] as *mut u64);
              v127 = *(a1[5] as *mut u64);
              v128 = *(&mut a1[5][8] as *mut u64);
              v51 = 0x8000000000000002 as *mut *mut *mut *mut *mut *mut *mut i64;
              v40 = 0x10067c073 as *mut [u8; 6];
              v57 = 1;
            }
            else {
              v57 = 0;
              v126 = *(&mut a1[4][8] as *mut u64);
              v127 = *(a1[5] as *mut u64);
              v40 = 0x10067ba2b as *mut [u8; 6];
              v128 = *(&mut a1[5][8] as *mut u64);
              v51 = 0x8000000000000003 as *mut *mut *mut *mut *mut *mut *mut i64;
              v2 = 1;
            }
            v123 = 6;
            v9 = 1;
          }
          else if v90 != 0 { // branch-flip
            v57 = 0;
            v2 = 0;
            v51 = 0x8000000000000001 as *mut *mut *mut *mut *mut *mut *mut i64;
            v9 = 1;
            v123 = 7;
            v40 = 0x10067c06c as *mut [u8; 6];
          }
          else {
            v57 = 0;
            v2 = 0;
            v51 = 0x8000000000000000 as *mut *mut *mut *mut *mut *mut *mut i64;
            v9 = 1;
            v40 = 0x10067ebb8 as *mut [u8; 6];
          }
// label_10001c03c:
          v15._8_8_ = v127;
          v15._0_8_ = v126;
          v42 = v129 as *mut *mut *mut *mut *mut *mut *mut i64;
          v45._0_8_ = v128 as [u8; 8];
          v143._0_8_ = v130 as [u8; 8];
          v14._0_8_ = 0x800000000000000b;
          v131._1_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v36._0_8_ = &mut v40;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v37,0x10072c4b2,v36);
          v60 = v139;
          v70 = CONCAT44(v37._4_4_,v37 as u32);
          v37._4_4_ = 1;
          v37._0_4_ = 0x7e0408;
          v66 = __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v34,v14,v139,v140,v68,v64,v77,&mut v37);
          v64 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32))) as *mut *mut *mut *mut *mut *mut *mut i64;
          v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
            v167 = v186;
            v168 = v187;
            v169 = v188;
            v170 = v189;
            v171 = v190;
            v159 = v178;
            v160 = v179;
            v161 = v180;
            v162 = v181;
            v165 = v184;
            v166 = v185;
            v163 = v182;
            v164 = v183;
            v158 = v177 as *mut *mut *mut *mut *mut *mut *mut i64;
            v157 = v176;
            v156 = v175 as *mut *mut *mut *mut *mut *mut *mut i64;
            v155 = ((v174 as u64) >> 8) as [u8; 7];
            v49 = v174 as u8;
            v33 = v64 as *mut *const ();
            v48 = v61 as *mut *const ();
            if v70 != 0 {
              v66 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
            }
            if (v64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && (v64 == 0x800000000000000a as *mut *mut *mut *mut *mut *mut *mut i64)) {
              v14[8] = v49;
              v14._0_8_ = v48 as [u8; 8];
              v14._9_7_ = v155;
              v46 = v161;
              v143._0_8_ = v160 as [u8; 8];
              v42 = v159 as *mut *mut *mut *mut *mut *mut *mut i64;
              v45._0_8_ = v158 as [u8; 8];
              v144 = v162;
              v47 = v163;
              v145 = v164;
              v15._8_8_ = v157 as u64;
              v15._0_8_ = v156 as u64;
              if (v48 as i64) <= 1 {
                if v48 as *mut *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
                  if v123 == 7 {
                    v58 = 0x63757272;
                    v86 = (*(v40 as *mut u32) & 0xff00ff00) >> 8 | (*(v40 as *mut u32) & 0xff00ff) << 8;
                    v86 = v86 >> 0x10 | v86 << 0x10;
                    if v86 == 0x63757272 {
                      v58 = 0x72656e74;
                      v86 = (*((v40 as i64 + 3) as *mut u32) & 0xff00ff00) >> 8 | (*((v40 as i64 + 3) as *mut u32) & 0xff00ff) << 8;
                      v86 = v86 >> 0x10 | v86 << 0x10;
                      if v86 == 0x72656e74 {
                        v76 = 0;
                        /* kuna: unstructured goto to label_10001ced0 */ panic!("kuna: unstructured goto to label_10001ced0");
                      }
                    }
                    v76 = 1;
                    if v86 < v58 {
                      v76 = 0xffffffff;
                    }
                    /* kuna: unstructured goto to label_10001ced0 */ panic!("kuna: unstructured goto to label_10001ced0");
                  }
                  /* kuna: unstructured goto to label_100021678 */ panic!("kuna: unstructured goto to label_100021678");
                }
                if v123 != 4 {
                  /* kuna: unstructured goto to label_100021678 */ panic!("kuna: unstructured goto to label_100021678");
                }
                v58 = (*(v40 as *mut u32) & 0xff00ff00) >> 8 | (*(v40 as *mut u32) & 0xff00ff) << 8;
                v58 = v58 >> 0x10 | v58 << 0x10;
                v55 = 0x6c697374 <= v58;
                v56 = v58 == 0x6c697374;
// label_10001cec8:
                v76 = (v55 && !v56) as u32;
                if !v55 {
                  v76 = 0xffffffff;
                }
// label_10001ced0:
                if v76 != 0 {
                  /* kuna: unstructured goto to label_100021678 */ panic!("kuna: unstructured goto to label_100021678");
                }
                v43 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v66);
                v54 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&mut v43) as *mut u64;
                if a1[0xc][1] & 1 == 0 {
                  v37._4_4_ = 0;
                  v37._0_4_ = 0;
                  v139 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v140 = core::ptr::null_mut__;
                  if 3 <= (v14._0_8_ as i64) { // branch-flip
                    if v14._0_8_ == 3 {
                      v34._7_1_ = ((v45 as u64) >> 0x38) as u8;
                      v34._5_2_ = ((v45 as u64) >> 0x28) as u16;
                      v34._4_1_ = ((v45 as u64) >> 0x20) as u8;
                      v34._0_4_ = v45 as u32;
                      v173 = b'\0';
                      v172 = 0x10004;
                      v38 = 0x2268;
                      v174 = &mut v46 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v37,0x10075d458,0x10072c35d,&mut v34) & 1 != 0 {
                        /* kuna: unstructured goto to label_100020a88 */ panic!("kuna: unstructured goto to label_100020a88");
                      }
                      if v51 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                        v44[0] = (v14 as u64 | 8) as *mut *mut *mut *mut *mut *mut *mut i64;
                        v34._7_1_ = ((v44 as u64) >> 0x38) as u8;
                        v34._5_2_ = ((v44 as u64) >> 0x28) as u16;
                        v34._4_1_ = ((v44 as u64) >> 0x20) as u8;
                        v34._0_4_ = v44 as u32;
                        v173 = b'\0';
                        v172 = 0x10008;
                        v38 = 0x418;
                        __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10072c364,&mut v34);
                      }
                      /* kuna: unstructured goto to label_10001f43c */ panic!("kuna: unstructured goto to label_10001f43c");
                    }
                    v34._7_1_ = ((v45 as u64) >> 0x38) as u8;
                    v34._5_2_ = ((v45 as u64) >> 0x28) as u16;
                    v34._4_1_ = ((v45 as u64) >> 0x20) as u8;
                    v34._0_4_ = v45 as u32;
                    v173 = b'\0';
                    v172 = 0x10004;
                    v38 = 0x2268;
                    v174 = (v14 as u64 | 8) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v37,0x10075d458,0x10072c3a7,&mut v34) & 1 == 0 {
                      v61 = v145;
                      v53 = 0;
                      if v145 != core::ptr::null_mut__ { // branch-flip
                        v70 = 0;
                        v81 = v145 as i64 * 0x38;
                        v60 = v47;
                        v112 = v47;
                        loop {
                          v71 = &mut v112[7];
                          if *v112 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                            v44[0] = &mut v60[3];
                            v34._7_1_ = ((v50 as u64) >> 0x38) as u8;
                            v34._5_2_ = ((v50 as u64) >> 0x28) as u16;
                            v34._4_1_ = ((v50 as u64) >> 0x20) as u8;
                            v34._0_4_ = v50 as u32;
                            v175 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                            v66 = 0x10072c3ce;
                            v174 = v44 as *mut *mut *mut *mut *mut *mut *mut i64;
                            v50[0] = v60;
                          }
                          else {
                            v44[0] = &mut v60[1];
                            v70 += 1;
                            v34._7_1_ = ((v44 as u64) >> 0x38) as u8;
                            v34._5_2_ = ((v44 as u64) >> 0x28) as u16;
                            v34._4_1_ = ((v44 as u64) >> 0x20) as u8;
                            v34._0_4_ = v44 as u32;
                            v66 = 0x10072c3c0;
                            v53 = v70;
                          }
                          v173 = b'\0';
                          v172 = 0x10008;
                          v38 = 0x418;
                          if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v37,0x10075d458,v66,&mut v34) & 1 != 0 {
                            /* kuna: unstructured goto to label_100020a60 */ panic!("kuna: unstructured goto to label_100020a60");
                          }
                          v81 -= 0x38;
                          v60 = v71;
                          v112 = v71;
                          if !(v81 != 0) {
                            break;
                          }
                        }
                      }
                      else {
                        v70 = 0;
                      }
                      v44[0] = (v61 as i64 - v70) as *mut *mut *mut *mut *mut *mut *mut i64;
                      v34._7_1_ = ((&mut v53 as u64) >> 0x38) as u8;
                      v34._5_2_ = ((&mut v53 as u64) >> 0x28) as u16;
                      v34._4_1_ = ((&mut v53 as u64) >> 0x20) as u8;
                      v34._0_4_ = &mut v53 as u32;
                      v173 = b'\0';
                      v172 = 0x10064;
                      v38 = 0xb080;
                      v174 = v44 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v175 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v37,0x10075d458,0x10072c3e3,&mut v34) & 1 != 0 {
// label_100020a60:
                        v131._1_8_ = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta() as *mut *const ();
                        v36._0_8_ = 0xffffffffffffffff as *mut *mut [u8; 6];
                        /* kuna: unstructured goto to label_10001cf74 */ panic!("kuna: unstructured goto to label_10001cf74");
                      }
                      /* kuna: unstructured goto to label_10001f43c */ panic!("kuna: unstructured goto to label_10001f43c");
                    }
// label_100020a88:
                    v131._1_8_ = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta() as *mut *const ();
                    v36._0_8_ = 0xffffffffffffffff as *mut *mut [u8; 6];
// label_10001cf74:
                    if CONCAT44(v37._4_4_,v37 as u32) != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,CONCAT44(v37._4_4_,v37 as u32),1);
                    }
                  }
                  else {
                    if 2 <= ((v14._0_8_ as i64 - 1) as u64) { // branch-flip
                      if v15._8_8_ != 0 {
                        v70 = v15._8_8_ * 0x38;
                        v61 = (v15._0_8_ + 0x18) as *mut *mut *mut *mut *mut *mut *mut i64;
                        loop {
                          v174 = &mut v61[-3];
                          v116 = 0x2a;
                          if *(&mut v61[3] as *mut u8) == b'\0' {
                            v116 = 0x20;
                          }
                          v44[0] = CONCAT44(v44[0]._4_4_,v116) as *mut *mut *mut *mut *mut *mut *mut i64;
                          v34._7_1_ = ((v44 as u64) >> 0x38) as u8;
                          v34._5_2_ = ((v44 as u64) >> 0x28) as u16;
                          v34._4_1_ = ((v44 as u64) >> 0x20) as u8;
                          v34._0_4_ = v44 as u32;
                          v173 = b'\0';
                          v172 = 0x10064;
                          v38 = 0xb768;
                          v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                          v177 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                          v176 = v61;
                          if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v37,0x10075d458,0x10072c353,&mut v34) & 1 != 0 {
                            /* kuna: unstructured goto to label_100020a60 */ panic!("kuna: unstructured goto to label_100020a60");
                          }
                          v61 = &mut v61[7];
                          v70 -= 0x38;
                          if !(v70 != 0) {
                            break;
                          }
                        }
                      }
                    }
                    else {
                      v34._0_4_ = v14 as u32 | 8;
                      v34._7_1_ = ((v14 as u64) >> 0x38) as u8;
                      v34._5_2_ = ((v14 as u64) >> 0x28) as u16;
                      v34._4_1_ = ((v14 as u64) >> 0x20) as u8;
                      v173 = b'\0';
                      v172 = 0x10004;
                      v38 = 0x2268;
                      v174 = v45 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v37,0x10075d458,0x10072c35d,&mut v34) & 1 != 0 {
                        v131._1_8_ = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta() as *mut *const ();
                        v36._0_8_ = 0xffffffffffffffff as *mut *mut [u8; 6];
                        /* kuna: unstructured goto to label_10001cf74 */ panic!("kuna: unstructured goto to label_10001cf74");
                      }
                    }
// label_10001f43c:
                    v36._4_4_ = v37._4_4_;
                    v36._0_4_ = v37 as u32;
                    v131._1_8_ = v139 as *mut *const ();
                    v132 = v140;
                  }
                  v70 = v36._0_8_ as i64;
                  v66 = v131._1_8_ as u64;
                  v59 = v131._1_8_ as *mut *mut *mut *mut *mut i64;
                  if v36._0_8_ != 0xffffffffffffffff as *mut *mut [u8; 6] { // branch-flip
                    v81 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&mut v54,v131._1_8_,v132);
                    if v81 == 0 {
                      if v70 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
                      }
                      v110 = *(&mut v54[2] as *mut i32);
                      *(&mut v54[2] as *mut i32) = v110 + -1;
                      if v110 + -1 == 0 {
                        v54[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v54);
                      }
                      if v14._0_8_ != 4 { // branch-flip
                        v57 = 0;
                      }
                      else {
                        v64 = v47;
                        v70 = v145 as i64 * 0x38;
                        loop {
                          v81 = v70;
                          if v81 == 0 {
                            break;
                          }
                          v61 = &mut v64[7];
                          v77 = *v64;
                          v64 = v61;
                          v70 = v81 + -0x38;
                          if !(v77 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64) {
                            break;
                          }
                        }
                        v57 = v81 != 0;
                      }
                      *((a0 as i64 + 1) as *mut bool) = v57;
                      *(a0 as *mut u8) = 0;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(v14);
                      /* kuna: unstructured goto to label_100021410 */ panic!("kuna: unstructured goto to label_100021410");
                    }
                    a0[1] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v81) as *mut *mut *mut *mut *mut i64;
                    *(a0 as *mut u8) = 1;
                    if v70 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
                    }
                  }
                  else {
// label_10001f648:
                    a0[1] = v59;
                    *(a0 as *mut u8) = 1;
                  }
                  v110 = *(&mut v54[2] as *mut i32);
                  *(&mut v54[2] as *mut i32) = v110 + -1;
                  if v110 + -1 == 0 {
                    v54[1] = 0;
                    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v54);
                  }
                  /* kuna: unstructured goto to label_10001f674 */ panic!("kuna: unstructured goto to label_10001f674");
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                if v70 != 0 {
                  v34._7_1_ = 0;
                  v34._5_2_ = 0;
                  v34._4_1_ = 0;
                  v34._0_4_ = 0x80;
                  v173 = ((v70 as u64) >> 0x38) as u8;
                  v172 = ((v70 as u64) >> 0x10) as [u8; 5];
                  v38 = v70 as u16;
                  v174 = core::ptr::null_mut__;
                  v44[0] = &mut v34 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v61 = __RINvXNvCslVgUnQAawMN_9delta_ipcsD_1__NtB5_18OrganizationResultNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs40CL2fjZNU_5delta(v14,v44) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v61 != core::ptr::null_mut__ { // branch-flip
                    v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                    if v70 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                    }
                  }
                  else {
                    v70 = CONCAT17(v34._7_1_,CONCAT25(v34._5_2_,CONCAT14(v34._4_1_,v34 as u32)));
                    v61 = CONCAT17(v173,CONCAT52(v172,v38)) as *mut *mut *mut *mut *mut *mut *mut i64;
                    if v70 != -1 {
                      v37._4_4_ = ((v70 as u64) >> 0x20) as u32;
                      v37._0_4_ = v34 as u32;
                      v140 = v174;
                      v34._7_1_ = ((&mut v37 as u64) >> 0x38) as u8;
                      v34._5_2_ = ((&mut v37 as u64) >> 0x28) as u16;
                      v34._4_1_ = ((&mut v37 as u64) >> 0x20) as u8;
                      v34._0_4_ = &mut v37 as u32;
                      v173 = b'\0';
                      v172 = 0x10004;
                      v38 = 0x2268;
                      v139 = v61;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v36,0x10072bd8a,&mut v34);
                      /* kuna: unstructured goto to label_10001cf74 */ panic!("kuna: unstructured goto to label_10001cf74");
                    }
                  }
                  v59 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v61) as *mut *mut *mut *mut *mut i64;
                  /* kuna: unstructured goto to label_10001f648 */ panic!("kuna: unstructured goto to label_10001f648");
                }
                /* kuna: unstructured goto to label_100022380 */ panic!("kuna: unstructured goto to label_100022380");
              }
              if v48 as *mut *mut *mut *mut *mut *mut *mut i64 != 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                if v48 as *mut *mut *mut *mut *mut *mut *mut i64 != 0x3 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                  if v123 == 6 {
                    v80 = (*v40 as u64 & 0xff00ff00ff00ff00) >> 8 | (*v40 as u64 & 0xff00ff00ff00ff) << 8;
                    v88 = v80 & 0xffff0000ffff;
                    v80 = v88 >> 0x10 | ((v80 & 0xffff0000ffff0000) >> 0x10 | v88 << 0x10) << 0x20;
                    v88 = 0x696e766974650000;
// label_10001cec4:
                    v55 = v88 <= v80;
                    v56 = v80 == v88;
                    /* kuna: unstructured goto to label_10001cec8 */ panic!("kuna: unstructured goto to label_10001cec8");
                  }
                }
                else if v123 == 6 {
                  v80 = (*v40 as u64 & 0xff00ff00ff00ff00) >> 8 | (*v40 as u64 & 0xff00ff00ff00ff) << 8;
                  v88 = v80 & 0xffff0000ffff;
                  v80 = v88 >> 0x10 | ((v80 & 0xffff0000ffff0000) >> 0x10 | v88 << 0x10) << 0x20;
                  v88 = 0x6372656174650000;
                  /* kuna: unstructured goto to label_10001cec4 */ panic!("kuna: unstructured goto to label_10001cec4");
                }
              }
              else if v123 == 6 {
                v80 = (*v40 as u64 & 0xff00ff00ff00ff00) >> 8 | (*v40 as u64 & 0xff00ff00ff00ff) << 8;
                v88 = v80 & 0xffff0000ffff;
                v80 = v88 >> 0x10 | ((v80 & 0xffff0000ffff0000) >> 0x10 | v88 << 0x10) << 0x20;
                v88 = 0x7377697463680000;
                /* kuna: unstructured goto to label_10001cec4 */ panic!("kuna: unstructured goto to label_10001cec4");
              }
// label_100021678:
              v34._7_1_ = ((&mut v40 as u64) >> 0x38) as u8;
              v34._5_2_ = ((&mut v40 as u64) >> 0x28) as u16;
              v34._4_1_ = ((&mut v40 as u64) >> 0x20) as u8;
              v34._0_4_ = &mut v40 as u32;
              v173 = b'\0';
              v172 = 0x10008;
              v38 = 0xadcc;
              a0[1] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072c4b9,&mut v34) as *mut *mut *mut *mut *mut i64;
              *(a0 as *mut u8) = 1;
// label_10001f674:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(v14);
            }
            else {
              a0[1] = __RNvCs40CL2fjZNU_5delta17unexpected_result(_orgcurrentswitchinvitecalled__Result::unwrap____on_an__Err__valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed_,3) as *mut *mut *mut *mut *mut i64;
              *(a0 as *mut u8) = 1;
            }
            if (v64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && (v64 != 0x800000000000000a as *mut *mut *mut *mut *mut *mut *mut i64)) {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(&mut v33);
            }
          }
          else {
            a0[1] = v61 as *mut *mut *mut *mut *mut i64;
            *(a0 as *mut u8) = 1;
            if v70 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
            }
          }
          if v90 == 2 {
            if v52 == core::ptr::null_mut__ {
              v2 = 1;
            }
            if v2 {
              /* kuna: unstructured goto to label_10001f734 */ panic!("kuna: unstructured goto to label_10001f734");
            }
            /* kuna: unstructured goto to label_10001f724 */ panic!("kuna: unstructured goto to label_10001f724");
          }
          if v90 != 3 {
            if (v90 != 4 || (!v9)) {
              /* kuna: unstructured goto to label_10001f734 */ panic!("kuna: unstructured goto to label_10001f734");
            }
            /* kuna: unstructured goto to label_10001f6bc */ panic!("kuna: unstructured goto to label_10001f6bc");
          }
          if v52 == core::ptr::null_mut__ {
            v57 = 1;
          }
          if !v57 {
            /* kuna: unstructured goto to label_10001f724 */ panic!("kuna: unstructured goto to label_10001f724");
          }
        }
// label_10001f734:
        v56 = 1;
        v57 = 1;
// label_10001f7c8:
        v2 = 1;
        v55 = 1;
        v9 = 1;
      }
// label_10001f7cc:
      if v72 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
      }
      v70 = *(*a1 as *mut i64);
      /* kuna: unstructured goto to label_10001f7ec */ panic!("kuna: unstructured goto to label_10001f7ec");
    }
    if *(*a1 as *mut i64) != -1 {
      __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v14,*(&mut (*a1)[8] as *mut u64),*(a1[1] as *mut u64));
      if v14._0_8_ != 1 {
        v34._7_1_ = SUB161(v14._0_16_,0xf);
        v34._5_2_ = SUB162(v14._0_16_,0xd);
        v34._4_1_ = SUB161(v14._0_16_,0xc);
        v34._0_4_ = SUB164(v14._0_16_,8);
        v173 = SUB161(v15._0_16_,7);
        v172 = SUB165(v15._0_16_,2);
        v38 = SUB162(v15._0_16_,0);
        if 5 <= (v15._0_8_ as i64) { // branch-flip
          if v15._0_8_ != 5 { // branch-flip
            if v15._0_8_ != 10 { // branch-flip
              if v15._0_8_ != 6 {
                /* kuna: unstructured goto to label_10001c21c */ panic!("kuna: unstructured goto to label_10001c21c");
              }
              v75 = *((v51 as i64 + 4) as *mut u16);
              v57 = *(v51 as *mut i32) == 0x65726874;
              v85 = 0x6461;
            }
            else {
              v75 = *(&mut v51[1] as *mut u16);
              v57 = *v51 == 0x6974616d6f747561 as *mut *mut *mut *mut *mut *mut i64;
              v85 = 0x6e6f;
            }
          }
          else {
            v75 = *((v51 as i64 + 4) as *mut u8) as u16;
            v57 = *(v51 as *mut i32) == 0x696d6461;
            v85 = 0x6e;
          }
// label_10001c214:
          if v57 && v75 == v85 {
            /* kuna: unstructured goto to label_10001c470 */ panic!("kuna: unstructured goto to label_10001c470");
          }
        }
        else if v15._0_8_ != 2 { // branch-flip
          if v15._0_8_ == 3 {
            if *(v51 as *mut i16) != 0x7572 || *((v51 as i64 + 2) as *mut u8) != b'n' {
              v75 = *((v51 as i64 + 2) as *mut u8) as u16;
              v57 = *(v51 as *mut i16) == 0x6c63;
              v85 = 0x69;
              /* kuna: unstructured goto to label_10001c214 */ panic!("kuna: unstructured goto to label_10001c214");
            }
// label_10001c470:
            v51 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta as *mut *mut *mut *mut *mut *mut *mut i64;
            v14._0_8_ = &mut v34 as [u8; 8];
            a0[1] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10067bb18,v14) as *mut *mut *mut *mut *mut i64;
            v56 = 1;
            *(a0 as *mut u8) = 1;
            /* kuna: unstructured goto to label_10001dfe4 */ panic!("kuna: unstructured goto to label_10001dfe4");
          }
        }
        else if *(v51 as *mut i16) == 0x6264 {
          /* kuna: unstructured goto to label_10001c470 */ panic!("kuna: unstructured goto to label_10001c470");
        }
      }
    }
// label_10001c21c:
    v20._0_16_ = *a1;
    v173 = SUB161(v20._0_16_,0xf);
    v172 = SUB165(v20._0_16_,10);
    v38 = SUB162(v20._0_16_,8);
    v34._7_1_ = SUB161(v20._0_16_,7);
    v34._5_2_ = SUB162(v20._0_16_,5);
    v34._4_1_ = SUB161(v20._0_16_,4);
    v34._0_4_ = SUB164(v20._0_16_,0);
    v174 = *(a1[1] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    __RNvCs40CL2fjZNU_5delta21normalize_open_target(&mut v33,&mut v34);
    if v33 as *mut *mut *mut *mut *mut *mut *mut i64 == 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
      a0[1] = v48 as *mut *mut *mut *mut *mut i64;
      *(a0 as *mut u8) = 1;
      if v72 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
      }
      v2 = 1;
      v56 = 1;
      v32 = 1;
      v57 = 1;
      v55 = 1;
      v92 = 1;
      v9 = 1;
      v70 = *(&mut a1[1][8] as *mut i64);
      /* kuna: unstructured goto to label_10001c320 */ panic!("kuna: unstructured goto to label_10001c320");
    }
    v15._9_7_ = v155;
    v15[8] = v49;
    v51 = v33 as *mut *mut *mut *mut *mut *mut *mut i64;
    v14._0_8_ = 0x8000000000000000;
    v15._0_8_ = v48 as u64;
    v45[0] = a1[0xc][0] ^ 1;
    v153 = 0x10067ebbc as *mut u8;
    v154 = 4;
    v34._7_1_ = 0;
    v34._5_2_ = 0;
    v34._4_1_ = 1;
    v34._0_4_ = 0x7e0408;
    __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v33,v14,0x10067ebbc,4,v68,v64,v77,&mut v34);
    if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
      v184 = v165;
      v185 = v166;
      v186 = v167;
      v187 = v168;
      v188 = v169;
      v189 = v170;
      v190 = v171;
      v176 = v157;
      v177 = v158 as *mut *const ();
      v178 = v159;
      v179 = v160;
      v180 = v161;
      v181 = v162;
      v182 = v163;
      v183 = v164;
      v174 = CONCAT71(v155,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
      v173 = ((v48 as u64) >> 0x38) as u8;
      v172 = ((v48 as u64) >> 0x10) as [u8; 5];
      v38 = v48 as u16;
      v34._7_1_ = ((v33 as u64) >> 0x38) as u8;
      v34._5_2_ = ((v33 as u64) >> 0x28) as u16;
      v34._4_1_ = ((v33 as u64) >> 0x20) as u8;
      v34._0_4_ = v33 as u32;
      v175 = v156 as *mut *const ();
      if v33 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        v87 = (v33 as i64 + 0x7ffffffffffffffa) as *mut u8;
        if v33 <= (0x8000000000000005 as *mut *mut *mut *mut *mut *mut *mut i64) {
          v87 = 0x5 as *mut u8;
        }
        if 4 <= (v87 as i64) { // branch-flip
          if v87 != 0x4 as *mut u8 { // branch-flip
            if v87 == 0x5 as *mut u8 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v33);
            }
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
          }
        }
        else if v87 != 0x2 as *mut u8 { // branch-flip
          if v87 == 0x3 as *mut u8 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
          }
        }
        else {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v34 as u64 | 8);
        }
      }
      v74 = 0;
      *((a0 as i64 + 1) as *mut u8) = 0;
    }
    else {
      a0[1] = v48 as *mut *mut *mut *mut *mut i64;
      v74 = 1;
    }
    *(a0 as *mut u8) = v74;
    if v72 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
    }
// label_100021440:
    v70 = *(&mut a1[1][8] as *mut i64);
    if (v70 != -1 && (v70 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[2] as *mut u64),v70,1);
    }
    v77 = *v119;
    if v77 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
      return;
    }
    if (0x8000000000000016 as *mut *mut *mut *mut *mut *mut i64) <= v77 {
      return;
    }
    v90 = v77 as u64 ^ 0x8000000000000000;
    if 0 <= (v77 as i64) {
      v90 = 0x14;
    }
    if v90 - 9 <= 0xc {
      return;
    }
    if 6 < v90 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta13ThreadCommandEBD_(v119); // return-dupe
      return;
    }
    if 1 << (v90 & 0x3f) & 0x5a != 0 {
      return;
    }
    if v90 != 2 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta13ThreadCommandEBD_(v119);
      return;
    }
// label_1000214c4:
    v70 = *(&mut a1[5][8] as *mut i64);
// label_10001f944:
    if v70 == 0 {
      return;
    }
    v66 = *(a1[6] as *mut u64); // return-dupe
    v73 = 1; // return-dupe
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73); // return-dupe
    return;
  }
  if v77 != 0x8000000000000016 as *mut *mut *mut *mut *mut *mut i64 { // branch-flip
    if a1[3][3] & 1 == 0 {
      /* kuna: unstructured goto to label_10001b024 */ panic!("kuna: unstructured goto to label_10001b024");
    }
    v70 = v77 as i64 + 0x7fffffffffffffea;
    if v77 <= (0x8000000000000015 as *mut *mut *mut *mut *mut *mut i64) {
      v70 = 5;
    }
    if v70 != 8 { // branch-flip
      if v70 != 7 {
// label_10001b084:
        v57 = 1;
        v70 = *(&mut a1[1][8] as *mut i64);
        /* kuna: unstructured goto to label_10001b090 */ panic!("kuna: unstructured goto to label_10001b090");
      }
    }
    else if *(a1[4] as *mut i64) != -1 {
      /* kuna: unstructured goto to label_10001b084 */ panic!("kuna: unstructured goto to label_10001b084");
    }
// label_10001afb8:
    v59 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(___in_memory_cannot_open_a_Delta_window__use_a_thread_or_db_commandthreaddb_,0x42) as *mut *mut *mut *mut *mut i64;
  }
  else {
    if (a1[3][3] & 1 == 0 && (*(*a1 as *mut i64) == -1)) {
      /* kuna: unstructured goto to label_10001b024 */ panic!("kuna: unstructured goto to label_10001b024");
    }
    v59 = __RINvCs40CL2fjZNU_5delta18invalid_invocationReEB2_(_daemon_commands_reject_paths_and___in_memory__in_memory_cannot_open_a_Delta_window__use_a_thread_or_db_commandthreaddb_,0x2c) as *mut *mut *mut *mut *mut i64;
  }
  a0[1] = v59;
  *(a0 as *mut u8) = 1;
// label_10001b64c:
  v32 = 1;
  v2 = 1;
  v56 = 1;
  v57 = 1;
  v55 = 1;
  v92 = 1;
  v9 = 1;
  v70 = *(*a1 as *mut i64);
// label_10001f7ec:
  if v70 != -1 {
    if v70 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*a1)[8] as *mut u64),v70,1);
    }
  }
  v70 = *(&mut a1[1][8] as *mut i64);
// label_10001c320:
  if v70 != -1 {
    if v70 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[2] as *mut u64),v70,1);
    }
  }
  v77 = *v119;
  if v77 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
    return;
  }
  v70 = v77 as i64 + 0x7fffffffffffffea;
  if v77 <= (0x8000000000000015 as *mut *mut *mut *mut *mut *mut i64) {
    v70 = 5;
  }
  if v70 <= 3 {
    if v70 <= 1 {
      if v70 == 0 {
        return;
      }
      if a1[4][0] & 6 != 2 {
        return;
      }
      v70 = *(&mut a1[4][8] as *mut i64);
      if v70 == 0 {
        return;
      }
      v66 = *(a1[5] as *mut u64); // return-dupe
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    if v70 == 2 {
      if !v32 {
        return;
      }
      v79 = &mut a1[4];
      v90 = *(*v79 as *mut u64) ^ 0x8000000000000000;
      if 0 <= (*(*v79 as *mut u64) as i64) {
        v90 = 4;
      }
      if v90 <= 1 {
        return;
      }
      if 2 <= v90 - 2 { // branch-flip
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v79);
        if *(*v79 as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[4][8] as *mut u64),*(*v79 as *mut i64) * 0x18,8);
        }
        v70 = *(&mut a1[5][8] as *mut i64);
        if v70 == -1 {
          return;
        }
        v81 = 0x58;
      }
      else {
        v70 = *(&mut a1[4][8] as *mut i64);
        v81 = 0x48;
      }
      if v70 == 0 {
        return;
      }
      v66 = *(&mut (*a1)[v81 + 8] as *mut u64);
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    if !v2 {
      return;
    }
    if *(a1[4] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[4][8] as *mut u64),*(a1[4] as *mut i64),1);
    }
    v70 = *(&mut a1[5][8] as *mut i64);
    if v70 == -1 {
      return;
    }
    /* kuna: unstructured goto to label_10001f944 */ panic!("kuna: unstructured goto to label_10001f944");
  }
  if 6 <= v70 {
    if v70 == 6 {
      if v56 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta15WorktreeCommandEBD_(&mut a1[4]);
        return;
      }
      return;
    }
    v57 = v55;
    if v70 != 7 {
      if *(a1[4] as *mut i64) != -1 {
        if v92 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta10OrgCommandEBD_(&mut a1[4]);
          return;
        }
        return;
      }
      if !v9 {
        return;
      }
      v70 = *(&mut a1[4][8] as *mut i64);
      if v70 < 1 {
        return;
      }
      v66 = *(a1[5] as *mut u64);
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
// label_10001f86c:
    if !v57 {
      return;
    }
    v70 = *(a1[4] as *mut i64);
    if v70 == -1 {
      return;
    }
    if v70 == 0 {
      return;
    }
    v66 = *(&mut a1[4][8] as *mut u64); // return-dupe
    v73 = 1;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
    return;
  }
  if v70 == 4 {
    /* kuna: unstructured goto to label_10001f86c */ panic!("kuna: unstructured goto to label_10001f86c");
  }
  v90 = v77 as u64 ^ 0x8000000000000000;
  if 0 <= (v77 as i64) {
    v90 = 0x14;
  }
  match v90 {
    1 => {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta20OptionalProducerArgsEBD_(&mut a1[4]);
      return;
    }
    2 => {
      if *(a1[4] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[4][8] as *mut u64),*(a1[4] as *mut i64),1);
      }
      /* kuna: unstructured goto to label_1000214c4 */ panic!("kuna: unstructured goto to label_1000214c4");
    }
    3 => {
      if *(a1[4] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[4][8] as *mut u64),*(a1[4] as *mut i64),1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta12ProducerArgsEBD_(&mut a1[5][8]);
      return;
    }
    4 => {
      /* kuna: unstructured goto to label_10001fb10 */ panic!("kuna: unstructured goto to label_10001fb10");
    }
    6 => {
      /* kuna: unstructured goto to label_10001fbb4 */ panic!("kuna: unstructured goto to label_10001fbb4");
    }
    9 => {
    }
    10 => {
      if 1 <= *(a1[9] as *mut i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[9][8] as *mut u64),*(a1[9] as *mut i64),1);
      }
      if *(a1[6] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[6][8] as *mut u64),*(a1[6] as *mut i64),1);
      }
      v70 = *(&mut a1[7][8] as *mut i64);
      if v70 == 0 {
        return;
      }
      v66 = *(a1[8] as *mut u64);
      /* kuna: unstructured goto to label_1000214d0 */ panic!("kuna: unstructured goto to label_1000214d0");
    }
    11 => {
      /* kuna: unstructured goto to label_10001fc40 */ panic!("kuna: unstructured goto to label_10001fc40");
    }
    12 => {
    }
    13 => {
    }
    0xe => {
      if *(a1[4] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[4][8] as *mut u64),*(a1[4] as *mut i64),1);
      }
      if 1 <= *(&mut a1[5][8] as *mut i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[6] as *mut u64),*(&mut a1[5][8] as *mut i64),1);
      }
      if 1 <= *(a1[7] as *mut i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[7][8] as *mut u64),*(a1[7] as *mut i64),1);
      }
      if 1 <= *(&mut a1[8][8] as *mut i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[9] as *mut u64),*(&mut a1[8][8] as *mut i64),1);
      }
      v70 = *(a1[10] as *mut i64);
      if v70 < 1 {
        return;
      }
      v66 = *(&mut a1[10][8] as *mut u64);
      /* kuna: unstructured goto to label_1000214d0 */ panic!("kuna: unstructured goto to label_1000214d0");
    }
    15 => {
// label_10001fb10:
      if *(a1[4] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[4][8] as *mut u64),*(a1[4] as *mut i64),1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta20OptionalProducerArgsEBD_(&mut a1[5][8]);
      return;
    }
    16 => {
    }
    0x11 => {
      if 1 <= *(a1[4] as *mut i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[4][8] as *mut u64),*(a1[4] as *mut i64),1);
      }
      v70 = *(&mut a1[5][8] as *mut i64);
      if v70 <= 0 {
        return;
      }
      v66 = *(a1[6] as *mut u64);
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    18 => {
// label_10001fbb4:
      v70 = *(a1[4] as *mut i64);
      if v70 <= 0 {
        return;
      }
      v66 = *(&mut a1[4][8] as *mut u64);
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    0x13 => {
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut a1[5]);
      if *(a1[5] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[5][8] as *mut u64),*(a1[5] as *mut i64) * 0x18,8);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut a1[6][8]);
      v70 = *(&mut a1[6][8] as *mut i64);
      if v70 == 0 {
        return;
      }
      v66 = *(a1[7] as *mut u64);
      v70 *= 0x18; // return-dupe
      v73 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    0x14 => {
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v119);
      if *v119 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[4] as *mut u64),*v119 as i64 * 0x18,8);
      }
      if 1 <= *(&mut a1[9][8] as *mut i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[10] as *mut u64),*(&mut a1[9][8] as *mut i64),1);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut a1[5]);
      if *(a1[5] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[5][8] as *mut u64),*(a1[5] as *mut i64) * 0x18,8);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut a1[6][8]);
      if *(&mut a1[6][8] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[7] as *mut u64),*(&mut a1[6][8] as *mut i64) * 0x18,8);
      }
      v70 = *(a1[8] as *mut i64);
      if v70 == 0 {
        return;
      }
      v66 = *(&mut a1[8][8] as *mut u64);
      /* kuna: unstructured goto to label_1000214d0 */ panic!("kuna: unstructured goto to label_1000214d0");
    }
    0x15 => {
      if 1 <= *(&mut a1[5][8] as *mut i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[6] as *mut u64),*(&mut a1[5][8] as *mut i64),1);
      }
// label_10001fc40:
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut a1[4]);
      v70 = *(a1[4] as *mut i64);
      if v70 == 0 {
        return;
      }
      v66 = *(&mut a1[4][8] as *mut u64);
      v70 *= 0x18;
      v73 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    _ => {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta13ThreadCommandEBD_(v119);
      return;
    }
    
  }
  v70 = *(a1[4] as *mut i64);
  if v70 == 0 {
    return;
  }
  v66 = *(&mut a1[4][8] as *mut u64);
// label_1000214d0:
  v73 = 1;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
  return;
}

// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103fad404; symbol: __RINvMsb_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB6_24WorktreeTextFileSnapshot21to_worktree_text_fileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8Xwf1g8Uyxg_8tools_ui

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsb_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB6_24WorktreeTextFileSnapshot21to_worktree_text_fileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8Xwf1g8Uyxg_8tools_ui(mut a0: *mut u64, mut a1: *mut [u8; 16]) // return-dupe
{
  let mut v1: u8; // stack - 0x2cf | stack - 0x2d0 | stack - 0x570 | stack - 0x798 | w20 | w22 | w8 | w9
  let mut v2: u16; // tmp
  let mut v3: [u8; 16]; // q0 | stack - 0x261 | stack - 0x262 | stack - 0x263 | stack - 0x264 | stack - 0x265 | stack - 0x266 | stack - 0x267 | stack - 0x268 | stack - 0x269 | stack - 0x26e | stack - 0x26f | stack - 0x270 | stack - 0x308 | stack - 0x310 | stack - 0x567 | stack - 0x568 | stack - 0x56e | stack - 0x56f | stack - 0x570 | stack - 0x5d8 | x8 | x9
  let mut v4: [u8; 16]; // q1 | stack - 0x259 | stack - 0x554 | stack - 0x558 | stack - 0x55f | stack - 0x560
  let mut v5: [u8; 16]; // q1 | stack - 0x259 | stack - 0x554 | stack - 0x558 | stack - 0x55f | stack - 0x560
  let mut v6: [u8; 16]; // q1 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x25c | stack - 0x260 | stack - 0x554 | stack - 0x558 | stack - 0x55f | stack - 0x560 | stack - 0x5c8
  let mut v7: [u8; 16]; // d1 | q0 | q1 | stack - 0x547 | stack - 0x548 | stack - 0x54f | stack - 0x550 | stack - 0x740
  let mut v8: [u8; 16]; // d0 | d3 | q0 | q1 | stack - 0x238 | stack - 0x537 | stack - 0x538 | stack - 0x540 | stack - 0x730
  let mut v9: [u8; 16]; // q1 | stack - 0x240 | stack - 0x260 | stack - 0x420
  let mut v10: [u8; 16]; // q0 | stack - 0x230 | stack - 0x250 | stack - 0x410 | stack - 0x547
  let mut v11: [u8; 16]; // d0 | q0 | stack - 0x368 | stack - 0x370
  let mut v12: [u8; 16]; // d1 | q1 | stack - 0x358 | stack - 0x360
  let mut v13: [u8; 16]; // q1 | stack - 0x2b3 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x560
  let mut v14: [u8; 16]; // q1 | stack - 0x2b3 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | stack - 0x560 | w13
  let mut v15: [u8; 16]; // q0 | stack - 0x261 | stack - 0x262 | stack - 0x263 | stack - 0x264 | stack - 0x265 | stack - 0x266 | stack - 0x267 | stack - 0x268 | stack - 0x269 | stack - 0x26e | stack - 0x26f | stack - 0x270 | stack - 0x570 | stack - 0x628 | x8 | x9
  let mut v16: [u8; 7]; // tmp
  let mut v17: [u8; 16]; // q0 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x25c | stack - 0x260
  let mut v18: [u8; 16]; // q0 | q1 | q3 | stack - 0x240 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x25c | stack - 0x260 | stack - 0x400 | stack - 0x430 | stack - 0x678
  let mut v19: [u8; 16]; // q0 | q1 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x25c | stack - 0x260 | stack - 0x447
  let mut v20: [u8; 16]; // q1 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x25c | stack - 0x260 | stack - 0x560 | stack - 0x618
  let mut v21: [u8; 16]; // q0 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x25c | stack - 0x260
  let mut v22: [u8; 16]; // q0 | stack - 0x217 | stack - 0x218 | stack - 0x2d0
  let mut v23: [u8; 16]; // q2 | stack - 0x1f4 | stack - 0x1f8 | stack - 0x2b0
  let mut v24: [u8; 16]; // q3 | stack - 0x1f4 | stack - 0x1f8 | stack - 0x500
  let mut v25: [u8; 16]; // q0 | q1 | ram 0x106fe71f0 | stack - 0x260 | stack - 0x270 | stack - 0x2c7 | stack - 0x318 | stack - 0x450 | stack - 0x570 | stack - 0x7c0 | x1:x0
  let mut v26: [u8; 16]; // stack - 0x688
  let mut v27: [u8; 9]; // tmp
  let mut v28: [u8; 9]; // tmp
  let mut v29: [u8; 9]; // tmp
  let mut v30: [u8; 6]; // stack - 0x26e | stack - 0x2ce | stack - 0x56e
  let mut v31: u8; // stack - 0x26f | stack - 0x2cf | stack - 0x438 | stack - 0x56f | w19 | w20 | w21 | w28
  let mut v32: u8; // stack - 0x26f | stack - 0x44f | w19 | w21
  let mut v33: [u8; 6]; // stack - 0x2ce | stack - 0x56e
  let mut v34: u8; // stack - 0x259 | stack - 0x270 | stack - 0x439 | stack - 0x570 | stack - 0x798 | w22 | w8 | w9
  let mut v35: *mut u8; // stack - 0x388 | x21 | x8
  let mut v36: i64; // d0 | d1 | stack - 0x330 | stack - 0x440 | stack - 0x570 | x19 | x8 | x9
  let mut v37: [u8; 8]; // stack - 0x668
  let mut v38: u8; // stack - 0x448 | stack - 0x450 | w8
  let mut v39: u32; // stack - 0x1f8 | w8
  let mut v40: [u8; 16]; // q0 | stack - 0x310 | stack - 0x680 | stack - 0x690 | stack - 0x6a0 | x19 | x20 | x23
  let mut v41: u8; // stack - 0x2d0 | stack - 0x570 | w8
  let mut v42: [u8; 7]; // stack - 0x248 | stack - 0x428 | stack - 0x55f
  let mut v43: u64; // stack - 0x229 | stack - 0x230 | stack - 0x409 | stack - 0x410 | stack - 0x547
  let mut v44: *mut [u8; 16]; // stack - 0x650 | x0
  let mut v45: *mut [u8; 16]; // stack - 0x600 | x0
  let mut v46: u8; // stack - 0x270 | stack - 0x2d0 | stack - 0x570 | stack - 0x798 | w22 | w8 | w9
  let mut v47: *mut u64; // stack - 0x5b0 | x0
  let mut v48: i64; // d0 | d2 | stack - 0x310 | stack - 0x370
  let mut v49: [u8; 8]; // stack - 0x251 | stack - 0x261 | stack - 0x267 | stack - 0x268 | stack - 0x431 | stack - 0x441 | stack - 0x447 | stack - 0x448 | stack - 0x568 | stack - 0x569 | stack - 0x56a | stack - 0x56b | stack - 0x56c | stack - 0x56d | stack - 0x56e | stack - 0x56f | w8
  let mut v50: i64; // stack - 0x588 | stack - 0x790 | x8 | x9
  let mut v51: *mut [u8; 16]; // stack - 0x3b8 | x8
  let mut v52: [u8; 8]; // stack - 0x2c7 | stack - 0x2c8 | stack - 0x568 | w10 | w20 | w25
  let mut v53: u8; // stack - 0x251 | stack - 0x268 | stack - 0x2c8 | stack - 0x431 | stack - 0x568 | w20 | w25 | w26 | w8
  let mut v54: [u8; 7]; // stack - 0x267 | stack - 0x268 | stack - 0x447 | stack - 0x448 | stack - 0x450 | w10
  let mut v55: i64; // d0 | stack - 0x310 | stack - 0x3a0 | x19 | x27 | x8
  let mut v56: [u8; 7]; // stack - 0x250 | stack - 0x2c1 | stack - 0x2c2 | stack - 0x2c3 | stack - 0x2c4 | stack - 0x2c5 | stack - 0x2c6 | stack - 0x2c7 | stack - 0x430 | stack - 0x567
  let mut v57: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x308 | stack - 0x310 | stack - 0x368 | stack - 0x370 | stack - 0x570 | stack - 0x5d8 | stack - 0x690
  let mut v58: [u64; 19]; // stack - 0xf8
  let mut v59: [i64; 3]; // stack - 0x5f8 | x9
  let mut v60: u64; // stack - 0x1e9 | stack - 0x1f0 | stack - 0x507
  let mut v61: bool; // tmpzr | zr
  let mut v62: i32; // stack - 0x557 | w0 | w11 | w12 | w8
  let mut v63: *mut [u8; 16]; // stack - 0x248 | stack - 0x270 | stack - 0x5d8 | stack - 0x628 | stack - 0x7e0 | stack - 0x7f0 | x0 | x21
  let mut v64: *mut [u8; 16]; // stack - 0x1f8 | stack - 0x230 | stack - 0x680 | stack - 0x7c8 | x0 | x11 | x21 | x23 | x8 | x9
  let mut v65: *mut u64; // stack - 0x220 | stack - 0x270 | stack - 0x380 | stack - 0x5b0 | stack - 0x5d8 | stack - 0x628 | stack - 0x7a0 | x0 | x10 | x19 | x20 | x26 | x8 | x9
  let mut v66: *mut [u8; 16]; // stack - 0x7e8 | x0
  let mut v67: *mut [u8; 16]; // stack - 0x810 | x0 | x23
  let mut v68: *mut [u8; 16]; // stack - 0x230 | stack - 0x268 | stack - 0x3a8 | stack - 0x5d8 | stack - 0x5e0 | stack - 0x678 | stack - 0x790 | stack - 0x7c8 | stack - 0x808 | x0 | x1 | x20 | x21 | x22 | x23 | x25 | x8 | x9
  let mut v69: *mut i64; // x0 | x20 | x8
  let mut v70: *mut u64; // stack - 0x5d8 | x0
  let mut v71: u64; // q0 | stack - 0x210 | stack - 0x268 | x0 | x10 | x19 | x25 | x8
  let mut v72: u64; // stack - 0x250 | x1 | x24 | x25
  let mut v73: u8; // w8
  let mut v74: u8; // w12 | w26 | w8
  let mut v75: u32; // w8
  let mut v76: *mut u8; // stack - 0x268 | stack - 0x2f0 | stack - 0x5b8 | stack - 0x608 | x8
  let mut v77: *mut i64; // stack - 0x108 | stack - 0x580 | stack - 0x7f8 | stack - 0x830 | x10 | x26 | x27 | x8
  let mut v78: *mut i64; // stack - 0x7b0 | x10 | x8 | x9
  let mut v79: *mut u8; // stack - 0x378 | x19 | x20 | x8
  let mut v80: i64; // d0 | d2 | stack - 0x258 | stack - 0x259 | stack - 0x2d0 | stack - 0x398 | stack - 0x3a0 | stack - 0x570 | x1 | x19 | x21 | x27 | x8 | x9
  let mut v81: u64; // x8
  let mut v82: *mut u64; // x26 | x9
  let mut v83: *mut u64; // x9
  let mut v84: *mut u8; // x10 | x26 | x8
  let mut v85: *mut u8; // x10
  let mut v86: i64; // d0 | stack - 0x239 | stack - 0x248 | stack - 0x260 | stack - 0x3a0 | stack - 0x550 | x10 | x11 | x19 | x27 | x8
  let mut v87: u64; // d0 | d2 | q0 | q2 | stack - 0x248 | stack - 0x268 | stack - 0x287 | stack - 0x320 | stack - 0x410 | stack - 0x438 | stack - 0x448 | stack - 0x450 | stack - 0x548 | x12 | x20 | x21 | x28 | x8
  let mut v88: *mut u64; // stack - 0x270 | stack - 0x380 | stack - 0x7a0 | x0 | x10 | x19 | x20 | x26 | x8
  let mut v89: i64; // d1 | q0 | stack - 0x297 | stack - 0x320 | stack - 0x328 | stack - 0x3a0 | stack - 0x3b0 | stack - 0x420 | stack - 0x438 | stack - 0x448 | stack - 0x450 | stack - 0x588 | stack - 0x6a0 | stack - 0x790 | stack - 0x820 | stack - 0x840 | x0 | x1 | x19 | x20 | x21 | x26 | x27 | x8 | x9
  let mut v90: i64; // d0 | q0 | q1 | stack - 0x201 | stack - 0x221 | stack - 0x249 | stack - 0x270 | stack - 0x28f | stack - 0x2b8 | stack - 0x330 | stack - 0x398 | stack - 0x418 | stack - 0x440 | stack - 0x518 | stack - 0x538 | stack - 0x560 | stack - 0x567 | stack - 0x570 | stack - 0x790 | stack - 0x7a8 | x10 | x19 | x20 | x28 | x8 | x9
  let mut v91: *mut u8; // stack - 0x388 | stack - 0x7a8 | x21 | x8 | x9
  let mut v92: u8; // stack - 0x2c8 | stack - 0x448 | stack - 0x568 | stack - 0x56f | stack - 0x570 | stack - 0x798 | w20 | w22 | w25 | w26 | w8 | w9
  let mut v93: *mut (); // x22
  let mut v94: u64; // d0 | d2 | q0 | q1 | stack - 0x250 | stack - 0x258 | stack - 0x270 | stack - 0x2d0 | stack - 0x308 | stack - 0x450 | stack - 0x550 | stack - 0x567 | stack - 0x570 | stack - 0x5d0 | stack - 0x698 | stack - 0x798 | stack - 0x818 | x0 | x19 | x22 | x27 | x9
  let mut v95: *mut [u8; 16]; // stack - 0x1f8 | stack - 0x230 | stack - 0x3a8 | stack - 0x680 | stack - 0x7c8 | stack - 0x828 | x0 | x1 | x11 | x19 | x2 | x20 | x21 | x22 | x23 | x25 | x27 | x28 | x8 | x9
  let mut v96: u64; // q0 | q2 | stack - 0x251 | stack - 0x55f | stack - 0x568 | x10 | x23 | x9
  let mut v97: u64; // stack - 0x238 | stack - 0x250 | x24 | x28 | x8
  let mut v98: *mut [u8; 16]; // stack - 0x7a0 | stack - 0x7d0 | x10 | x11 | x23 | x24 | x25
  let mut v99: *mut [u8; 16]; // stack - 0x7a0 | stack - 0x7d0 | x10 | x19 | x24 | x25 | x9
  let mut v100: *mut [u8; 16]; // stack - 0x5d8 | stack - 0x7c8 | stack - 0x808 | x0 | x11 | x19 | x20 | x21 | x23 | x27 | x8 | x9
  let mut v101: u64; // q0 | q3 | stack - 0x238 | stack - 0x438 | stack - 0x538 | x28
  let mut v102: u64; // x24 | x28
  let mut v103: [u8; 16]; // d0 | q0
  let mut v104: u64; // q0 | stack - 0x241 | stack - 0x558
  let mut v105: u64; // d2 | q0 | stack - 0x231 | stack - 0x411 | stack - 0x548
  let mut v106: u64; // d1 | q0 | stack - 0x1f9 | stack - 0x510
  let mut v107: u64; // d3 | q0 | q1 | q2 | stack - 0x228 | stack - 0x438 | stack - 0x440 | stack - 0x528 | x19
  let mut v108: [u8; 16]; // d1 | q1
  let mut v109: [u8; 16]; // d1 | q1
  let mut v110: [u8; 16]; // d1 | q1
  let mut v111: [u8; 16]; // d1 | q1
  let mut v112: [u8; 16]; // d1 | q1
  let mut v113: [u8; 16]; // d1 | q1
  let mut v114: [u8; 16]; // d1 | q1
  let mut v115: [u8; 16]; // d1 | q1
  let mut v116: [u8; 16]; // d1 | q1
  let mut v117: [u8; 16]; // d1 | q1
  let mut v118: [u8; 16]; // d1 | q1
  let mut v119: [u8; 16]; // d1 | q1
  let mut v120: [u8; 16]; // d1 | q1
  let mut v121: [u8; 16]; // d1 | q1
  let mut v122: [u8; 16]; // d1 | q1
  let mut v123: [u8; 16]; // d1 | q1
  let mut v124: [u8; 16]; // d1 | q1
  let mut v125: i64; // stack - 0x840 | x26 | x8
  let mut v126: i64; // stack - 0x578 | stack - 0x838 | x9
  let mut v127: *mut i64; // stack - 0x580 | stack - 0x830 | x26 | x27
  let mut v128: *mut [u8; 16]; // stack - 0x828 | x0 | x22 | x8
  let mut v129: i64; // stack - 0x6a0 | stack - 0x820 | x20 | x9
  let mut v130: u64; // stack - 0x698 | stack - 0x818 | x19 | x8
  let mut v131: *mut [u8; 16]; // stack - 0x810 | x0 | x23 | x8
  let mut v132: *mut [u8; 16]; // stack - 0x808 | x0 | x20 | x21
  let mut v133: *mut *mut [u8; 16]; // stack - 0x200 | stack - 0x800 | x10 | x8
  let mut v134: *mut [u8; 16]; // stack - 0x7f0 | x0 | x9
  let mut v135: *mut [u8; 16]; // stack - 0x7e8 | x0 | x8
  let mut v136: *mut [u8; 16]; // stack - 0x7e0 | x0 | x8
  let mut v137: *mut [u8; 16]; // stack - 0x7a0 | stack - 0x7d0 | x10 | x24 | x25
  let mut v138: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe71f0 | stack - 0x7b8 | stack - 0x7c0
  let mut v139: i64; // stack - 0x398 | stack - 0x790 | x19 | x8 | x9
  let mut v140: i64; // d0 | stack - 0x310 | stack - 0x3a0 | stack - 0x780
  let mut v141: i64; // q0 | stack - 0x308 | stack - 0x398 | stack - 0x778
  let mut v142: u64; // stack - 0x300 | stack - 0x390 | stack - 0x770 | x8 | x9
  let mut v143: u64; // d0 | d1 | stack - 0x760
  let mut v144: u64; // q0 | q1 | stack - 0x758
  let mut v145: u64; // d0 | d1 | stack - 0x750
  let mut v146: u64; // q0 | q1 | stack - 0x748
  let mut v147: i64; // d0 | d1 | stack - 0x530 | stack - 0x720
  let mut v148: u64; // q0 | q1 | stack - 0x718
  let mut v149: i64; // d0 | d1 | stack - 0x520 | stack - 0x710
  let mut v150: u64; // q0 | q1 | stack - 0x708
  let mut v151: u64; // d0 | d1 | stack - 0x700
  let mut v152: u64; // q0 | q1 | stack - 0x6f8
  let mut v153: u64; // d0 | d1 | stack - 0x6f0
  let mut v154: u64; // q0 | q1 | stack - 0x6e8
  let mut v155: u64; // d0 | d1 | stack - 0x6e0
  let mut v156: u64; // q0 | q1 | stack - 0x6d8
  let mut v157: u64; // d0 | d1 | stack - 0x4e0 | stack - 0x6d0
  let mut v158: u64; // q0 | q1 | stack - 0x4d8 | stack - 0x6c8
  let mut v159: u64; // d0 | d1 | stack - 0x4d0 | stack - 0x6c0
  let mut v160: u64; // q0 | q1 | stack - 0x4c8 | stack - 0x6b8
  let mut v161: u64; // stack - 0x1c0 | stack - 0x4c0 | stack - 0x6b0 | x8
  let mut v162: [u8; 16]; // d0 | q0 | q1 | stack - 0x300 | stack - 0x680 | stack - 0x688 | stack - 0x690 | stack - 0x6a0
  let mut v163: *mut [u8; 16]; // q0 | stack - 0x300 | stack - 0x680 | x23 | x8
  let mut v164: *mut [u8; 16]; // stack - 0x678 | stack - 0x790 | x0 | x22 | x8
  let mut v165: u32; // stack - 0x670
  let mut v166: u32; // stack - 0x66c
  let mut v167: u64; // stack - 0x660
  let mut v168: u64; // stack - 0x658
  let mut v169: u64; // stack - 0x648
  let mut v170: u64; // stack - 0x630
  let mut v171: *mut u8; // stack - 0x550 | stack - 0x608 | x8
  let mut v172: *mut [u8; 16]; // stack - 0x5e0 | x8
  let mut v173: *mut u8; // stack - 0x2f0 | stack - 0x550 | stack - 0x5b8 | x8
  let mut v174: u64; // stack - 0x5a8
  let mut v175: u64; // stack - 0x590
  let mut v176: *mut i64; // stack - 0x580 | x27
  let mut v177: i64; // stack - 0x578 | x9
  let mut v178: u8; // stack - 0x26f | stack - 0x2cf | stack - 0x56f | w20
  let mut v179: u8; // stack - 0x56e
  let mut v180: u8; // stack - 0x56d
  let mut v181: u8; // stack - 0x56c
  let mut v182: u8; // stack - 0x56b
  let mut v183: u8; // stack - 0x56a
  let mut v184: u8; // stack - 0x269 | stack - 0x569
  let mut v185: u8; // stack - 0x249 | stack - 0x259 | stack - 0x2c0 | stack - 0x429 | stack - 0x560
  let mut v186: u32; // stack - 0x258 | stack - 0x557 | stack - 0x558
  let mut v187: u32; // stack - 0x554
  let mut v188: u8; // stack - 0x239 | stack - 0x419 | stack - 0x439 | stack - 0x550
  let mut v189: [u8; 7]; // stack - 0x418 | stack - 0x54f
  let mut v190: u8; // stack - 0x231 | stack - 0x411 | stack - 0x431 | stack - 0x548
  let mut v191: [u8; 7]; // stack - 0x230 | stack - 0x410 | stack - 0x430 | stack - 0x547
  let mut v192: i64; // d0 | d1 | d3 | q2 | stack - 0x229 | stack - 0x240 | stack - 0x409 | stack - 0x540 | x8
  let mut v193: u8; // stack - 0x221 | stack - 0x238 | stack - 0x421 | stack - 0x538
  let mut v194: [u8; 7]; // stack - 0x220 | stack - 0x420 | stack - 0x537
  let mut v195: i64; // d0 | d1 | d2 | q0 | stack - 0x219 | stack - 0x230 | stack - 0x530
  let mut v196: u8; // stack - 0x211 | stack - 0x2c0 | stack - 0x411 | stack - 0x528
  let mut v197: [u8; 7]; // stack - 0x210 | stack - 0x2bf | stack - 0x410 | stack - 0x527
  let mut v198: i64; // d0 | d1 | q0 | q1 | stack - 0x209 | stack - 0x220 | stack - 0x2b8 | stack - 0x520 | x9
  let mut v199: u8; // stack - 0x201 | stack - 0x218 | stack - 0x401 | stack - 0x518
  let mut v200: [u8; 7]; // stack - 0x200 | stack - 0x400 | stack - 0x517
  let mut v201: u8; // stack - 0x1f9 | stack - 0x3f9 | stack - 0x510
  let mut v202: [u8; 7]; // stack - 0x50f
  let mut v203: u8; // stack - 0x1f1 | stack - 0x508
  let mut v204: [u8; 7]; // stack - 0x1f0 | stack - 0x507
  let mut v205: u8; // stack - 0x500
  let mut v206: [u8; 7]; // stack - 0x4ff
  let mut v207: u8; // stack - 0x4f8
  let mut v208: [u8; 7]; // stack - 0x4f7
  let mut v209: u8; // stack - 0x4f0
  let mut v210: [u8; 7]; // stack - 0x3d8 | stack - 0x4ef
  let mut v211: u8; // stack - 0x3d1 | stack - 0x4e8
  let mut v212: [u8; 7]; // stack - 0x3d0 | stack - 0x4e7
  let mut v213: [u8; 16]; // d1 | q0 | q1 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x3c9 | stack - 0x4d8 | stack - 0x4e0
  let mut v214: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x4c8 | stack - 0x4d0
  let mut v215: u64; // stack - 0x1c0 | stack - 0x4c0 | x8
  let mut v216: u8; // stack - 0x44f | w19
  let mut v217: [u8; 6]; // stack - 0x44e
  let mut v218: u8; // stack - 0x261 | stack - 0x2b8 | stack - 0x441 | stack - 0x558
  let mut v219: [u8; 7]; // stack - 0x440
  let mut v220: u8; // stack - 0x259 | stack - 0x270 | stack - 0x439 | w9
  let mut v221: u8; // stack - 0x26f | stack - 0x438 | w28
  let mut v222: [u8; 6]; // stack - 0x437
  let mut v223: u8; // stack - 0x251 | stack - 0x431 | stack - 0x568
  let mut v224: [u8; 7]; // stack - 0x250 | stack - 0x2a7 | stack - 0x430 | stack - 0x567
  let mut v225: u8; // stack - 0x249 | stack - 0x2a0 | stack - 0x429 | stack - 0x560
  let mut v226: [u8; 7]; // stack - 0x248 | stack - 0x29f | stack - 0x428 | stack - 0x55f
  let mut v227: u8; // stack - 0x241 | stack - 0x298 | stack - 0x421
  let mut v228: [u8; 7]; // stack - 0x240 | stack - 0x420
  let mut v229: u8; // stack - 0x239 | stack - 0x419 | stack - 0x550
  let mut v230: [u8; 7]; // stack - 0x418 | stack - 0x54f
  let mut v231: u8; // stack - 0x231 | stack - 0x411 | stack - 0x548
  let mut v232: [u8; 7]; // stack - 0x230 | stack - 0x410 | stack - 0x547
  let mut v233: u8; // stack - 0x229 | stack - 0x409
  let mut v234: [u8; 7]; // stack - 0x228 | stack - 0x27f | stack - 0x408
  let mut v235: u8; // stack - 0x401
  let mut v236: [u8; 7]; // stack - 0x400
  let mut v237: u8; // stack - 0x3f9
  let mut v238: u64; // q0 | stack - 0x3f8 | stack - 0x50f
  let mut v239: u64; // d0 | stack - 0x3f0 | stack - 0x507
  let mut v240: u64; // q0 | stack - 0x3e8 | stack - 0x4ff
  let mut v241: u64; // d1 | d2 | stack - 0x3e0 | stack - 0x4f7
  let mut v242: [u8; 7]; // stack - 0x3d8
  let mut v243: u8; // stack - 0x3d1
  let mut v244: [u8; 7]; // stack - 0x3d0
  let mut v245: u64; // q0 | stack - 0x3c9 | stack - 0x4e0
  let mut v246: i64; // stack - 0x3b0 | x0 | x8
  let mut v247: *mut [u8; 16]; // stack - 0x3a8 | x1 | x2 | x20 | x28 | x8
  let mut v248: i64; // q0 | stack - 0x308 | stack - 0x398 | x19 | x8 | x9
  let mut v249: u64; // stack - 0x300 | stack - 0x390 | x8
  let mut v250: *mut u64; // stack - 0x380 | x20 | x8
  let mut v251: *mut u8; // stack - 0x378 | stack - 0x690 | x19 | x20 | x8
  let mut v252: i64; // q0 | q2 | stack - 0x308 | stack - 0x368
  let mut v253: u64; // d1 | stack - 0x300 | stack - 0x360 | x8
  let mut v254: u64; // q1 | stack - 0x2f8 | stack - 0x358
  let mut v255: [u8; 16]; // d2 | q0 | q2 | stack - 0x350
  let mut v256: i64; // q0 | q1 | stack - 0x328 | stack - 0x448 | stack - 0x450 | stack - 0x568 | w9 | x20 | x8
  let mut v257: [u8; 16]; // d0 | q0 | stack - 0x320 | stack - 0x558 | stack - 0x560 | x20 | x21
  let mut v258: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x2f8 | stack - 0x300 | stack - 0x358 | stack - 0x360 | stack - 0x560 | stack - 0x5c8 | x8
  let mut v259: [u8; 16]; // d0 | q0 | stack - 0x2f0 | stack - 0x350
  let mut v260: u8; // stack - 0x2cf | stack - 0x56f | w20
  let mut v261: [u8; 6]; // stack - 0x2ce | stack - 0x56e
  let mut v262: u8; // stack - 0x211 | stack - 0x2c0 | stack - 0x528 | stack - 0x560
  let mut v263: [u8; 7]; // stack - 0x210 | stack - 0x2bf | stack - 0x527 | stack - 0x55f
  let mut v264: u8; // stack - 0x209 | stack - 0x2b8 | stack - 0x441
  let mut v265: i32; // stack - 0x2b7 | w13
  let mut v266: u32; // stack - 0x2b3 | w10
  let mut v267: u8; // stack - 0x2af | w10
  let mut v268: [u8; 6]; // stack - 0x2ae | stack - 0x437
  let mut v269: u8; // stack - 0x2a8 | stack - 0x431
  let mut v270: [u8; 7]; // stack - 0x2a7 | stack - 0x430
  let mut v271: u8; // stack - 0x1f1 | stack - 0x2a0 | stack - 0x429 | stack - 0x508
  let mut v272: [u8; 7]; // stack - 0x1f0 | stack - 0x29f | stack - 0x428 | stack - 0x507
  let mut v273: u8; // stack - 0x298 | stack - 0x421 | w10
  let mut v274: i64; // d1 | stack - 0x297 | stack - 0x420 | x10 | x11
  let mut v275: i64; // q1 | stack - 0x28f | stack - 0x418 | x12
  let mut v276: u64; // d0 | d2 | stack - 0x287 | stack - 0x410 | w10 | w14
  let mut v277: [u8; 7]; // stack - 0x27f | stack - 0x408
  let mut v278: i32; // stack - 0x278 | w10
  let mut v279: u32; // stack - 0x274
  let mut v280: u8; // stack - 0x26f | stack - 0x438 | stack - 0x56f | w19 | w21 | w28
  let mut v281: [u8; 5]; // stack - 0x26e
  let mut v282: u8; // stack - 0x269 | stack - 0x570
  let mut v283: u32; // stack - 0x260 | w8 | w9
  let mut v284: u32; // stack - 0x25c | stack - 0x270 | stack - 0x439 | w9
  let mut v285: u32; // stack - 0x258 | stack - 0x558
  let mut v286: u8; // stack - 0x254
  let mut v287: u16; // stack - 0x253
  let mut v288: u8; // stack - 0x251 | stack - 0x431 | stack - 0x568
  let mut v289: [u8; 7]; // stack - 0x250 | stack - 0x430 | stack - 0x567
  let mut v290: u8; // stack - 0x249 | stack - 0x429 | stack - 0x560
  let mut v291: u8; // stack - 0x241 | stack - 0x421
  let mut v292: [u8; 7]; // stack - 0x240 | stack - 0x420
  let mut v293: u8; // stack - 0x239 | stack - 0x419 | stack - 0x550
  let mut v294: u8; // stack - 0x238 | stack - 0x538
  let mut v295: [u8; 6]; // stack - 0x237
  let mut v296: u8; // stack - 0x231 | stack - 0x411 | stack - 0x548
  let mut v297: [u8; 7]; // stack - 0x228 | stack - 0x408
  let mut v298: u8; // stack - 0x221 | stack - 0x538
  let mut v299: [u8; 7]; // stack - 0x220 | stack - 0x537
  let mut v300: u8; // stack - 0x219
  let mut v301: u8; // stack - 0x218
  let mut v302: [u8; 6]; // stack - 0x217
  let mut v303: u8; // stack - 0x211 | stack - 0x2c0 | stack - 0x528
  let mut v304: [u8; 7]; // stack - 0x210 | stack - 0x2bf | stack - 0x527
  let mut v305: u8; // stack - 0x209 | stack - 0x2b8
  let mut v306: [u8; 7]; // stack - 0x208
  let mut v307: u8; // stack - 0x201 | stack - 0x518
  let mut v308: [u8; 7]; // stack - 0x200 | stack - 0x517
  let mut v309: u8; // stack - 0x1f9 | stack - 0x510
  let mut v310: u32; // stack - 0x1f4
  let mut v311: u64; // q0 | stack - 0x1e8 | stack - 0x4e8
  let mut v312: u64; // d1 | stack - 0x1e0 | stack - 0x4e0
  let mut v313: u64; // q1 | stack - 0x1d8 | stack - 0x4d8
  let mut v314: u64; // d2 | stack - 0x1d0 | stack - 0x4d0
  let mut v315: u64; // q2 | stack - 0x1c8 | stack - 0x4c8
  let mut v316: u64; // stack - 0x1c0 | x8
  let mut v317: u8; // stack - 0x198
  let mut v318: *mut i64; // stack - 0x108 | x10
  let mut v319: u32; // stack - 0x100 | w8
  let mut v320: [u8; 7]; // stack - 0x248 | stack - 0x2bf | stack - 0x428 | stack - 0x55f
  
  v125 = 0;
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v34,*(&mut a1[0xe][8] as *mut u64),*(a1[0xf] as *mut u64));
  if CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34))) != 1 { // branch-flip
    v94 = CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0]));
    v68 = CONCAT44(v284,v283) as *mut [u8; 16];
    v95 = (*(&mut a1[0xb][8] as *mut i64) * 0x28) as *mut [u8; 16];
    v84 = *(a1[0xb] as *mut *mut u8);
    v100 = v95;
    loop {
      v98 = v100;
      if v98 == core::ptr::null_mut__ {
        break;
      }
      v85 = &mut v84[0x28];
      v74 = *v84;
      v84 = v85;
      v100 = &mut v98[-3][8] as *mut [u8; 16];
      if !(v74 != 0x2) {
        break;
      }
    }
    v35 = core::ptr::null_mut__;
    v250 = 0x8 as *mut u64;
    v251 = core::ptr::null_mut__;
    v36 = 0;
    v256 = 8;
    v25._8_8_ = 0;
    v25._0_8_ = v257._8_8_;
    v257._0_16_ = v25._0_16_ << 0x40;
    if *(&mut a1[0xb][8] as *mut i64) != 0 {
      v89 = 0;
      v99 = core::ptr::null_mut__;
      v100 = core::ptr::null_mut__;
      v84 = &mut (*(a1[0xb] as *mut *mut u8))[0x10];
      v64 = v95;
      loop {
        v79 = v251;
        if v84[-0x10] != b'\0' { // branch-flip
          if v84[-0x10] != 0x1 { // branch-flip
            v25._0_16_ = *(&mut v84[-0xf] as *mut [u8; 16]);
            v49[7] = SUB161(v25._0_16_,0xf);
            v49._1_6_ = SUB166(v25._0_16_,9);
            v49[0] = SUB161(v25._0_16_,8);
            v282 = SUB161(v25._0_16_,7);
            v281 = SUB165(v25._0_16_,2);
            v280 = SUB161(v25._0_16_,1);
            v34 = SUB161(v25._0_16_,0);
            v283 = *(&mut v84[1] as *mut u32);
            v87 = *(&mut v84[8] as *mut u64);
            v90 = *(&mut v84[0x10] as *mut i64);
            if v251 == v35 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v35);
            }
            v65 = &mut v250[v79 as i64 * 7];
            *v65 = v87;
            v65[1] = v90;
            v65[2] = CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34)));
            v65[3] = CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0]));
            *(&mut v65[4] as *mut u32) = v283;
            *(&mut v65[6] as *mut u8) = 4;
            v251 = &mut v79[1];
            v25._0_16_ = a1[0xc];
            v18._0_16_ = a1[0xd];
            v49[7] = SUB161(v25._0_16_,0xf);
            v49._1_6_ = SUB166(v25._0_16_,9);
            v49[0] = SUB161(v25._0_16_,8);
            v282 = SUB161(v25._0_16_,7);
            v281 = SUB165(v25._0_16_,2);
            v280 = SUB161(v25._0_16_,1);
            v34 = SUB161(v25._0_16_,0);
            v288 = SUB161(v18._0_16_,0xf);
            v287 = SUB162(v18._0_16_,0xd);
            v286 = SUB161(v18._0_16_,0xc);
            v285 = SUB164(v18._0_16_,8);
            v284 = SUB164(v18._0_16_,4);
            v283 = SUB164(v18._0_16_,0);
            v87 = v257._0_8_;
            if v257._0_8_ == v36 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v36);
            }
            v65 = (v256 + v87 * 0x40) as *mut u64;
            *v65 = v100 as u64;
            v65[1] = CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34)));
            v65[2] = CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0]));
            v19._4_4_ = v284;
            v19._0_4_ = v283;
            v19._8_4_ = v285;
            v19[0xc] = v286;
            v19._13_2_ = v287;
            v19[0xf] = v288;
            *(&mut v65[3] as *mut [u8; 16]) = v19._0_16_;
            *(&mut v65[5] as *mut u8) = 0;
            v65[6] = 0;
            v65[7] = v90;
            v89 = v87 + 1;
            v257._0_8_ = v89;
            v100 = &mut (*v100)[v90] as *mut [u8; 16];
          }
          else {
            if v98 != core::ptr::null_mut__ { // branch-flip
              v90 = *(&mut v84[-8] as *mut i64);
              if v251 == v35 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v35);
              }
              v65 = &mut v250[v79 as i64 * 7];
              *v65 = v99 as u64;
              v65[1] = v90;
              *(&mut v65[6] as *mut u8) = 5;
              v251 = &mut v79[1];
              v95 = v100;
              v89 = v257._0_8_;
              v100 = &mut (*v100)[v90] as *mut [u8; 16];
            }
            else {
              v95 = v99;
            }
            v25._0_16_ = a1[0xc];
            v18._0_16_ = a1[0xd];
            v49[7] = SUB161(v25._0_16_,0xf);
            v49._1_6_ = SUB166(v25._0_16_,9);
            v49[0] = SUB161(v25._0_16_,8);
            v282 = SUB161(v25._0_16_,7);
            v281 = SUB165(v25._0_16_,2);
            v280 = SUB161(v25._0_16_,1);
            v34 = SUB161(v25._0_16_,0);
            v288 = SUB161(v18._0_16_,0xf);
            v287 = SUB162(v18._0_16_,0xd);
            v286 = SUB161(v18._0_16_,0xc);
            v285 = SUB164(v18._0_16_,8);
            v284 = SUB164(v18._0_16_,4);
            v283 = SUB164(v18._0_16_,0);
            v90 = *(&mut v84[-8] as *mut i64);
            if v89 == v36 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v36);
            }
            v65 = (v256 + v89 * 0x40) as *mut u64;
            *v65 = v95 as u64;
            v65[1] = CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34)));
            v65[2] = CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0]));
            v17._4_4_ = v284;
            v17._0_4_ = v283;
            v17._8_4_ = v285;
            v17[0xc] = v286;
            v17._13_2_ = v287;
            v17[0xf] = v288;
            *(&mut v65[3] as *mut [u8; 16]) = v17._0_16_;
            *(&mut v65[5] as *mut u8) = 0;
            v65[6] = 0;
            v65[7] = v90;
            v89 += 1;
            v257._0_8_ = v89;
            v99 = &mut (*v99)[v90] as *mut [u8; 16];
          }
        }
        else {
          v25._0_16_ = a1[0xc];
          v18._0_16_ = a1[0xd];
          v49[7] = SUB161(v25._0_16_,0xf);
          v49._1_6_ = SUB166(v25._0_16_,9);
          v49[0] = SUB161(v25._0_16_,8);
          v282 = SUB161(v25._0_16_,7);
          v281 = SUB165(v25._0_16_,2);
          v280 = SUB161(v25._0_16_,1);
          v34 = SUB161(v25._0_16_,0);
          v288 = SUB161(v18._0_16_,0xf);
          v287 = SUB162(v18._0_16_,0xd);
          v286 = SUB161(v18._0_16_,0xc);
          v285 = SUB164(v18._0_16_,8);
          v284 = SUB164(v18._0_16_,4);
          v283 = SUB164(v18._0_16_,0);
          v87 = *(&mut v84[-8] as *mut u64);
          v107 = *(v84 as *mut u64);
          v101 = *(&mut v84[8] as *mut u64);
          if v89 == v36 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v36);
          }
          v65 = (v256 + v89 * 0x40) as *mut u64;
          *v65 = v87;
          v65[1] = CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34)));
          v65[2] = CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0]));
          v18._4_4_ = v284;
          v18._0_4_ = v283;
          v18._8_4_ = v285;
          v18[0xc] = v286;
          v18._13_2_ = v287;
          v18[0xf] = v288;
          *(&mut v65[3] as *mut [u8; 16]) = v18._0_16_;
          *(&mut v65[5] as *mut u8) = 1;
          v65[6] = v107;
          v65[7] = v101;
          v89 += 1;
          v257._0_8_ = v89;
        }
        v84 = &mut v84[0x28];
        v64 = &mut v64[-3][8] as *mut [u8; 16];
        v95 = core::ptr::null_mut__;
        if !(v64 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17b0,8) as *mut [u8; 16];
    v25._0_16_ = dat_106fe71f0;
    v100 = a1;
    v64 = v95;
    if v63 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103faf544 */ panic!("kuna: unstructured goto to label_103faf544");
    }
    v103._8_8_ = 1;
    v103._0_8_ = 1;
    *v63 = v103._0_16_;
    v63[1] = dat_106fe71f0;
    v138._0_16_ = dat_106fe71f0;
    *(v63[2] as *mut u32) = 0;
    *(&mut v63[0x72][8] as *mut u32) = 0;
    v282 = ((v63 as u64) >> 0x38) as u8;
    v281 = SUB85((v63 as u64) >> 0x10,0);
    v280 = ((v63 as u64) >> 8) as u8;
    v34 = v63 as u8;
    v49[7] = 0;
    v49[1] = 0;
    v49[2] = 0;
    v49[3] = 0;
    v49[4] = 0;
    v49[5] = 0;
    v49[6] = 0;
    v49[0] = 0;
    v290 = 0;
    v289 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut [u8; 16];
    if v63 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103faf500 */ panic!("kuna: unstructured goto to label_103faf500");
    }
    v108._8_8_ = 1;
    v108._0_8_ = 1;
    *v63 = v108._0_16_;
    v63[1] = v25._0_16_;
    *(v63[2] as *mut u32) = 0;
    *(&mut v63[0x42][8] as *mut u32) = 0;
    v291 = ((v63 as u64) >> 0x38) as u8;
    v42 = SUB87(v63,0);
    v293 = 0;
    v292 = 0;
    v298 = b'\0';
    v297 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf30,8) as *mut [u8; 16];
    if v64 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103faf550 */ panic!("kuna: unstructured goto to label_103faf550");
    }
    v109._8_8_ = 1;
    v109._0_8_ = 1;
    *v64 = v109._0_16_;
    v64[1] = v25._0_16_;
    *((&mut v64[2] as i64 + 0) as *mut u8) = 0;
    *((&mut v64[2] as i64 + 1) as *mut u8) = 0;
    *((&mut v64[2] as i64 + 2) as *mut u8) = 0;
    *((&mut v64[2] as i64 + 3) as *mut u8) = 0;
    *((&mut v64[0x42] as i64 + 8) as *mut u8) = 0;
    *((&mut v64[0x42] as i64 + 9) as *mut u8) = 0;
    *((&mut v64[0x42] as i64 + 10) as *mut u8) = 0;
    *((&mut v64[0x42] as i64 + 0xb) as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut u64;
    if v65 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103faf500 */ panic!("kuna: unstructured goto to label_103faf500");
    }
    *v65 = 1;
    v65[1] = 1;
    *(&mut v65[2] as *mut [u8; 16]) = v25._0_16_;
    *(&mut v65[4] as *mut u32) = 0;
    *(&mut v65[0x85] as *mut u32) = 0;
    v300 = ((v65 as u64) >> 0x38) as u8;
    v299 = SUB87(v65,0);
    v303 = 0;
    v302 = 0;
    v301 = 0;
    v309 = 0;
    v308 = 0;
    v310 = ((v64 as u64) >> 0x20) as u32;
    v39 = v64 as u32;
    v316 = 0;
    v314 = 0;
    v60._7_1_ = 0;
    v60._0_7_ = 0;
    v313 = 0;
    v138._0_8_ = SUB168(v25._0_16_,0); // branch-flip
    v138._8_8_ = SUB168(v25._0_16_,8);
    if v98 != core::ptr::null_mut__ {
      v163 = *(&mut a1[0xc][8] as *mut *mut [u8; 16]);
      v18._0_16_ = a1[0xd];
      v166 = SUB164(v18._0_16_,0xc);
      v165 = SUB164(v18._0_16_,8);
      v164 = SUB168(v18._0_16_,0);
      v40._8_8_ = v250 as u64;
      v40._0_8_ = v35 as u64;
      v162._8_8_ = *(a1[0xc] as *mut u64);
      v162._0_8_ = v251 as u64;
      __RNvMs8_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_18ValidatedUtf8Bytes8to_bytes(v37,&mut a1[0xe]);
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB7_9allocator12ArcAllocatorE6upsertCs8Xwf1g8Uyxg_8tools_ui(&mut v38,&mut v39,v40);
      v89 = CONCAT62(v217,CONCAT11(v216,v38));
      if v89 != -1 {
        if v89 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v218,CONCAT61(v54._1_6_,v54[0])),v89 * 0x38,8);
        }
        (**((CONCAT17(v231,v230) + 0x20) as *mut *mut *const ()))(CONCAT17(v237,v236),CONCAT17(v233,v232),CONCAT17(v235,v234));
      }
      v89 = v256;
      v90 = v36;
      v68 = v257._0_8_ as *mut [u8; 16];
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE25with_parent_tracking_kindCs8Xwf1g8Uyxg_8tools_ui(v40,1);
      v217 = ((v89 as u64) >> 0x10) as [u8; 6];
      v216 = ((v89 as u64) >> 8) as u8;
      v38 = v89 as u8;
      v218 = ((v89 as u64) >> 0x38) as u8;
      v54._1_6_ = SUB86((v89 as u64) >> 8,0);
      v89 += v68 as i64 * 0x40;
      v220 = ((v90 as u64) >> 0x38) as u8;
      v219 = v90 as [u8; 7];
      v223 = ((v89 as u64) >> 0x38) as u8;
      v222 = ((v89 as u64) >> 8) as [u8; 6];
      v221 = v89 as u8;
      v54[0] = v38;
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB13_5delta7DeltaIdEEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB6_9into_iter8IntoIterTINtB11_10FragmentIdB1O_ENtB11_6LengthEENCINvMs6_B11_INtB11_13FragmentIndexB1O_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22from_visible_fragmentsIBP_B4k_EE0EE9from_iterCs8Xwf1g8Uyxg_8tools_ui(&mut v41,&mut v38);
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtCshxvaOLs88l5_5alloc3vec3VecBX_EECs8Xwf1g8Uyxg_8tools_ui(v40,&mut v41,1);
      v89 = v40._0_8_;
      v94 = v40._8_8_;
      v57._0_16_ = v162._0_16_;
      v258._0_8_ = v163 as u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v95 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut [u8; 16];
      if v95 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf520 */ panic!("kuna: unstructured goto to label_103faf520");
      }
      v110._8_8_ = 1;
      v110._0_8_ = 1;
      *v95 = v110._0_16_;
      v95[1] = v25._0_16_;
      *(v95[2] as *mut u32) = 0;
      *(&mut v95[0x62][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v100 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8) as *mut [u8; 16];
      if v100 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf52c */ panic!("kuna: unstructured goto to label_103faf52c");
      }
      v111._8_8_ = 1;
      v111._0_8_ = 1;
      *v100 = v111._0_16_;
      v100[1] = v25._0_16_;
      *((&mut v100[2] as i64 + 0) as *mut u8) = 0;
      *((&mut v100[2] as i64 + 1) as *mut u8) = 0;
      *((&mut v100[2] as i64 + 2) as *mut u8) = 0;
      *((&mut v100[2] as i64 + 3) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 8) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 9) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 10) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 0xb) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      v112._8_8_ = 1;
      v112._0_8_ = 1;
      *v63 = v112._0_16_;
      v63[1] = v25._0_16_;
      *(v63[2] as *mut u32) = 0;
      v136 = v63;
      *(&mut v63[0x132][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
      if v66 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      v113._8_8_ = 1;
      v113._0_8_ = 1;
      *v66 = v113._0_16_;
      v66[1] = v25._0_16_;
      *(v66[2] as *mut u32) = 0;
      v135 = v66;
      *(&mut v66[0x132][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8) as *mut [u8; 16];
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf538 */ panic!("kuna: unstructured goto to label_103faf538");
      }
      v114._8_8_ = 1;
      v114._0_8_ = 1;
      *v63 = v114._0_16_;
      v63[1] = v25._0_16_;
      *(v63[2] as *mut u32) = 0;
      v134 = v63;
      *(&mut v63[0x42][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v67 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut [u8; 16];
      v135 = v66;
      if v67 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf500 */ panic!("kuna: unstructured goto to label_103faf500");
      }
      *((v67 as i64 + 0) as *mut u8) = 1;
      *((v67 as i64 + 1) as *mut u8) = 0;
      *((v67 as i64 + 2) as *mut u8) = 0;
      *((v67 as i64 + 3) as *mut u8) = 0;
      *((v67 as i64 + 4) as *mut u8) = 0;
      *((v67 as i64 + 5) as *mut u8) = 0;
      *((v67 as i64 + 6) as *mut u8) = 0;
      *((v67 as i64 + 7) as *mut u8) = 0;
      *((v67 as i64 + 8) as *mut u8) = 1;
      *((v67 as i64 + 9) as *mut u8) = 0;
      *((v67 as i64 + 10) as *mut u8) = 0;
      *((v67 as i64 + 0xb) as *mut u8) = 0;
      *((v67 as i64 + 0xc) as *mut u8) = 0;
      *((v67 as i64 + 0xd) as *mut u8) = 0;
      *((v67 as i64 + 0xe) as *mut u8) = 0;
      *((v67 as i64 + 0xf) as *mut u8) = 0;
      *(v67[1] as *mut u64) = v138._0_8_;
      *(&mut v67[1][8] as *mut u64) = v138._8_8_;
      *((&mut v67[2] as i64 + 0) as *mut u8) = 0;
      *((&mut v67[2] as i64 + 1) as *mut u8) = 0;
      *((&mut v67[2] as i64 + 2) as *mut u8) = 0;
      *((&mut v67[2] as i64 + 3) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 8) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 9) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 10) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 0xb) as *mut u8) = 0;
      v48 = v57._0_8_;
      v252 = v57._8_8_;
      v253 = v258._0_8_;
      v55 = v57._0_8_;
      v248 = v57._8_8_;
      v249 = v258._0_8_;
      v184 = v282;
      v30._0_5_ = v281;
      v192 = CONCAT17(v293,v292);
      v189 = (CONCAT17(v290,v289) >> 8) as [u8; 7];
      v188 = v289 as u8;
      v191 = SUB87(CONCAT17(v291,v42) >> 8,0);
      v190 = v42 as u8;
      v194 = (CONCAT17(v296,CONCAT61(v295,v294)) >> 8) as [u8; 7];
      v193 = v294;
      v178 = v280;
      v46 = v34;
      v56 = SUB87(CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0])) >> 8,0);
      v53 = v49[0];
      v320 = SUB87(CONCAT44(v284,v283) >> 8,0);
      v185 = v283 as u8;
      v187 = (CONCAT17(v288,CONCAT25(v287,CONCAT14(v286,v285))) >> 0x20) as u32;
      v186 = v285;
      v195 = CONCAT17(v43._7_1_,v43._0_7_);
      v198 = CONCAT17(v300,v299);
      v202 = (CONCAT17(v305,v304) >> 8) as [u8; 7];
      v201 = v304 as u8;
      v204 = SUB87(CONCAT17(v307,v306) >> 8,0);
      v203 = v306 as u8;
      v206 = (CONCAT17(v309,v308) >> 8) as [u8; 7];
      v205 = v308 as u8;
      v208 = (CONCAT44(v310,v39) >> 8) as [u8; 7];
      v207 = v39 as u8;
      v197 = SUB87(CONCAT17(v298,v297) >> 8,0);
      v196 = v297 as u8;
      v200 = (CONCAT17(v303,CONCAT61(v302,v301)) >> 8) as [u8; 7];
      v199 = v301;
      v215 = v316;
      v213._8_8_ = v313;
      v213._0_8_ = v312;
      v214._8_8_ = v315;
      v214._0_8_ = v314;
      v210 = (CONCAT17(v60._7_1_,v60._0_7_) >> 8) as [u8; 7];
      v209 = v60._0_7_ as u8;
      v212 = SUB87(v311,1);
      v211 = v311 as u8;
      v68 = v100;
      v134 = v63;
    }
    else {
      if v68 != core::ptr::null_mut__ {
        v57._0_16_ = a1[0xc];
        v258._0_16_ = a1[0xd];
        v314 = 0;
        v316 = 0;
        v167 = 0;
        v40._0_16_ = ZEXT816(0);
        v26._8_8_ = 0;
        v26._0_8_ = v162._8_8_;
        v162._0_16_ = v26._0_16_ << 0x40;
        v163 = core::ptr::null_mut__;
        v164 = core::ptr::null_mut__;
        v166 = 0;
        v165 = 0;
        __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8Xwf1g8Uyxg_8tools_ui(&mut v38,v40);
        v89 = CONCAT62(v217,CONCAT11(v216,v38));
        v92 = v54[0];
        while v89 != 0 {
          v65 = (v89 + CONCAT17(v220,v219) * 0x20) as *mut u64;
          v54[0] = *(&mut v65[1] as *mut u8);
          if v54[0] == 2 {
            break;
          }
          v87 = *v65;
          v18._0_16_ = *((v89 + CONCAT17(v220,v219) * 0x10 + 0x160) as *mut [u8; 16]);
          v217 = ((v87 as u64) >> 0x10) as [u8; 6];
          v216 = ((v87 as u64) >> 8) as u8;
          v38 = v87 as u8;
          v19._0_16_ = *((v65 as i64 + 9) as *mut [u8; 16]);
          v220 = SUB161(v19._0_16_,0xe);
          v219 = SUB167(v19._0_16_,7);
          v218 = SUB161(v19._0_16_,6);
          v54._1_6_ = SUB166(v19._0_16_,0);
          v87 = v65[3];
          v223 = ((v87 as u64) >> 0x38) as u8;
          v222 = ((v87 as u64) >> 8) as [u8; 6];
          v221 = v87 as u8;
          v227 = SUB161(v18._0_16_,0xf);
          v226 = SUB167(v18._0_16_,8);
          v225 = SUB161(v18._0_16_,7);
          v224 = SUB167(v18._0_16_,0);
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorE6upsertCs8Xwf1g8Uyxg_8tools_ui(&mut v41,&mut v42,&mut v38);
          __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8Xwf1g8Uyxg_8tools_ui(&mut v38,v40);
          v89 = CONCAT62(v217,CONCAT11(v216,v38));
          v92 = v54[0];
        }
        loop {
          v54[0] = v92;
          __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8Xwf1g8Uyxg_8tools_ui(&mut v38,v40);
          v92 = v54[0];
          if !(CONCAT62(v217,CONCAT11(v216,v38)) != 0) {
            break;
          }
        }
        v89 = CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34)));
        v75 = *((v89 + 0x20) as *mut u32);
        v165 = 0;
        v40._0_16_ = ZEXT816(0);
        v164 = core::ptr::null_mut__;
        v163 = core::ptr::null_mut__;
        v162._0_16_ = v40._0_16_; // branch-flip
        if v75 != 0 {
          v90 = v75 as u64 * 0x38;
          v89 += 0x28;
          loop {
            v80 = v89 + 0x38;
            __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v40,v89,1);
            v90 -= 0x38;
            v89 = v80;
            if !(v90 != 0) {
              break;
            }
          }
          v64 = v40._0_8_ as *mut [u8; 16];
        }
        else {
          v64 = core::ptr::null_mut__;
        }
        __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE6insertCs8Xwf1g8Uyxg_8tools_ui(&mut v34,v64,v94,v68);
        v40._0_16_ = v57._0_16_;
        v162._0_16_ = v258._0_16_;
        v163 = v64;
        v164 = v68;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorE6upsertCs8Xwf1g8Uyxg_8tools_ui(&mut v38,&mut v42,v40);
      }
      v89 = v256;
      v90 = v36;
      v68 = v257._0_8_ as *mut [u8; 16];
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE25with_parent_tracking_kindCs8Xwf1g8Uyxg_8tools_ui(v40,1);
      v217 = ((v89 as u64) >> 0x10) as [u8; 6];
      v216 = ((v89 as u64) >> 8) as u8;
      v38 = v89 as u8;
      v218 = ((v89 as u64) >> 0x38) as u8;
      v54._1_6_ = SUB86((v89 as u64) >> 8,0);
      v89 += v68 as i64 * 0x40;
      v220 = ((v90 as u64) >> 0x38) as u8;
      v219 = v90 as [u8; 7];
      v223 = ((v89 as u64) >> 0x38) as u8;
      v222 = ((v89 as u64) >> 8) as [u8; 6];
      v221 = v89 as u8;
      v54[0] = v38;
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB13_5delta7DeltaIdEEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB6_9into_iter8IntoIterTINtB11_10FragmentIdB1O_ENtB11_6LengthEENCINvMs6_B11_INtB11_13FragmentIndexB1O_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22from_visible_fragmentsIBP_B4k_EE0EE9from_iterCs8Xwf1g8Uyxg_8tools_ui(&mut v41,&mut v38);
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtCshxvaOLs88l5_5alloc3vec3VecBX_EECs8Xwf1g8Uyxg_8tools_ui(v40,&mut v41,1);
      v89 = v40._0_8_;
      v94 = v40._8_8_;
      v57._0_16_ = v162._0_16_;
      v258._0_8_ = v163 as u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v95 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut [u8; 16];
      if v95 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf520 */ panic!("kuna: unstructured goto to label_103faf520");
      }
      v115._8_8_ = 1;
      v115._0_8_ = 1;
      *v95 = v115._0_16_;
      v95[1] = v25._0_16_;
      *(v95[2] as *mut u32) = 0;
      *(&mut v95[0x62][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v100 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8) as *mut [u8; 16];
      if v100 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf52c */ panic!("kuna: unstructured goto to label_103faf52c");
      }
      v116._8_8_ = 1;
      v116._0_8_ = 1;
      *v100 = v116._0_16_;
      v100[1] = v25._0_16_;
      *((&mut v100[2] as i64 + 0) as *mut u8) = 0;
      *((&mut v100[2] as i64 + 1) as *mut u8) = 0;
      *((&mut v100[2] as i64 + 2) as *mut u8) = 0;
      *((&mut v100[2] as i64 + 3) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 8) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 9) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 10) as *mut u8) = 0;
      *((&mut v100[0x122] as i64 + 0xb) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      v117._8_8_ = 1;
      v117._0_8_ = 1;
      *v63 = v117._0_16_;
      v63[1] = v25._0_16_;
      *(v63[2] as *mut u32) = 0;
      v136 = v63;
      *(&mut v63[0x132][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
      if v66 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      v118._8_8_ = 1;
      v118._0_8_ = 1;
      *v66 = v118._0_16_;
      v66[1] = v25._0_16_;
      *(v66[2] as *mut u32) = 0;
      v135 = v66;
      *(&mut v66[0x132][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8) as *mut [u8; 16];
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf538 */ panic!("kuna: unstructured goto to label_103faf538");
      }
      v119._8_8_ = 1;
      v119._0_8_ = 1;
      *v63 = v119._0_16_;
      v63[1] = v25._0_16_;
      *(v63[2] as *mut u32) = 0;
      v134 = v63;
      *(&mut v63[0x42][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v67 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut [u8; 16];
      if v67 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf500 */ panic!("kuna: unstructured goto to label_103faf500");
      }
      *((v67 as i64 + 0) as *mut u8) = 1;
      *((v67 as i64 + 1) as *mut u8) = 0;
      *((v67 as i64 + 2) as *mut u8) = 0;
      *((v67 as i64 + 3) as *mut u8) = 0;
      *((v67 as i64 + 4) as *mut u8) = 0;
      *((v67 as i64 + 5) as *mut u8) = 0;
      *((v67 as i64 + 6) as *mut u8) = 0;
      *((v67 as i64 + 7) as *mut u8) = 0;
      *((v67 as i64 + 8) as *mut u8) = 1;
      *((v67 as i64 + 9) as *mut u8) = 0;
      *((v67 as i64 + 10) as *mut u8) = 0;
      *((v67 as i64 + 0xb) as *mut u8) = 0;
      *((v67 as i64 + 0xc) as *mut u8) = 0;
      *((v67 as i64 + 0xd) as *mut u8) = 0;
      *((v67 as i64 + 0xe) as *mut u8) = 0;
      *((v67 as i64 + 0xf) as *mut u8) = 0;
      *(v67[1] as *mut u64) = v138._0_8_;
      *(&mut v67[1][8] as *mut u64) = v138._8_8_;
      *((&mut v67[2] as i64 + 0) as *mut u8) = 0;
      *((&mut v67[2] as i64 + 1) as *mut u8) = 0;
      *((&mut v67[2] as i64 + 2) as *mut u8) = 0;
      *((&mut v67[2] as i64 + 3) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 8) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 9) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 10) as *mut u8) = 0;
      *((&mut v67[0x52] as i64 + 0xb) as *mut u8) = 0;
      v48 = v57._0_8_;
      v252 = v57._8_8_;
      v253 = v258._0_8_;
      v55 = v57._0_8_;
      v248 = v57._8_8_;
      v249 = v258._0_8_;
      v184 = v282;
      v30._0_5_ = v281;
      v192 = CONCAT17(v293,v292);
      v189 = (CONCAT17(v290,v289) >> 8) as [u8; 7];
      v188 = v289 as u8;
      v191 = SUB87(CONCAT17(v291,v42) >> 8,0);
      v190 = v42 as u8;
      v194 = (CONCAT17(v296,CONCAT61(v295,v294)) >> 8) as [u8; 7];
      v193 = v294;
      v178 = v280;
      v46 = v34;
      v56 = SUB87(CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0])) >> 8,0);
      v53 = v49[0];
      v320 = SUB87(CONCAT44(v284,v283) >> 8,0);
      v185 = v283 as u8;
      v187 = (CONCAT17(v288,CONCAT25(v287,CONCAT14(v286,v285))) >> 0x20) as u32;
      v186 = v285;
      v195 = CONCAT17(v43._7_1_,v43._0_7_);
      v198 = CONCAT17(v300,v299);
      v24._8_4_ = v39;
      v24._0_8_ = CONCAT17(v309,v308);
      v24._12_4_ = v310;
      v202 = (CONCAT17(v305,v304) >> 8) as [u8; 7];
      v201 = v304 as u8;
      v204 = SUB87(CONCAT17(v307,v306) >> 8,0);
      v203 = v306 as u8;
      v208 = SUB167(v24._0_16_,9);
      v207 = v39 as u8;
      v206 = (CONCAT17(v309,v308) >> 8) as [u8; 7];
      v205 = v308 as u8;
      v197 = SUB87(CONCAT17(v298,v297) >> 8,0);
      v196 = v297 as u8;
      v200 = (CONCAT17(v303,CONCAT61(v302,v301)) >> 8) as [u8; 7];
      v199 = v301;
      v213._8_8_ = v313;
      v213._0_8_ = v312;
      v214._8_8_ = v315;
      v214._0_8_ = v314;
      v215 = v316;
      v212 = SUB87(v311,1);
      v211 = v311 as u8;
      v210 = (CONCAT17(v60._7_1_,v60._0_7_) >> 8) as [u8; 7];
      v209 = v60._0_7_ as u8;
      v68 = v100;
      if v35 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v250,v35 as i64 * 0x38,8);
        v64 = v67;
      }
    }
    if v89 != 0 {
      v140 = v55;
      v141 = v248;
      v142 = v249;
      v155 = CONCAT71(v210,v209);
      v156 = CONCAT71(v212,v211);
      v157 = v213._0_8_;
      v158 = v213._8_8_;
      v159 = v214._0_8_;
      v160 = v214._8_8_;
      v161 = v215;
      v148 = CONCAT71(v197,v196);
      v150 = CONCAT71(v200,v199);
      v147 = v195;
      v149 = v198;
      v151 = CONCAT71(v202,v201);
      v152 = CONCAT71(v204,v203);
      v153 = CONCAT71(v206,v205);
      v154 = CONCAT71(v208,v207);
      v143 = CONCAT62(v30,CONCAT11(v178,v46));
      v144 = CONCAT71(v56,v53);
      v145 = CONCAT71(v320,v185);
      v146 = CONCAT44(v187,v186);
      v7._1_7_ = v189;
      v7[0] = v188;
      v7[8] = v190;
      v7._9_7_ = v191;
      v8[8] = v193;
      v8._0_8_ = v192;
      v8._9_7_ = v194;
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE25with_parent_tracking_kindCs8Xwf1g8Uyxg_8tools_ui(v40,1);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v100 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut [u8; 16];
      v131 = v67;
      if v100 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf520 */ panic!("kuna: unstructured goto to label_103faf520");
      }
      v120._8_8_ = 1;
      v120._0_8_ = 1;
      *v100 = v120._0_16_;
      v100[1] = v25._0_16_;
      *(v100[2] as *mut u32) = 0;
      *(&mut v100[0x62][8] as *mut u32) = 0;
      v164 = v100;
      v166 = 0;
      v165 = 0;
      v168 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v100 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8) as *mut [u8; 16];
      if v100 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf52c */ panic!("kuna: unstructured goto to label_103faf52c");
      }
      v121._8_8_ = 1;
      v121._0_8_ = 1;
      *v100 = v121._0_16_;
      v100[1] = v25._0_16_;
      *(v100[2] as *mut u32) = 0;
      *(&mut v100[0x122][8] as *mut u32) = 0;
      v44 = v100;
      v169 = 0;
      v170 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
      v100 = v68;
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      v122._8_8_ = 1;
      v122._0_8_ = 1;
      *v63 = v122._0_16_;
      v63[1] = v25._0_16_;
      *(v63[2] as *mut u32) = 0;
      *(&mut v63[0x132][8] as *mut u32) = 0;
      v15._8_8_ = 0;
      v15._0_8_ = v63 as u64;
      v171 = core::ptr::null_mut__;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
      v132 = v68;
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      v123._8_8_ = 1;
      v123._0_8_ = 1;
      *v63 = v123._0_16_;
      v63[1] = v25._0_16_;
      *((&mut v63[2] as i64 + 0) as *mut u8) = 0;
      *((&mut v63[2] as i64 + 1) as *mut u8) = 0;
      *((&mut v63[2] as i64 + 2) as *mut u8) = 0;
      *((&mut v63[2] as i64 + 3) as *mut u8) = 0;
      *((&mut v63[0x132] as i64 + 8) as *mut u8) = 0;
      *((&mut v63[0x132] as i64 + 9) as *mut u8) = 0;
      *((&mut v63[0x132] as i64 + 10) as *mut u8) = 0;
      *((&mut v63[0x132] as i64 + 0xb) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v68 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8) as *mut [u8; 16];
      v100 = v63;
      if v68 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf538 */ panic!("kuna: unstructured goto to label_103faf538");
      }
      v124._8_8_ = 1;
      v124._0_8_ = 1;
      *v68 = v124._0_16_;
      v68[1] = v25._0_16_;
      *(v68[2] as *mut u32) = 0;
      *(&mut v68[0x42][8] as *mut u32) = 0;
      v45 = v68;
      v59[0] = 0;
      v172 = core::ptr::null_mut__;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut u64;
      if v65 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf500 */ panic!("kuna: unstructured goto to label_103faf500");
      }
      *v65 = 1;
      v65[1] = 1;
      *(&mut v65[2] as *mut [u8; 16]) = v25._0_16_;
      *(&mut v65[4] as *mut u32) = 0;
      *(&mut v65[0xa5] as *mut u32) = 0;
      v174 = 0;
      v175 = 0;
      v3._8_8_ = 0;
      v3._0_8_ = v63 as u64;
      v47 = v65;
      v173 = core::ptr::null_mut__;
      v128 = v95;
      v129 = v89;
      v130 = v94;
      if *(a1[1] as *mut i64) != 0 {
        v89 = *(a1[1] as *mut i64) * 0x68;
        v98 = &mut v34 as *mut [u8; 16];
        v99 = &mut v43 as *mut [u8; 16];
        v88 = (*(&mut (*a1)[8] as *mut i64) + 0x40) as *mut u64;
        loop {
          v94 = v88[-5];
          v284 = ((v88[-6] as u64) >> 0x20) as u32;
          v283 = v88[-6] as u32;
          v288 = ((v94 as u64) >> 0x38) as u8;
          v287 = ((v94 as u64) >> 0x28) as u16;
          v286 = ((v94 as u64) >> 0x20) as u8;
          v285 = v94 as u32;
          v290 = ((v88[-4] as u64) >> 0x38) as u8;
          v289 = SUB87(v88[-4],0);
          v291 = ((v88[-3] as u64) >> 0x38) as u8;
          v42 = SUB87(v88[-3],0);
          v18._0_16_ = *(&mut v88[-2] as *mut [u8; 16]);
          v296 = SUB161(v18._0_16_,0xf);
          v295 = SUB166(v18._0_16_,9);
          v294 = SUB161(v18._0_16_,8);
          v293 = SUB161(v18._0_16_,7);
          v292 = SUB167(v18._0_16_,0);
          v94 = v88[-8];
          v87 = v88[-7];
          v71 = v88[1];
          v65 = *v88 as *mut u64;
          if (v88[4] as u64) <= 1 {
            v71 = v88[4];
            v65 = v88;
          }
          v100 = (v71 << 5) as *mut [u8; 16];
          if 2 <= v71 { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v68 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v100,8) as *mut [u8; 16];
            if v68 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103faf604 */ panic!("kuna: unstructured goto to label_103faf604");
            }
            memcpy(v68,v65,v100 as u64);
            v305 = (v71 >> 0x38) as u8;
            v304 = SUB87(v71,0);
            v43._7_1_ = ((v68 as u64) >> 0x38) as u8;
            v43._0_7_ = SUB87(v68,0);
            v90 = 8;
            v64 = v68;
          }
          else {
            memcpy(&mut v43,v65,v100 as u64);
            v90 = 0x20;
          }
          *(&mut (*v99)[v90] as *mut u64) = v71;
          v88 = &mut v88[0xd];
          v282 = ((v94 as u64) >> 0x38) as u8;
          v281 = SUB85((v94 as u64) >> 0x10,0);
          v280 = ((v94 as u64) >> 8) as u8;
          v34 = v94 as u8;
          v49[7] = ((v87 as u64) >> 0x38) as u8;
          v49._1_6_ = SUB86((v87 as u64) >> 8,0);
          v49[0] = v87 as u8;
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE9push_withCs8Xwf1g8Uyxg_8tools_ui(v40,&mut v34,1);
          v89 -= 0x68;
          if !(v89 != 0) {
            break;
          }
        }
      }
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB38_5slice4iter4IterBX_EEECs8Xwf1g8Uyxg_8tools_ui(&mut v44,*(&mut a1[3][8] as *mut i64),*(&mut a1[3][8] as *mut i64) + *(a1[4] as *mut i64) * 0x78,1);
      v100 = *(a1[5] as *mut *mut [u8; 16]);
      v89 = *(&mut a1[5][8] as *mut i64);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut u64;
      v64 = a1;
      if v65 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      v98 = &mut v40;
      v133 = &mut v45;
      *v65 = 1;
      v65[1] = 1;
      v65[2] = v138._0_8_;
      v65[3] = v138._8_8_;
      *(&mut v65[4] as *mut u32) = 0;
      *(&mut v65[0x265] as *mut u32) = 0;
      v56 = SUB167(v15._0_16_,9);
      v53 = SUB161(v15._0_16_,8);
      v30 = SUB166(v15._0_16_,2);
      v178 = SUB161(v15._0_16_,1);
      v46 = SUB161(v15._0_16_,0);
      v187 = SUB164(v20._0_16_,0xc);
      v186 = SUB164(v20._0_16_,8);
      v320 = SUB167(v20._0_16_,1);
      v185 = SUB161(v20._0_16_,0);
      v189 = ((v171 as u64) >> 8) as [u8; 7];
      v188 = v171 as u8;
      v15._8_8_ = 0;
      v15._0_8_ = v65 as u64;
      v171 = core::ptr::null_mut__;
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB35_5slice4iter4IterBX_EEECs8Xwf1g8Uyxg_8tools_ui(&mut v46,v100,(v100 as i64 + v89 * 0x98) as *mut u8,v40,0x109789800);
      v49[7] = SUB71(v56,6);
      v49._1_6_ = SUB76(v56,0);
      v49[0] = v53;
      v282 = SUB61(v30,5);
      v281 = SUB65(v30,0);
      v280 = v178;
      v34 = v46;
      v288 = ((v187 as u32) >> 0x18) as u8;
      v287 = ((v187 as u32) >> 8) as u16;
      v286 = v187 as u8;
      v285 = v186;
      v284 = SUB74(v320,3);
      v283 = CONCAT71(v320,v185) as u32;
      v290 = ((v189 as [u8; 7]) >> 0x30) as u8;
      v289 = SUB87(CONCAT71(v189,v188),0);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECs8Xwf1g8Uyxg_8tools_ui(v15);
      v15[1] = v280;
      v15[0] = v34;
      v15._2_5_ = v281;
      v15[7] = v282;
      v15[8] = v49[0];
      v15[9] = v49[1];
      v15[10] = v49[2];
      v15[0xb] = v49[3];
      v15[0xc] = v49[4];
      v15[0xd] = v49[5];
      v15[0xe] = v49[6];
      v15[0xf] = v49[7];
      v20._4_4_ = v284;
      v20._0_4_ = v283;
      v20._8_4_ = v285;
      v20[0xc] = v286;
      v20._13_2_ = v287;
      v20[0xf] = v288;
      v171 = CONCAT17(v290,v289) as *mut u8;
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtB2A_5slice4iter4IterBX_EEECs8Xwf1g8Uyxg_8tools_ui(&mut v45,*(&mut a1[6][8] as *mut i64),*(&mut a1[6][8] as *mut i64) + *(a1[7] as *mut i64) * 0x20,1);
      v100 = *(a1[8] as *mut *mut [u8; 16]);
      v89 = *(&mut a1[8][8] as *mut i64);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut u64;
      if v65 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
      }
      *v65 = 1;
      v65[1] = 1;
      v65[2] = v138._0_8_;
      v65[3] = v138._8_8_;
      *(&mut v65[4] as *mut u32) = 0;
      *(&mut v65[0x265] as *mut u32) = 0;
      v56 = SUB167(v3._0_16_,9);
      v53 = SUB161(v3._0_16_,8);
      v30 = SUB166(v3._0_16_,2);
      v178 = SUB161(v3._0_16_,1);
      v46 = SUB161(v3._0_16_,0);
      v187 = SUB164(v6._0_16_,0xc);
      v186 = SUB164(v6._0_16_,8);
      v320 = SUB167(v6._0_16_,1);
      v185 = SUB161(v6._0_16_,0);
      v189 = ((v173 as u64) >> 8) as [u8; 7];
      v188 = v173 as u8;
      v3._8_8_ = 0;
      v3._0_8_ = v65 as u64;
      v173 = core::ptr::null_mut__;
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB35_5slice4iter4IterBX_EEECs8Xwf1g8Uyxg_8tools_ui(&mut v46,v100,(v100 as i64 + v89 * 0x98) as *mut u8,v40,0x109789800);
      v49[7] = SUB71(v56,6);
      v49._1_6_ = SUB76(v56,0);
      v49[0] = v53;
      v282 = SUB61(v30,5);
      v281 = SUB65(v30,0);
      v280 = v178;
      v34 = v46;
      v288 = ((v187 as u32) >> 0x18) as u8;
      v287 = ((v187 as u32) >> 8) as u16;
      v286 = v187 as u8;
      v285 = v186;
      v284 = SUB74(v320,3);
      v283 = CONCAT71(v320,v185) as u32;
      v290 = ((v189 as [u8; 7]) >> 0x30) as u8;
      v289 = SUB87(CONCAT71(v189,v188),0);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECs8Xwf1g8Uyxg_8tools_ui(v3);
      v3[1] = v280;
      v3[0] = v34;
      v3._2_5_ = v281;
      v3[7] = v282;
      v3[8] = v49[0];
      v3[9] = v49[1];
      v3[10] = v49[2];
      v3[0xb] = v49[3];
      v3[0xc] = v49[4];
      v3[0xd] = v49[5];
      v3[0xe] = v49[6];
      v3[0xf] = v49[7];
      v6._4_4_ = v284;
      v6._0_4_ = v283;
      v6._8_4_ = v285;
      v6[0xc] = v286;
      v6._13_2_ = v287;
      v6[0xf] = v288;
      v173 = CONCAT17(v290,v289) as *mut u8;
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtB2V_5slice4iter4IterBX_EEECs8Xwf1g8Uyxg_8tools_ui(&mut v47,*(&mut a1[9][8] as *mut i64),*(&mut a1[9][8] as *mut i64) + *(a1[10] as *mut i64) * 0x28,1);
      if (*((v3._0_8_ + 0x1328) as *mut i32) == 0 && (*((v15._0_8_ + 0x1328) as *mut i32) != 0)) {
        v138._0_16_ = v25._0_16_; // branch-flip
        if v15._8_8_ != 0 {
          v64 = &mut v48 as *mut [u8; 16];
          if v171 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103faf5ec */ panic!("kuna: unstructured goto to label_103faf5ec");
          }
          v34 = 0;
          v76 = &mut v15[8];
        }
        else {
          v34 = 1;
          if v171 == core::ptr::null_mut__ {
            v34 = 2;
          }
          v76 = v171;
        }
        v64 = &mut v48 as *mut [u8; 16];
        v285 = 0;
        v284 = ((v15 as u64) >> 0x20) as u32;
        v283 = SUB84(v15,0);
        v282 = 0;
        v281 = 0;
        v280 = 0;
        v49[7] = ((v76 as u64) >> 0x38) as u8;
        v49._1_6_ = SUB86((v76 as u64) >> 8,0);
        v49[0] = v76 as u8;
        v79 = &mut v34;
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8Xwf1g8Uyxg_8tools_ui(&mut v34);
        v100 = &mut v46 as *mut [u8; 16];
        memcpy(&mut v46,&mut v34,0x120);
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBZ_5delta7DeltaIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2E_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB47_5BTreeBU_NtNtB49_9allocator12ArcAllocatorE4iter0EEE9from_iterCs8Xwf1g8Uyxg_8tools_ui(&mut v50,&mut v46);
        v125 = v177 * 0x98;
        v51 = core::ptr::null_mut__;
        v246 = 8;
        v247 = core::ptr::null_mut__;
        v126 = v177;
        v127 = v176;
        if v177 != 0 {
          v89 = v125;
          v77 = v176;
          loop {
            v80 = v77[4];
            v96 = v77[5];
            v56 = SUB87(v96 >> 8,0);
            v53 = v96 as u8;
            v90 = v77[6];
            v104 = v77[7];
            v29 = *(&mut v77[6] as *mut [u8; 9]);
            v320 = SUB87((v90 as u64) >> 8,0);
            v185 = v90 as u8;
            v187 = (v104 >> 0x20) as u32;
            v186 = v104 as u32;
            v86 = v77[8];
            v105 = v77[9];
            v189 = ((v86 as u64) >> 8) as [u8; 7];
            v188 = v86 as u8;
            v191 = SUB87(v105 >> 8,0);
            v190 = v105 as u8;
            v192 = v77[10];
            v90 = v77[0xc];
            v195 = v77[0xd];
            v27 = *(&mut v77[0xc] as *mut [u8; 9]);
            v194 = ((v90 as u64) >> 8) as [u8; 7];
            v193 = v90 as u8;
            v198 = v77[0xf];
            v197 = SUB87((v77[0xe] as u64) >> 8,0);
            v196 = v77[0xe] as u8;
            v90 = v77[0x10];
            v106 = v77[0x11];
            v28 = *(&mut v77[0x10] as *mut [u8; 9]);
            v200 = ((v90 as u64) >> 8) as [u8; 7];
            v199 = v90 as u8;
            v202 = (v106 >> 8) as [u8; 7];
            v201 = v106 as u8;
            v204 = SUB87((v77[0x12] as u64) >> 8,0);
            v203 = v77[0x12] as u8;
            v90 = *v77;
            v92 = *(&mut v77[1] as *mut u8);
            v284._0_3_ = ((v77[3] as u64) >> 0x28) as [u8; 3];
            v283 = ((v77[3] as u64) >> 8) as u32;
            v94 = *((v77 as i64 + 9) as *mut u64);
            v87 = *((v77 as i64 + 0x11) as *mut u64);
            v49[7] = ((v87 as u64) >> 0x38) as u8;
            v218 = v49[7];
            v49._1_6_ = SUB86((v87 as u64) >> 8,0);
            v54._1_6_ = v49._1_6_;
            v49[0] = v87 as u8;
            v54[0] = v49[0];
            v295 = ((v86 as u64) >> 0x10) as [u8; 6];
            v294 = ((v86 as u64) >> 8) as u8;
            v292 = (v104 >> 8) as [u8; 7];
            v291 = v104 as u8;
            v287 = ((v80 as u64) >> 0x30) as u16;
            v286 = ((v80 as u64) >> 0x28) as u8;
            v285 = ((v80 as u64) >> 8) as u32;
            v284._3_1_ = v80 as u8;
            v34 = v284._3_1_;
            v297 = SUB87((v192 as u64) >> 8,0);
            v43._7_1_ = v192 as u8;
            v310._0_3_ = (v106 >> 0x28) as [u8; 3];
            v39 = (v106 >> 8) as u32;
            v310 = CONCAT13(v203,v310 as [u8; 3]);
            v306 = ((v198 as u64) >> 8) as [u8; 7];
            v305 = v198 as u8;
            v302 = ((v195 as u64) >> 0x10) as [u8; 6];
            v301 = ((v195 as u64) >> 8) as u8;
            v300 = v195 as u8;
            v64 = &mut v34 as *mut [u8; 16];
            v231 = v190;
            v229 = v188;
            v228 = v292;
            v225 = v185;
            v224 = v56;
            v227 = v291;
            v226 = v320;
            v217 = ((v94 as u64) >> 0x10) as [u8; 6];
            v216 = ((v94 as u64) >> 8) as u8;
            v38 = v94 as u8;
            v220 = v284._3_1_;
            v219 = CONCAT44(v284,v283) as [u8; 7];
            v223 = v53;
            v222 = ((v80 as u64) >> 0x10) as [u8; 6];
            v221 = ((v80 as u64) >> 8) as u8;
            v31 = v221;
            v22[9] = v301;
            v22._0_9_ = v27;
            v22._10_6_ = v302;
            v23._9_4_ = v39;
            v23._0_9_ = v28;
            v23._13_3_ = v310 as [u8; 3];
            v272 = v204;
            v271 = v203;
            v270 = SUB167(v23._0_16_,9);
            v269 = ((v28 as [u8; 9]) >> 0x40) as u8;
            v268 = ((v28 as [u8; 9]) >> 0x10) as [u8; 6];
            v267 = ((v28 as [u8; 9]) >> 8) as u8;
            v266._0_3_ = ((v198 as u64) >> 0x28) as [u8; 3];
            v266 = CONCAT13(v28 as u8,v266 as [u8; 3]);
            v265 = ((v198 as u64) >> 8) as i32;
            v52._1_7_ = SUB167(v22._0_16_,9);
            v52[0] = ((v27 as [u8; 9]) >> 0x40) as u8;
            v261 = ((v27 as [u8; 9]) >> 0x10) as [u8; 6];
            v1 = ((v27 as [u8; 9]) >> 8) as u8;
            v260 = v1;
            v41 = v27 as u8;
            v230 = v189;
            v232 = v191;
            v233 = v43._7_1_;
            v234 = v297;
            v262 = v196;
            v263 = v197;
            v264 = v305;
            v288 = v53;
            v289 = v56;
            v290 = v185;
            v42 = v320;
            v293 = v188;
            v296 = v190;
            v43._0_7_ = v191;
            v298 = v193;
            v299 = v194;
            v303 = v196;
            v304 = v197;
            v307 = v199;
            v308 = v200;
            v309 = v201;
            v60._0_7_ = v204;
            if v92 == 2 {
              break;
            }
            v30 = SUB86((v90 as u64) >> 0x10,0);
            v178 = ((v90 as u64) >> 8) as u8;
            v46 = v90 as u8;
            v320 = SUB87(v87,0);
            v185 = ((v94 as u64) >> 0x38) as u8;
            v56 = SUB87(v94,0);
            v187 = (CONCAT44(v284,v283) >> 0x18) as u32;
            v186 = CONCAT71(v219,v49[7]) as u32;
            v9._9_7_ = v292;
            v9._0_9_ = v29;
            v282 = ((v80 as u64) >> 0x38) as u8;
            v281 = SUB85((v80 as u64) >> 0x10,0);
            v49[7] = (v96 >> 0x38) as u8;
            v49._1_6_ = SUB86(v96 >> 8,0);
            v49[0] = v53;
            v288 = (v104 >> 0x38) as u8;
            v287 = (v104 >> 0x28) as u16;
            v286 = (v104 >> 0x20) as u8;
            v285 = SUB164(v9._0_16_,8);
            v284 = ((v29 as [u8; 9]) >> 0x20) as u32;
            v283 = v29 as u32;
            v10._9_7_ = v191;
            v10._0_9_ = *(&mut v77[8] as *mut [u8; 9]);
            v291 = (v105 >> 0x38) as u8;
            v42 = SUB167(v10._0_16_,8);
            v290 = ((v86 as u64) >> 0x38) as u8;
            v289 = v86 as [u8; 7];
            v293 = ((v192 as u64) >> 0x38) as u8;
            v292 = v192 as [u8; 7];
            v75 = v41 as u32;
            v53 = v92;
            v280 = v221;
            if v34 == 2 {
              if v41 != 2 {
                /* kuna: unstructured goto to label_103fae4f0 */ panic!("kuna: unstructured goto to label_103fae4f0");
              }
              /* kuna: unstructured goto to label_103fae3fc */ panic!("kuna: unstructured goto to label_103fae3fc");
            }
            if v34 != 1 { // branch-flip
              if v41 != 0 {
// label_103fae408:
                v75 = 0xff;
              }
            }
            else {
              if v41 != 1 {
                if v41 != 2 {
// label_103fae4f0:
                  v282 = ((&mut v46 as u64) >> 0x38) as u8;
                  v281 = SUB85((&mut v46 as u64) >> 0x10,0);
                  v280 = ((&mut v46 as u64) >> 8) as u8;
                  v34 = &mut v46 as u8;
                  v49[7] = 0;
                  v49[1] = 0xf5;
                  v49[2] = 0x2b;
                  v49[3] = 6;
                  v49[4] = 1;
                  v49[5] = 0;
                  v49[6] = 0;
                  v49[0] = 0x14;
                  v65 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v34) as *mut u64;
                  v91 = 0xffffffffffffffff as *mut u8;
                  /* kuna: unstructured goto to label_103faed64 */ panic!("kuna: unstructured goto to label_103faed64");
                }
                /* kuna: unstructured goto to label_103fae408 */ panic!("kuna: unstructured goto to label_103fae408");
              }
              v71 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8Xwf1g8Uyxg_8tools_ui(v40,v49,v52);
              if v71 & 0xff != 0 { // branch-flip
                if v71 as u32 & 0xff == 0xfe {
                  /* kuna: unstructured goto to label_103faf610 */ panic!("kuna: unstructured goto to label_103faf610");
                }
                v75 = (v71 as u8) as u32;
                if 1 <= (v75 as i32) {
                  /* kuna: unstructured goto to label_103fae4f0 */ panic!("kuna: unstructured goto to label_103fae4f0");
                }
              }
              else {
                if v31 != 0 { // branch-flip
                  if v1 & 1 == 0 {
                    /* kuna: unstructured goto to label_103fae408 */ panic!("kuna: unstructured goto to label_103fae408");
                  }
                }
                else if v1 & 1 != 0 {
                  /* kuna: unstructured goto to label_103fae4f0 */ panic!("kuna: unstructured goto to label_103fae4f0");
                }
// label_103fae3fc:
                v75 = 0;
              }
            }
            v68 = v247;
            if v75 & 0xff != 0 {
              v4._1_7_ = v320;
              v4[0] = v185;
              v4._8_4_ = v186;
              v4._12_4_ = v187;
              v284._0_3_ = SUB73(v56,4);
              v283 = v56 as u32;
              v49[7] = v53;
              v49._1_6_ = v30;
              v49[0] = v178;
              v282 = v46;
              v289 = SUB167(v4._0_16_,9);
              v288 = v186 as u8;
              v287 = SUB72(v320,5);
              v286 = SUB71(v320,4);
              v285 = v320 as u32;
              v284 = CONCAT13(v185,v284 as [u8; 3]);
              if v247 == v51 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v51);
              }
              v65 = (v246 + v68 as i64 * 0x60) as *mut u64;
              *v65 = CONCAT62(v222,CONCAT11(v221,v220));
              v65[1] = CONCAT71(v224,v223);
              v65[2] = CONCAT71(v226,v225);
              v65[3] = CONCAT71(v228,v227);
              v65[4] = CONCAT71(v230,v229);
              v65[5] = CONCAT71(v232,v231);
              v65[6] = CONCAT71(v234,v233);
              *(&mut v65[7] as *mut u8) = 1;
              *((v65 as i64 + 0x39) as *mut u64) = CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34)));
              *((v65 as i64 + 0x41) as *mut u64) = CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0]));
              v65[0xb] = CONCAT71(v289,v288);
              *((v65 as i64 + 0x49) as *mut u64) = CONCAT44(v284,v283);
              *((v65 as i64 + 0x51) as *mut u64) = CONCAT17(v288,CONCAT25(v287,CONCAT14(v286,v285)));
              v5._1_7_ = v320;
              v5[0] = v185;
              v5._8_4_ = v186;
              v5._12_4_ = v187;
              v284._0_3_ = SUB73(v56,4);
              v283 = v56 as u32;
              v49[7] = v53;
              v49[1] = v179;
              v49[2] = v180;
              v49[3] = v181;
              v49[4] = v182;
              v49[5] = v183;
              v49[6] = v184;
              v49[0] = v178;
              v282 = v46;
              v95 = &mut (*v68)[1] as *mut [u8; 16];
              v289 = SUB167(v5._0_16_,9);
              v288 = v186 as u8;
              v287 = SUB72(v320,5);
              v286 = SUB71(v320,4);
              v285 = v320 as i32;
              v284 = CONCAT13(v185,v284 as [u8; 3]);
              if v95 == v51 {
                v247 = v95;
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v51);
              }
              v65 = (v246 + v95 as i64 * 0x60) as *mut u64;
              *v65 = CONCAT62(v261,CONCAT11(v260,v41));
              v65[1] = CONCAT71(v52._1_7_,v52[0]);
              v65[2] = CONCAT71(v263,v262);
              v65[3] = CONCAT35(v266 as [u8; 3],CONCAT41(v265,v264));
              v65[4] = CONCAT62(v268,CONCAT11(v267,v266._3_1_));
              v65[5] = CONCAT71(v270,v269);
              v65[6] = CONCAT71(v272,v271);
              *(&mut v65[7] as *mut u8) = 0;
              *((v65 as i64 + 0x39) as *mut u64) = CONCAT17(v282,CONCAT52(v281,CONCAT11(v280,v34)));
              *((v65 as i64 + 0x41) as *mut u64) = CONCAT17(v49[7],CONCAT61(v49._1_6_,v49[0]));
              v21._4_4_ = v284;
              v21._0_4_ = v283;
              v21._8_4_ = v285;
              v21[0xc] = v286;
              v21._13_2_ = v287;
              v21[0xf] = v288;
              *((v65 as i64 + 0x49) as *mut [u8; 16]) = v21._0_16_;
              v65[0xb] = CONCAT71(v289,v288);
              v247 = &mut (*v68)[2] as *mut [u8; 16];
            }
            v77 = &mut v77[0x13];
            v89 -= 0x98;
            if !(v89 != 0) {
              break;
            }
          }
          v30 = SUB86((v40 as u64) >> 0x10,0);
          v178 = ((v40 as u64) >> 8) as u8;
          v46 = v40 as u8;
          v282 = ((&mut v46 as u64) >> 0x38) as u8;
          v281 = SUB85((&mut v46 as u64) >> 0x10,0);
          v280 = ((&mut v46 as u64) >> 8) as u8;
          v34 = &mut v46 as u8;
          v64 = &mut v48 as *mut [u8; 16];
          v89 = v246;
          v68 = v247;
          if (0x2 as *mut [u8; 16]) <= v247 {
            /* kuna: unstructured goto to label_103faf588 */ panic!("kuna: unstructured goto to label_103faf588");
          }
        }
// label_103fae544:
        v55 = 0;
        v249 = 0;
        v65 = 0x8 as *mut u64;
        v35 = core::ptr::null_mut__;
        v250 = 0x8 as *mut u64;
        v251 = core::ptr::null_mut__;
        if v247 != core::ptr::null_mut__ {
          v77 = (&mut v46 as u64 | 1) as *mut i64;
          v78 = (&mut v34 as u64 | 1) as *mut i64;
          v98 = core::ptr::null_mut__;
          v92 = 0xff;
// label_103fae5bc:
          v32 = v280;
          v31 = v178;
          v79 = (v246 + v98 as i64 * 0x60) as *mut u8;
          v1 = *v79;
          v48 = *(&mut v79[1] as *mut i64);
          v252 = *(&mut v79[9] as *mut i64);
          v253 = *(&mut v79[0x11] as *mut u64);
          v254 = *(&mut v79[0x19] as *mut u64);
          v255._0_16_ = *(&mut v79[0x21] as *mut [u8; 16]);
          *(&mut v64[2][0xf] as *mut u64) = *(&mut v79[0x30] as *mut u64);
          v99 = v98;
          if v92 != 0xff {
            *v77 = v57._0_8_;
            v77[1] = v57._8_8_;
            *(&mut v77[2] as *mut [u8; 16]) = v258._0_16_;
            v77[4] = v259._0_8_;
            v77[5] = v259._8_8_;
            *((v77 as i64 + 0x2f) as *mut u64) = *(&mut v64[8][0xf] as *mut u64);
            v34 = v1;
            v89 = *(&mut v79[9] as *mut i64);
            *v78 = *(&mut v79[1] as *mut i64);
            v78[1] = v89;
            v89 = *(&mut v79[0x19] as *mut i64);
            v78[2] = *(&mut v79[0x11] as *mut i64);
            v78[3] = v89;
            *(&mut v78[4] as *mut [u8; 16]) = *(&mut v79[0x21] as *mut [u8; 16]);
            *((v78 as i64 + 0x2f) as *mut u64) = *(&mut v79[0x30] as *mut u64);
            v46 = v92;
            if v92 == 0 {
              if v1 != 0 {
                /* kuna: unstructured goto to label_103fae6ac */ panic!("kuna: unstructured goto to label_103fae6ac");
              }
              /* kuna: unstructured goto to label_103fae8b8 */ panic!("kuna: unstructured goto to label_103fae8b8");
            }
            if (v92 != 1 || (v1 == 0)) {
              /* kuna: unstructured goto to label_103fae8b8 */ panic!("kuna: unstructured goto to label_103fae8b8");
            }
            if v1 == 2 {
// label_103fae6ac:
              v79 = v251;
              v65 = v250;
              v89 = v55;
              v90 = v248;
              if v55 == 0 {
                /* kuna: unstructured goto to label_103fae8b8 */ panic!("kuna: unstructured goto to label_103fae8b8");
              }
              while v90 != 0 {
                v90 -= 1;
                v89 = *((v89 + *((v89 + 0x1c2) as *mut u16) as u64 * 8 + 0x1c8) as *mut i64);
              }
              if *((v89 + 0x1c2) as *mut u16) == 0 {
                /* kuna: unstructured goto to label_103fae8b8 */ panic!("kuna: unstructured goto to label_103fae8b8");
              }
              v89 += *((v89 + 0x1c2) as *mut u16) as u64 * 0x20;
              if (v89 + -0x20) as *mut i64 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_103fae8b8 */ panic!("kuna: unstructured goto to label_103fae8b8");
              }
              v36 = *((v89 + -0x20) as *mut i64);
              v256 = *((v89 + -0x18) as *mut i64);
              v257._0_16_ = *((v89 + -0x10) as *mut [u8; 16]);
              if v251 == core::ptr::null_mut__ {
// label_103fae830:
                if v79 == v35 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v35);
                }
                v69 = &mut v250[v79 as i64 * 0x13];
                *v69 = v36;
                v69[1] = v256;
                v69[2] = v257._0_8_;
                v69[3] = v257._8_8_;
                *(&mut v69[4] as *mut u8) = v92;
                *((v69 as i64 + 0x21) as *mut u64) = v57._0_8_;
                *((v69 as i64 + 0x29) as *mut u64) = v57._8_8_;
                *((v69 as i64 + 0x31) as *mut u64) = v258._0_8_;
                *((v69 as i64 + 0x39) as *mut u64) = v258._8_8_;
                *((v69 as i64 + 0x41) as *mut u64) = v259._0_8_;
                *((v69 as i64 + 0x49) as *mut u64) = v259._8_8_;
                v69[10] = *(&mut v64[8][0xf] as *mut i64);
                *(&mut v69[0xb] as *mut u32) = 0;
                *(&mut v69[0xc] as *mut u8) = v1;
                v89 = *(&mut v64[2][0xf] as *mut i64);
                *((v69 as i64 + 0x61) as *mut i64) = v48;
                *((v69 as i64 + 0x69) as *mut i64) = v252;
                v69[0x12] = v89;
                *((v69 as i64 + 0x81) as *mut [u8; 16]) = v255._0_16_;
                *((v69 as i64 + 0x71) as *mut u64) = v253;
                *((v69 as i64 + 0x79) as *mut u64) = v254;
                v251 = &mut v79[1];
                /* kuna: unstructured goto to label_103fae8b8 */ panic!("kuna: unstructured goto to label_103fae8b8");
              }
              v90 = v250[v251 as i64 * 0x13 + -0x13];
              v71 = v250[v251 as i64 * 0x13 + -0x12];
              v282 = ((v90 as u64) >> 0x38) as u8;
              v281 = SUB85((v90 as u64) >> 0x10,0);
              v280 = ((v90 as u64) >> 8) as u8;
              v31 = v280;
              v34 = v90 as u8;
              v49[7] = (v71 >> 0x38) as u8;
              v49._1_6_ = SUB86(v71 >> 8,0);
              v49[0] = v71 as u8;
              v25._0_16_ = *(&mut v250[v251 as i64 * 0x13 + -0x11] as *mut [u8; 16]);
              v288 = SUB161(v25._0_16_,0xf);
              v287 = SUB162(v25._0_16_,0xd);
              v286 = SUB161(v25._0_16_,0xc);
              v285 = SUB164(v25._0_16_,8);
              v284 = SUB164(v25._0_16_,4);
              v283 = SUB164(v25._0_16_,0);
              if (v90 != v36 || (v256._0_1_ = *((v89 + -0x18) as *mut i64) as u8, v61 = v49[0] != v256 as u8, v61)) {
                /* kuna: unstructured goto to label_103fae830 */ panic!("kuna: unstructured goto to label_103fae830");
              }
              v283._0_1_ = SUB161(v25._0_16_,0);
              v16 = (v71 >> 8) as [u8; 7];
              if v71 & 1 == 0 {
                v89 = CONCAT17(v283 as u8,v16);
                if (v89 == *(&mut v64[4][9] as *mut i64) && SUB168(v25._0_16_,1) == *(&mut v64[5][1] as *mut i64)) && SUB164(v25._0_16_,9) == *(&mut v64[5][9] as *mut i32) {
                  /* kuna: unstructured goto to label_103fae798 */ panic!("kuna: unstructured goto to label_103fae798");
                }
                /* kuna: unstructured goto to label_103fae830 */ panic!("kuna: unstructured goto to label_103fae830");
              }
              v89 = CONCAT17(v283 as u8,v16);
              if SUB168(v25._0_16_,1) != *(&mut v64[5][1] as *mut i64) || v89 != *(&mut v64[4][9] as *mut i64) {
                /* kuna: unstructured goto to label_103fae830 */ panic!("kuna: unstructured goto to label_103fae830");
              }
// label_103fae798:
              v94 = v250[v251 as i64 * 0x13 + -7];
              v87 = v250[v251 as i64 * 0x13 + -6];
              v107 = v250[v251 as i64 * 0x13 + -4];
              v217 = ((v94 as u64) >> 0x10) as [u8; 6];
              v216 = ((v94 as u64) >> 8) as u8;
              v32 = v216;
              v38 = v94 as u8;
              v218 = ((v87 as u64) >> 0x38) as u8;
              v54._1_6_ = SUB86((v87 as u64) >> 8,0);
              v54[0] = v87 as u8;
              v220 = ((v250[v251 as i64 * 0x13 + -5] as u64) >> 0x38) as u8;
              v219 = v250[v251 as i64 * 0x13 + -5] as [u8; 7];
              v223 = ((v107 as u64) >> 0x38) as u8;
              v222 = ((v107 as u64) >> 8) as [u8; 6];
              v221 = v107 as u8;
              v225 = ((v250[v251 as i64 * 0x13 + -3] as u64) >> 0x38) as u8;
              v224 = SUB87(v250[v251 as i64 * 0x13 + -3],0);
              v227 = ((v250[v251 as i64 * 0x13 + -2] as u64) >> 0x38) as u8;
              v226 = SUB87(v250[v251 as i64 * 0x13 + -2],0);
              v229 = ((v250[v251 as i64 * 0x13 + -1] as u64) >> 0x38) as u8;
              v228 = v250[v251 as i64 * 0x13 + -1] as [u8; 7];
              v34 = v92;
              *v78 = v57._0_8_;
              v78[1] = v57._8_8_;
              *(&mut v78[2] as *mut [u8; 16]) = v258._0_16_;
              *(&mut v78[4] as *mut [u8; 16]) = v259._0_16_;
              *((v78 as i64 + 0x2f) as *mut u64) = *(&mut v64[8][0xf] as *mut u64);
              if v38 == 2 {
// label_103fae82c:
                v79 = v251;
                /* kuna: unstructured goto to label_103fae830 */ panic!("kuna: unstructured goto to label_103fae830");
              }
              if v38 == 1 {
                if v92 == 1 {
                  v100 = (v280 as u64) as *mut [u8; 16];
                  v71 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8Xwf1g8Uyxg_8tools_ui(v40,v54,v49);
                  if v71 & 0xff != 0 {
                    if v71 as u32 & 0xff != 0xfe {
                      /* kuna: unstructured goto to label_103fae82c */ panic!("kuna: unstructured goto to label_103fae82c");
                    }
                    /* kuna: unstructured goto to label_103faf610 */ panic!("kuna: unstructured goto to label_103faf610");
                  }
                  if v32 == v31 {
                    /* kuna: unstructured goto to label_103fae9bc */ panic!("kuna: unstructured goto to label_103fae9bc");
                  }
                }
                /* kuna: unstructured goto to label_103fae82c */ panic!("kuna: unstructured goto to label_103fae82c");
              }
              if v92 != 0 {
                /* kuna: unstructured goto to label_103fae82c */ panic!("kuna: unstructured goto to label_103fae82c");
              }
// label_103fae9bc:
              v94 = v65[v79 as i64 * 0x13 + -0xf];
              v87 = v65[v79 as i64 * 0x13 + -0xe];
              v290 = ((v94 as u64) >> 0x38) as u8;
              v289 = SUB87(v94,0);
              v291 = ((v87 as u64) >> 0x38) as u8;
              v42 = SUB87(v87,0);
              v195 = v65[v79 as i64 * 0x13 + -0xb];
              v107 = v65[v79 as i64 * 0x13 + -10];
              v43._7_1_ = ((v195 as u64) >> 0x38) as u8;
              v43._0_7_ = SUB87(v195,0);
              v298 = ((v107 as u64) >> 0x38) as u8;
              v297 = SUB87(v107,0);
              v192 = v65[v79 as i64 * 0x13 + -0xd];
              v101 = v65[v79 as i64 * 0x13 + -0xc];
              v293 = ((v192 as u64) >> 0x38) as u8;
              v292 = v192 as [u8; 7];
              v296 = ((v101 as u64) >> 0x38) as u8;
              v295 = ((v101 as u64) >> 8) as [u8; 6];
              v294 = v101 as u8;
              v198 = v65[v79 as i64 * 0x13 + -9];
              v300 = ((v198 as u64) >> 0x38) as u8;
              v299 = v198 as [u8; 7];
              v189 = ((v94 as u64) >> 8) as [u8; 7];
              v188 = v94 as u8;
              v191 = SUB87((v87 as u64) >> 8,0);
              v190 = v87 as u8;
              v194 = ((v101 as u64) >> 8) as [u8; 7];
              v197 = SUB87((v107 as u64) >> 8,0);
              v196 = v107 as u8;
              v30 = SUB86((v36 as u64) >> 0x10,0);
              v178 = ((v36 as u64) >> 8) as u8;
              v46 = v36 as u8;
              v56 = SUB87((v256 as u64) >> 8,0);
              v53 = v256 as u8;
              v320 = SUB167(v257._0_16_,1);
              v185 = SUB161(v257._0_16_,0);
              v187 = SUB164(v257._0_16_,0xc);
              v186 = SUB164(v257._0_16_,8);
              v65[v79 as i64 * 0x13 + -0xf] = v94;
              v65[v79 as i64 * 0x13 + -0xe] = v87;
              v65[v79 as i64 * 0x13 + -0xd] = v192;
              v65[v79 as i64 * 0x13 + -0xc] = v101;
              v65[v79 as i64 * 0x13 + -0xb] = v195;
              v65[v79 as i64 * 0x13 + -10] = v107;
              v65[v79 as i64 * 0x13 + -9] = v198;
              v65[v79 as i64 * 0x13 + -0x13] = v36;
              v65[v79 as i64 * 0x13 + -0x12] = v256;
              v65[v79 as i64 * 0x13 + -0x11] = v257._0_8_;
              v65[v79 as i64 * 0x13 + -0x10] = v257._8_8_;
              *(&mut v65[v79 as i64 * 0x13 + -8] as *mut u32) = 0;
              *(&mut v65[v79 as i64 * 0x13 + -7] as *mut u8) = v1;
              v11._8_8_ = v252;
              v11._0_8_ = v48;
              v65[v79 as i64 * 0x13 + -1] = *(&mut v64[2][0xf] as *mut u64);
              *((v65 as i64 + v79 as i64 * 0x98 + -0x17) as *mut u64) = v255._0_8_;
              *((v65 as i64 + v79 as i64 * 0x98 + -0xf) as *mut u64) = v255._8_8_;
              *((v65 as i64 + v79 as i64 * 0x98 + -0x27) as *mut u64) = v253;
              *((v65 as i64 + v79 as i64 * 0x98 + -0x1f) as *mut u64) = v254;
              *((v65 as i64 + v79 as i64 * 0x98 + -0x37) as *mut [u8; 16]) = v11._0_16_;
              v193 = v294;
              if v98 >= v247 {
                /* kuna: unstructured goto to label_103faea74 */ panic!("kuna: unstructured goto to label_103faea74");
              }
// label_103fae8c4:
              v89 = v98 as i64 * 0x60;
              v95 = v247;
              loop {
                v31 = v280;
                v65 = (v246 + v89) as *mut u64;
                v94 = *v65;
                v30 = SUB86((v94 as u64) >> 0x10,0);
                v178 = ((v94 as u64) >> 8) as u8;
                v92 = v178;
                v46 = v94 as u8;
                v56 = SUB87((v65[1] as u64) >> 8,0);
                v53 = v65[1] as u8;
                v320 = SUB87((v65[2] as u64) >> 8,0);
                v185 = v65[2] as u8;
                v187 = ((v65[3] as u64) >> 0x20) as u32;
                v186 = v65[3] as u32;
                v189 = ((v65[4] as u64) >> 8) as [u8; 7];
                v188 = v65[4] as u8;
                v191 = SUB87((v65[5] as u64) >> 8,0);
                v190 = v65[5] as u8;
                v192 = v65[6];
                v34 = v1;
                v12._8_8_ = v254;
                v12._0_8_ = v253;
                *v78 = v48;
                v78[1] = v252;
                *(&mut v78[2] as *mut [u8; 16]) = v12._0_16_;
                *(&mut v78[4] as *mut [u8; 16]) = v255._0_16_;
                *((v78 as i64 + 0x2f) as *mut u64) = *(&mut v64[2][0xf] as *mut u64);
                if v46 != 2 { // branch-flip
                  if v46 != 1 { // branch-flip
                    if v1 != 0 {
                      /* kuna: unstructured goto to label_103faea78 */ panic!("kuna: unstructured goto to label_103faea78");
                    }
                  }
                  else {
                    if v1 != 1 {
                      /* kuna: unstructured goto to label_103faea78 */ panic!("kuna: unstructured goto to label_103faea78");
                    }
                    v100 = (v280 as u64) as *mut [u8; 16];
                    v71 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8Xwf1g8Uyxg_8tools_ui(v40,&mut v53,v49);
                    v95 = v247;
                    if v71 & 0xff != 0 {
                      if v71 as u32 & 0xff == 0xfe {
                        /* kuna: unstructured goto to label_103faf610 */ panic!("kuna: unstructured goto to label_103faf610");
                      }
                      /* kuna: unstructured goto to label_103faea78 */ panic!("kuna: unstructured goto to label_103faea78");
                    }
                    if v92 != v31 {
                      /* kuna: unstructured goto to label_103faea78 */ panic!("kuna: unstructured goto to label_103faea78");
                    }
                  }
                }
                else if v1 != 2 {
                  /* kuna: unstructured goto to label_103faea78 */ panic!("kuna: unstructured goto to label_103faea78");
                }
                v99 = &mut (*v99)[1] as *mut [u8; 16];
                v89 += 0x60;
                if !(v99 < v95) {
                  break;
                }
              }
              /* kuna: unstructured goto to label_103faea78 */ panic!("kuna: unstructured goto to label_103faea78");
            }
            v71 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8Xwf1g8Uyxg_8tools_ui(v40,&mut v53,v49);
            if v71 & 0xff != 0 {
              if v71 as u32 & 0xff != 0xfe {
                if (v71 as u8) <= 0xff {
                  /* kuna: unstructured goto to label_103fae6ac */ panic!("kuna: unstructured goto to label_103fae6ac");
                }
                /* kuna: unstructured goto to label_103fae8b8 */ panic!("kuna: unstructured goto to label_103fae8b8");
              }
              /* kuna: unstructured goto to label_103faf610 */ panic!("kuna: unstructured goto to label_103faf610");
            }
            if (v31 != 0 && (v32 & 1 == 0)) {
              /* kuna: unstructured goto to label_103fae6ac */ panic!("kuna: unstructured goto to label_103fae6ac");
            }
          }
// label_103fae8b8:
          if v247 > v98 {
            /* kuna: unstructured goto to label_103fae8c4 */ panic!("kuna: unstructured goto to label_103fae8c4");
          }
// label_103faea74:
          v95 = v247;
// label_103faea78:
          v68 = v100;
          if (v99 < v98 || (v95 < v99)) {
            /* kuna: unstructured goto to label_103faf50c */ panic!("kuna: unstructured goto to label_103faf50c");
          }
          if v98 == v99 {
            /* kuna: unstructured goto to label_103fae58c */ panic!("kuna: unstructured goto to label_103fae58c");
          }
          v90 = v246 + v99 as i64 * 0x60;
          v89 = v246 + v98 as i64 * 0x60;
          loop {
            v137 = v98;
            if *((v89 + 0x38) as *mut u8) != 0x1 {
              if v55 == 0 {
                /* kuna: unstructured goto to label_103faf5c8 */ panic!("kuna: unstructured goto to label_103faf5c8");
              }
              v139 = v248;
              v72 = *((v89 + 0x40) as *mut u64);
              v74 = *((v89 + 0x48) as *mut u8);
              v71 = 0x10;
              v80 = v55;
              if v74 == b'\0' {
                v71 = 0x14;
              }
              loop {
                v102 = *((v80 + 0x1c2) as *mut u16) as u64;
                v69 = (v80 + 0x160) as *mut i64;
                v64 = (v80 + 9) as *mut [u8; 16];
                v100 = (v102 << 5) as *mut [u8; 16];
                v97 = 0xffffffffffffffff;
                loop {
                  if v100 == core::ptr::null_mut__ {
                    v100 = core::ptr::null_mut__;
                    /* kuna: unstructured goto to label_103faeb8c */ panic!("kuna: unstructured goto to label_103faeb8c");
                  }
                  v81 = *(&mut v64[-1][7] as *mut u64);
                  v73 = v81 < v72;
                  if v72 < v81 {
                    v73 = 0xff;
                  }
                  if (v72 == v81 && (v73 = v74 - v64[-1][0xf], v73 == b'\0')) {
                    v62 = memcmp((v89 + 0x49) as *mut (),v64,v71);
                    v73 = 0 < v62;
                    if v62 <= -1 {
                      v73 = 0xff;
                    }
                  }
                  v64 = &mut v64[2];
                  v69 = &mut v69[1];
                  v97 += 1;
                  v100 = &mut v100[-2];
                  if !(v73 == 0x1) {
                    break;
                  }
                }
                v102 = v97;
                if v73 == b'\0' {
                  break;
                }
// label_103faeb8c:
                if v139 == 0 {
                  /* kuna: unstructured goto to label_103faf5c8 */ panic!("kuna: unstructured goto to label_103faf5c8");
                }
                v139 -= 1;
                v80 = *((v80 + v102 * 8 + 0x1c8) as *mut i64);
              }
              v80 = *v69;
              *v69 = v80 + -1;
              if v80 + -1 == 0 {
                __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjE6removeB18_ECs8Xwf1g8Uyxg_8tools_ui(&mut v55,v89 + 0x40);
              }
            }
            v89 += 0x60;
            if !(v89 != v90) {
              break;
            }
          }
          if v99 <= v247 {
            v90 = v246 + v99 as i64 * 0x60;
            v89 = v246 + v98 as i64 * 0x60;
// label_103faec28:
            if *((v89 + 0x38) as *mut u8) & 1 != 0 {
              v25._0_16_ = *((v89 + 0x40) as *mut [u8; 16]);
              v56 = SUB167(v25._0_16_,9);
              v53 = SUB161(v25._0_16_,8);
              v92 = v53;
              v30 = SUB166(v25._0_16_,2);
              v178 = SUB161(v25._0_16_,1);
              v46 = SUB161(v25._0_16_,0);
              v320 = SUB87((*((v89 + 0x50) as *mut u64) as u64) >> 8,0);
              v185 = *((v89 + 0x50) as *mut u64) as u8;
              v187 = ((*((v89 + 0x58) as *mut u64) as u64) >> 0x20) as u32;
              v186 = *((v89 + 0x58) as *mut u64) as u32;
              if v55 != 0 {
                v71 = SUB168(v25._0_16_,0);
                v100 = 0x10 as *mut [u8; 16];
                v80 = v248;
                v86 = v55;
                if v53 == 0 {
                  v100 = 0x14 as *mut [u8; 16];
                }
                loop {
                  v2 = *((v86 + 0x1c2) as *mut u16);
                  v93 = (v86 + 9) as *mut ();
                  v96 = (v2 as u64) << 5;
                  v72 = 0xffffffffffffffff;
                  loop {
                    v97 = v2 as u64;
                    if v96 == 0 {
                      /* kuna: unstructured goto to label_103faece8 */ panic!("kuna: unstructured goto to label_103faece8");
                    }
                    v97 = *((v93 as i64 + -9) as *mut u64);
                    v74 = v97 < v71;
                    if v71 < v97 {
                      v74 = 0xff;
                    }
                    if (v71 == v97 && (v74 = v92 - *((v93 as i64 + -1) as *mut u8), v74 == b'\0')) {
                      v62 = memcmp(&mut v56,v93,v100 as u64);
                      v74 = 0 < v62;
                      if v62 <= -1 {
                        v74 = 0xff;
                      }
                    }
                    v93 = (v93 as i64 + 0x20) as *mut ();
                    v72 += 1;
                    v96 -= 0x20;
                    if !(v74 == 0x1) {
                      break;
                    }
                  }
                  v97 = v72;
                  if v74 == b'\0' {
                    v284 = ((v86 as u64) >> 0x20) as u32;
                    v283 = v86 as u32;
                    v288 = ((v80 as u64) >> 0x38) as u8;
                    v287 = ((v80 as u64) >> 0x28) as u16;
                    v286 = ((v80 as u64) >> 0x20) as u8;
                    v285 = v80 as u32;
                    v290 = (v72 >> 0x38) as u8;
                    v289 = SUB87(v72,0);
                    v291 = ((&mut v55 as u64) >> 0x38) as u8;
                    v42 = SUB87(&mut v55,0);
                    v49[0] = 2;
                    /* kuna: unstructured goto to label_103faec00 */ panic!("kuna: unstructured goto to label_103faec00");
                  }
// label_103faece8:
                  if v80 == 0 {
                    /* kuna: unstructured goto to label_103faed20 */ panic!("kuna: unstructured goto to label_103faed20");
                  }
                  v80 -= 1;
                  v86 = *((v86 + v97 * 8 + 0x1c8) as *mut i64);
                }
              }
              v25._0_16_ = *((v89 + 0x40) as *mut [u8; 16]);
              v94 = *((v89 + 0x58) as *mut u64);
              v49[7] = SUB161(v25._0_16_,0xf);
              v49._1_6_ = SUB166(v25._0_16_,9);
              v49[0] = SUB161(v25._0_16_,8);
              v282 = SUB161(v25._0_16_,7);
              v281 = SUB165(v25._0_16_,2);
              v280 = SUB161(v25._0_16_,1);
              v34 = SUB161(v25._0_16_,0);
              v284 = ((*((v89 + 0x50) as *mut u64) as u64) >> 0x20) as u32;
              v283 = *((v89 + 0x50) as *mut u64) as u32;
              v288 = ((v94 as u64) >> 0x38) as u8;
              v287 = ((v94 as u64) >> 0x28) as u16;
              v286 = ((v94 as u64) >> 0x20) as u8;
              v285 = v94 as u32;
              v290 = ((&mut v55 as u64) >> 0x38) as u8;
              v289 = SUB87(&mut v55,0);
              v291 = b'\0';
              v42 = 0;
              /* kuna: unstructured goto to label_103faec00 */ panic!("kuna: unstructured goto to label_103faec00");
            }
            /* kuna: unstructured goto to label_103faec1c */ panic!("kuna: unstructured goto to label_103faec1c");
          }
          /* kuna: unstructured goto to label_103faf55c */ panic!("kuna: unstructured goto to label_103faf55c");
        }
        v79 = core::ptr::null_mut__;
        v91 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_103faed5c */ panic!("kuna: unstructured goto to label_103faed5c");
      }
      /* kuna: unstructured goto to label_103faf3f4 */ panic!("kuna: unstructured goto to label_103faf3f4");
    }
  }
  else {
    v94 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3str5error9Utf8ErrorNtB3_8StdError11ext_contextReECs8Xwf1g8Uyxg_8tools_ui(v49,_worktree_file_inserted_overlay_is_not_valid_UTF_8_,0x31);
  }
  *a0 = v94;
  *(&mut a0[0x62] as *mut u8) = 2;
  return;
// label_103faed20:
  v25._0_16_ = *((v89 + 0x40) as *mut [u8; 16]);
  v94 = *((v89 + 0x58) as *mut u64);
  v49[7] = SUB161(v25._0_16_,0xf);
  v49._1_6_ = SUB166(v25._0_16_,9);
  v49[0] = SUB161(v25._0_16_,8);
  v282 = SUB161(v25._0_16_,7);
  v281 = SUB165(v25._0_16_,2);
  v280 = SUB161(v25._0_16_,1);
  v34 = SUB161(v25._0_16_,0);
  v284 = ((*((v89 + 0x50) as *mut u64) as u64) >> 0x20) as u32;
  v283 = *((v89 + 0x50) as *mut u64) as u32;
  v288 = ((v94 as u64) >> 0x38) as u8;
  v287 = ((v94 as u64) >> 0x28) as u16;
  v286 = ((v94 as u64) >> 0x20) as u8;
  v285 = v94 as u32;
  v290 = ((&mut v55 as u64) >> 0x38) as u8;
  v289 = SUB87(&mut v55,0);
  v291 = ((v86 as u64) >> 0x38) as u8;
  v42 = SUB87(v86,0);
  v293 = 0;
  v292 = 0;
  v296 = (v97 >> 0x38) as u8;
  v295 = (v97 >> 8) as [u8; 6];
  v294 = v97 as u8;
// label_103faec00:
  v69 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjE10or_defaultCs8Xwf1g8Uyxg_8tools_ui(&mut v34) as *mut i64;
  *v69 = *v69 + 1;
// label_103faec1c:
  v64 = &mut v48 as *mut [u8; 16];
  v89 += 0x60;
  if v89 == v90 {
    /* kuna: unstructured goto to label_103fae588 */ panic!("kuna: unstructured goto to label_103fae588");
  }
  /* kuna: unstructured goto to label_103faec28 */ panic!("kuna: unstructured goto to label_103faec28");
// label_103fae588:
  v95 = v247;
// label_103fae58c:
  v57._8_8_ = v252;
  v57._0_8_ = v48;
  v258._8_8_ = v254;
  v258._0_8_ = v253;
  v259._0_16_ = v255._0_16_;
  *(&mut v64[8][0xf] as *mut u64) = *(&mut v64[2][0xf] as *mut u64);
  v98 = v99;
  v92 = v1;
  if v95 <= v99 {
    /* kuna: unstructured goto to label_103faed44 */ panic!("kuna: unstructured goto to label_103faed44");
  }
  /* kuna: unstructured goto to label_103fae5bc */ panic!("kuna: unstructured goto to label_103fae5bc");
// label_103faed44:
  v79 = v251;
  v65 = v250;
  v91 = v35;
// label_103faed5c:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8Xwf1g8Uyxg_8tools_ui(&mut v55);
// label_103faed64:
  if v51 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v246,v51 as i64 * 0x60,8);
  }
  if v91 != 0xffffffffffffffff as *mut u8 { // branch-flip
    if v79 != core::ptr::null_mut__ {
      v64 = &mut v41 as *mut [u8; 16];
      v98 = &mut v46 as *mut [u8; 16];
      v100 = 0x1330 as *mut [u8; 16];
      v88 = v65;
      loop {
        v94 = *v88;
        v92 = *(&mut v88[1] as *mut u8);
        v99 = (v92 as u64) as *mut [u8; 16];
        v89 = *((v88 as i64 + 0x39) as *mut i64);
        v90 = *((v88 as i64 + 0x41) as *mut i64);
        v87 = *((v88 as i64 + 0x49) as *mut u64);
        v107 = *(((v88 as i64 + 0x19) as *mut [u8; 9]) as *mut u64);
        v101 = *((v88 as i64 + 0x21) as *mut u64);
        v27 = *((v88 as i64 + 0x19) as *mut [u8; 9]);
        v233 = ((v87 as u64) >> 0x38) as u8;
        v232 = SUB87(v87,0);
        v235 = ((*((v88 as i64 + 0x51) as *mut u64) as u64) >> 0x38) as u8;
        v234 = SUB87(*((v88 as i64 + 0x51) as *mut u64),0);
        v229 = ((v89 as u64) >> 0x38) as u8;
        v228 = v89 as [u8; 7];
        v231 = ((v90 as u64) >> 0x38) as u8;
        v230 = v90 as [u8; 7];
        v220 = ((v107 as u64) >> 0x38) as u8;
        v219 = v107 as [u8; 7];
        v223 = ((v101 as u64) >> 0x38) as u8;
        v222 = ((v101 as u64) >> 8) as [u8; 6];
        v221 = v101 as u8;
        v225 = ((*((v88 as i64 + 0x29) as *mut u64) as u64) >> 0x38) as u8;
        v224 = SUB87(*((v88 as i64 + 0x29) as *mut u64),0);
        v227 = ((*((v88 as i64 + 0x31) as *mut u64) as u64) >> 0x38) as u8;
        v226 = SUB87(*((v88 as i64 + 0x31) as *mut u64),0);
        v239 = *((v88 as i64 + 0x69) as *mut u64);
        v240 = *((v88 as i64 + 0x71) as *mut u64);
        v241 = *((v88 as i64 + 0x79) as *mut u64);
        v18._0_16_ = *((v88 as i64 + 0x59) as *mut [u8; 16]);
        v245 = SUB168(*(&mut v88[0x11] as *mut [u8; 16]),8);
        v244 = SUB167(*(&mut v88[0x11] as *mut [u8; 16]),1);
        v243 = ((*((v88 as i64 + 0x81) as *mut u64) as u64) >> 0x38) as u8;
        v242 = *((v88 as i64 + 0x81) as *mut u64) as [u8; 7];
        v238 = SUB168(v18._0_16_,8);
        v237 = SUB161(v18._0_16_,7);
        v236 = SUB167(v18._0_16_,0);
        v25._0_16_ = *((v88 as i64 + 9) as *mut [u8; 16]);
        v218 = SUB161(v25._0_16_,0xf);
        v54._1_6_ = SUB166(v25._0_16_,9);
        v54[0] = SUB161(v25._0_16_,8);
        v217 = SUB166(v25._0_16_,2);
        v216 = SUB161(v25._0_16_,1);
        v38 = SUB161(v25._0_16_,0);
        if v92 == 2 {
          break;
        }
        v261 = SUB86((v94 as u64) >> 0x10,0);
        v33 = v261;
        v260 = ((v94 as u64) >> 8) as u8;
        v31 = v260;
        v41 = v94 as u8;
        v1 = v41;
        v279 = SUB164(v18._0_16_,3);
        v278 = CONCAT71(v236,v235) as i32;
        v263 = SUB167(v25._0_16_,8);
        v262 = SUB161(v25._0_16_,7);
        v52._1_7_ = SUB167(v25._0_16_,0);
        v269 = v223;
        v268 = v222;
        v267 = ((v27 as [u8; 9]) >> 0x40) as u8;
        v266 = ((v27 as [u8; 9]) >> 0x20) as u32;
        v265 = v27 as i32;
        v52[0] = v92;
        v264 = v218;
        v270 = v224;
        v271 = v225;
        v272 = v226;
        v273 = v227;
        v274 = v89;
        v275 = v90;
        v276 = v87;
        v277 = v234;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut u64;
        v25._0_16_ = v138._0_16_;
        if v70 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103faf4f4 */ panic!("kuna: unstructured goto to label_103faf4f4");
        }
        v76 = v173;
        *v70 = 1;
        v70[1] = 1;
        v70[2] = v138._0_8_;
        v70[3] = v138._8_8_;
        *(&mut v70[4] as *mut u32) = 0;
        *(&mut v70[0x265] as *mut u32) = 0;
        v57._0_16_ = v3._0_16_;
        v258._0_16_ = v6._0_16_;
        v259._0_8_ = v173 as u64;
        v94 = v3._8_8_;
        v3._8_8_ = 0;
        v3._0_8_ = v70 as u64;
        v173 = core::ptr::null_mut__;
        if v94 != 0 { // branch-flip
          if v76 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103faf570 */ panic!("kuna: unstructured goto to label_103faf570");
          }
          v34 = 0;
          v76 = &mut v57[8];
        }
        else {
          v34 = 1;
          if v76 == core::ptr::null_mut__ {
            v34 = 2;
          }
        }
        v319 = 0;
        v285 = CONCAT31(v285._1_3_,2);
        v39 = CONCAT31(v39._1_3_,2);
        v317 = 0xff;
        v282 = 0;
        v281 = 0;
        v280 = 0;
        v49[7] = ((v76 as u64) >> 0x38) as u8;
        v49._1_6_ = SUB86((v76 as u64) >> 8,0);
        v49[0] = v76 as u8;
        v318 = v57 as *mut i64;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB8_9allocator12ArcAllocatorE9seek_withB2Z_DINtB1a_19SealedBoundaryOrderB20_EEL_ECs8Xwf1g8Uyxg_8tools_ui(&mut v34,&mut v41,0,v40,0x109789800);
        if v319 == 0 {
          /* kuna: unstructured goto to label_103faf4dc */ panic!("kuna: unstructured goto to label_103faf4dc");
        }
        v88 = &mut v88[0x13];
        v89 = (v319 as u64) << 3;
        v82 = v58;
        v77 = v318;
        loop {
          v90 = *v77;
          v83 = &mut v82[1];
          v71 = *v82;
          v72 = *((v90 + 0x1328) as *mut u32) as u64;
          if *((v90 + 0x10) as *mut u32) & 1 != 0 {
            break;
          }
          if v72 <= v71 {
            /* kuna: unstructured goto to label_103faf5e0 */ panic!("kuna: unstructured goto to label_103faf5e0");
          }
          v77 = (v90 + v71 * 8 + 0x1330) as *mut i64;
          v89 -= 8;
          v82 = v83;
          if v89 == 0 {
            /* kuna: unstructured goto to label_103faf4dc */ panic!("kuna: unstructured goto to label_103faf4dc");
          }
        }
        if v71 < v72 {
          v90 += v71 * 0x98;
          if *((v90 + 5000) as *mut i32) == v278 {
            if *((v90 + 0x1350) as *mut u8) == v266._3_1_ {
              if *((v90 + 0x1350) as *mut u8) != 0x1 { // branch-flip
// label_103faf118:
                if (*((v90 + 0x1330) as *mut i64) == CONCAT62(v261,CONCAT11(v260,v41)) && (*((v90 + 0x1338) as *mut u8) == v52[0])) {
                  if *((v90 + 0x1338) as *mut u8) != 0 { // branch-flip
                    if *((v90 + 0x1341) as *mut i64) == CONCAT17(v264,v263) && *((v90 + 0x1339) as *mut i64) == CONCAT17(v262,v52._1_7_) {
// label_103faf15c:
                      v56 = SUB167(v57._0_16_,9);
                      v53 = SUB161(v57._0_16_,8);
                      v30 = SUB166(v57._0_16_,2);
                      v178 = SUB161(v57._0_16_,1);
                      v46 = SUB161(v57._0_16_,0);
                      v187 = SUB164(v258._0_16_,0xc);
                      v186 = SUB164(v258._0_16_,8);
                      v320 = SUB167(v258._0_16_,1);
                      v185 = SUB161(v258._0_16_,0);
                      v189 = SUB167(v259._0_16_,1);
                      v188 = SUB161(v259._0_16_,0);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECs8Xwf1g8Uyxg_8tools_ui(v3);
                      v3[1] = v178;
                      v3[0] = v46;
                      v3._2_6_ = v30;
                      v3[8] = v53;
                      v3._9_7_ = v56;
                      v6._1_7_ = v320;
                      v6[0] = v185;
                      v6._8_4_ = v186;
                      v6._12_4_ = v187;
                      v173 = CONCAT71(v189,v188) as *mut u8;
                      v30 = SUB86((&mut v41 as u64) >> 0x10,0);
                      v178 = ((&mut v41 as u64) >> 8) as u8;
                      v46 = &mut v41 as u8;
                      v56 = 0x103fbda;
                      v53 = 0x10;
                      v94 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109360435,&mut v46);
                      v282 = ((v94 as u64) >> 0x38) as u8;
                      v281 = SUB85((v94 as u64) >> 0x10,0);
                      v280 = ((v94 as u64) >> 8) as u8;
                      v34 = v94 as u8;
                      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_rebuilt_effective_seal_runs_must_be_uniqueFragmentIdinsertion_idoffsetTimelineIdFileIdworktree_idHistoryIdWorktreeIddestination_and_source_slices_have_different_lengthsstored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeTask::poll__downcast_type_mismatchCowBTreeMapSummarylenInsertionIdis_baseStartfragment_idEnd_,0x2a,&mut v34,0x109789cd0,0x109789e18);
                      break;
                    }
                  }
                  else if (*((v90 + 0x1339) as *mut i64) == CONCAT17(v262,v52._1_7_) && *((v90 + 0x1341) as *mut i64) == CONCAT17(v264,v263)) && *((v90 + 0x1349) as *mut i32) == v265 {
                    /* kuna: unstructured goto to label_103faf15c */ panic!("kuna: unstructured goto to label_103faf15c");
                  }
                }
              }
              else if ((*((v90 + 0x1380) as *mut u8) == v276._7_1_ && (*((v90 + 0x1360) as *mut i64) == CONCAT71(v272,v271))) && (*((v90 + 0x1368) as *mut u8) == v273)) {
                if *((v90 + 0x1368) as *mut u8) != b'\0' { // branch-flip
                  if *((v90 + 0x1371) as *mut i64) == v275 && *((v90 + 0x1369) as *mut i64) == v274 {
// label_103faf0f8:
                    if (*((v90 + 0x1358) as *mut i64) == CONCAT71(v270,v269) && (*((v90 + 0x1351) as *mut u8) == v267)) {
                      /* kuna: unstructured goto to label_103faf118 */ panic!("kuna: unstructured goto to label_103faf118");
                    }
                  }
                }
                else if (*((v90 + 0x1369) as *mut i64) == v274 && *((v90 + 0x1371) as *mut i64) == v275) && *((v90 + 0x1379) as *mut i32) == v276 as i32 {
                  /* kuna: unstructured goto to label_103faf0f8 */ panic!("kuna: unstructured goto to label_103faf0f8");
                }
              }
            }
          }
        }
        v201 = v237;
        v200 = v236;
        v203 = ((v238 as u64) >> 0x38) as u8;
        v202 = v238 as [u8; 7];
        v205 = ((v239 as u64) >> 0x38) as u8;
        v204 = SUB87(v239,0);
        v207 = ((v240 as u64) >> 0x38) as u8;
        v206 = v240 as [u8; 7];
        v209 = ((v241 as u64) >> 0x38) as u8;
        v208 = v241 as [u8; 7];
        v210 = v242;
        v212 = v244;
        v211 = v243;
        v213._0_8_ = v245;
        v189 = CONCAT61(v222,v221);
        v188 = v220;
        v187 = ((v219 as [u8; 7]) >> 0x18) as u32;
        v186._1_3_ = v219 as [u8; 3];
        v190 = v223;
        v193 = v227;
        v192 = CONCAT71(v226,v225);
        v191 = v224;
        v196 = v231;
        v195 = CONCAT71(v230,v229);
        v194 = v228;
        v199 = v235;
        v198 = CONCAT71(v234,v233);
        v197 = v232;
        v186 = CONCAT31(v186._1_3_,v218);
        v320 = CONCAT61(v54._1_6_,v54[0]);
        v185 = ((v217 as [u8; 6]) >> 0x28) as u8;
        v56 = SUB87(CONCAT62(v217,CONCAT11(v216,v38)),0);
        v46 = v1;
        v178 = v31;
        v30 = v33;
        v53 = v92;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8Xwf1g8Uyxg_8tools_ui(&mut v34,&mut v46,v40,0x109789800);
        v56 = SUB167(v57._0_16_,9);
        v53 = SUB161(v57._0_16_,8);
        v30 = SUB166(v57._0_16_,2);
        v178 = SUB161(v57._0_16_,1);
        v46 = SUB161(v57._0_16_,0);
        v187 = SUB164(v258._0_16_,0xc);
        v186 = SUB164(v258._0_16_,8);
        v320 = SUB167(v258._0_16_,1);
        v185 = SUB161(v258._0_16_,0);
        v189 = SUB167(v259._0_16_,1);
        v188 = SUB161(v259._0_16_,0);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECs8Xwf1g8Uyxg_8tools_ui(v3);
        v3[1] = v178;
        v3[0] = v46;
        v3._2_6_ = v30;
        v3[8] = v53;
        v3._9_7_ = v56;
        v6._1_7_ = v320;
        v6[0] = v185;
        v6._12_4_ = v187;
        v6._8_4_ = v186;
        v173 = CONCAT71(v189,v188) as *mut u8;
        if !(v88 != &mut v65[v79 as i64 * 0x13]) {
          break;
        }
      }
    }
    if v91 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v91 as i64 * 0x98,8);
    }
    v89 = v50;
    if v126 == 0 {
      /* kuna: unstructured goto to label_103faf3d0 */ panic!("kuna: unstructured goto to label_103faf3d0");
    }
    v100 = v59 as *mut [u8; 16];
    v64 = &mut v41 as *mut [u8; 16];
    v99 = &mut v60 as *mut [u8; 16];
    v77 = v127;
    loop {
      v92 = *(&mut v77[1] as *mut u8);
      if v92 == 2 {
        /* kuna: unstructured goto to label_103faf3d0 */ panic!("kuna: unstructured goto to label_103faf3d0");
      }
      v80 = *v77;
      v261 = SUB86((v80 as u64) >> 0x10,0);
      v260 = ((v80 as u64) >> 8) as u8;
      v41 = v80 as u8;
      v25._0_16_ = *((v77 as i64 + 9) as *mut [u8; 16]);
      v263 = SUB167(v25._0_16_,8);
      v262 = SUB161(v25._0_16_,7);
      v52._1_7_ = SUB167(v25._0_16_,0);
      v90 = v77[3];
      v266._0_3_ = ((v90 as u64) >> 0x28) as [u8; 3];
      v265 = ((v90 as u64) >> 8) as i32;
      v264 = v90 as u8;
      v52[0] = v92; // branch-flip
      if v59[0] != 0 {
        if v172 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103faf570 */ panic!("kuna: unstructured goto to label_103faf570");
        }
        v34 = 0;
        v68 = v100;
      }
      else {
        v34 = 1;
        if v172 == core::ptr::null_mut__ {
          v34 = 2;
        }
        v68 = v172;
      }
      v39 = 0;
      v285 = CONCAT31(v285._1_3_,2);
      v294 = 0x2;
      v301 = 0xff;
      v309 = ((v133 as u64) >> 0x38) as u8;
      v308 = SUB87(v133,0);
      v282 = 0;
      v281 = 0;
      v280 = 0;
      v49[7] = ((v68 as u64) >> 0x38) as u8;
      v49._1_6_ = SUB86((v68 as u64) >> 8,0);
      v49[0] = v68 as u8;
      v13[8] = v264;
      v13._0_8_ = SUB168(v25._0_16_,7);
      v13._9_4_ = v265;
      v13._13_3_ = v266 as [u8; 3];
      v56._0_1_ = v52[1];
      v56._1_1_ = v52[2];
      v56._2_1_ = v52[3];
      v56._3_1_ = v52[4];
      v56._4_1_ = v52[5];
      v56._5_1_ = v52[6];
      v56._6_1_ = v52[7];
      v187 = SUB164(v13._0_16_,0xc);
      v186 = v90 as u32;
      v46 = v41;
      v178 = v260;
      v30 = v261;
      v53 = v92;
      v185 = v262;
      v320 = v263;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1b_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE4seekB1S_ECs8Xwf1g8Uyxg_8tools_ui(&mut v34,&mut v46,0);
      if v39 == 0 {
        break;
      }
      v77 = &mut v77[0x13];
      v90 = (v39 as u64) << 3;
      v78 = CONCAT17(v309,v308) as *mut i64;
      v68 = v99;
      loop {
        v86 = *v78;
        v71 = *(*v68 as *mut u64);
        v72 = *((v86 + 0x428) as *mut u32) as u64;
        if *((v86 + 0x10) as *mut u32) & 1 != 0 {
          break;
        }
        if v72 <= v71 {
          /* kuna: unstructured goto to label_103faf5e0 */ panic!("kuna: unstructured goto to label_103faf5e0");
        }
        v78 = (v86 + v71 * 8 + 0x430) as *mut i64;
        v90 -= 8;
        v68 = &mut (*v68)[8] as *mut [u8; 16];
        if v90 == 0 {
          /* kuna: unstructured goto to label_103faf4dc */ panic!("kuna: unstructured goto to label_103faf4dc");
        }
      }
      if v72 <= v71 { // branch-flip
// label_103faf354:
        v14._1_7_ = v263;
        v14[0] = v262;
        v14[8] = v264;
        v14._9_4_ = v265;
        v14._13_3_ = v266 as [u8; 3];
        v56._0_1_ = v52[1];
        v56._1_1_ = v52[2];
        v56._2_1_ = v52[3];
        v56._3_1_ = v52[4];
        v56._4_1_ = v52[5];
        v56._5_1_ = v52[6];
        v56._6_1_ = v52[7];
        v53 = v52[0];
        v30 = v261;
        v178 = v260;
        v46 = v41;
        v187 = SUB164(v14._0_16_,0xc);
        v186 = CONCAT31(v265 as [u8; 3],v264);
        v320 = v263;
        v185 = v262;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1b_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8Xwf1g8Uyxg_8tools_ui(&mut v34,&mut v46,1);
      }
      else {
        v86 += v71 * 0x20;
        v90 = *((v86 + 0x439) as *mut i64);
        v96 = *((v86 + 0x441) as *mut i64);
        v62 = *((v86 + 0x449) as *mut i32);
        v187._1_3_ = ((*((v86 + 0x44c) as *mut u32) as u32) >> 8) as [u8; 3];
        v187._0_1_ = ((v62 as u32) >> 0x18) as u8;
        v186._0_1_ = (v96 >> 0x38) as u8;
        v186 = CONCAT31(v62 as [u8; 3],v186 as u8);
        v320 = SUB87(v96,0);
        v185 = ((v90 as u64) >> 0x38) as u8;
        v56 = SUB87(v90,0);
        if *((v86 + 0x430) as *mut i64) != v80 || *((v86 + 0x438) as *mut u8) & 1 != v92 {
          /* kuna: unstructured goto to label_103faf354 */ panic!("kuna: unstructured goto to label_103faf354");
        }
        if *((v86 + 0x438) as *mut u8) & 1 != 0 { // branch-flip
          if v96 != CONCAT17(v264,v263) || v90 != CONCAT17(v262,v52._1_7_) {
            /* kuna: unstructured goto to label_103faf354 */ panic!("kuna: unstructured goto to label_103faf354");
          }
        }
        else if (v90 != CONCAT17(v262,v52._1_7_) || v96 != CONCAT17(v264,v263)) || v62 != v265 {
          /* kuna: unstructured goto to label_103faf354 */ panic!("kuna: unstructured goto to label_103faf354");
        }
      }
      if v77 == (v127 as i64 + v125) as *mut i64 {
        /* kuna: unstructured goto to label_103faf3d0 */ panic!("kuna: unstructured goto to label_103faf3d0");
      }
    }
// label_103faf4dc:
    v98 = &mut v46 as *mut [u8; 16];
    v64 = &mut v41 as *mut [u8; 16];
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodescalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___descent_requires_internal_nodeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_,0x28,0x109784280);
    v25._0_16_ = v138._0_16_;
// label_103faf4f4:
    v138._0_16_ = v25._0_16_;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2630);
    v25._0_16_ = v138._0_16_;
// label_103faf500:
    v138._0_16_ = v25._0_16_;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30);
    v68 = v100;
// label_103faf50c:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v98,v99);
    v25._0_16_ = v138._0_16_;
// label_103faf520:
    v138._0_16_ = v25._0_16_;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc30);
    v25._0_16_ = v138._0_16_;
// label_103faf52c:
    v138._0_16_ = v25._0_16_;
    v100 = v68;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2130);
    v25._0_16_ = v138._0_16_;
// label_103faf538:
    v138._0_16_ = v25._0_16_;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x830);
// label_103faf544:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x17b0);
    v95 = v64;
// label_103faf550:
    v64 = v95;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xf30);
// label_103faf55c:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v137,v99);
// label_103faf570:
    v25._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodescalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___descent_requires_internal_nodeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_,0x5b,0x109782138);
    v89 = SUB168(v25._0_16_,0);
    v68 = SUB168(v25._0_16_,8);
// label_103faf588:
    if v68 <= (0x14 as *mut [u8; 16]) {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTINtNtCs3D23YHuNlAj_7deltadb4seal14SealedBoundaryNtNtB1s_5delta7DeltaIdEbB29_ENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_7sort_byNCINvMs6_NtB1s_14fragment_indexINtB3w_13FragmentIndexB29_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27rebuild_effective_seal_runsINtNtNtNtBa_4iter8adapters3map3MapINtNtB8_4iter4IterINtB1q_21IndexedSealedIntervalB29_EENCNvB3s_26ensure_effective_seal_runs0EE0E0ECs8Xwf1g8Uyxg_8tools_ui(v89,v68,1,&mut v34);
      /* kuna: unstructured goto to label_103fae544 */ panic!("kuna: unstructured goto to label_103fae544");
    }
  }
  else {
    v282 = ((v65 as u64) >> 0x38) as u8;
    v281 = SUB85((v65 as u64) >> 0x10,0);
    v280 = ((v65 as u64) >> 8) as u8;
    v34 = v65 as u8;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_stored_seal_intervals_must_resolve_while_rebuilding_effective_seal_runsrebuilt_effective_seal_runs_must_be_uniqueFragmentIdinsertion_idoffsetTimelineIdFileIdworktree_idHistoryIdWorktreeIddestination_and_source_slices_have_different_lengthsstored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeTask::poll__downcast_type_mismatchCowBTreeMapSummarylenInsertionIdis_baseStartfragment_idEnd_,0x47,&mut v34,0x109789cd0,0x109789e00);
    v100 = 0xffffffffffffffff as *mut [u8; 16];
// label_103faf5c8:
    v25._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_a_seal_interval_must_start_before_it_endsmerge_insertion_recipe_contains_a_cycleselected_insertion_backing_is_missingselected_backing_range_is_reversedmerge_insertion_recipe_does_not_cover_its_fragment_rangemerge_insertion_recipe_length_overflowed________base_n________incoming_n_nselected_marker_range_splits_a_UTF_8_charactermerge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowedworktree_file_inserted_overlay_is_not_valid_UTF_8_,0x29,0x109789820);
    v72 = SUB168(v25._0_16_,8);
    v71 = SUB168(v25._0_16_,0);
// label_103faf5e0:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v71,v72,0x109784268);
// label_103faf5ec:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodescalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___descent_requires_internal_nodeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_,0x5b,0x109783e60);
    v25._0_16_ = v138._0_16_;
// label_103faf604:
    v138._0_16_ = v25._0_16_;
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v100);
// label_103faf610:
    v25._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeTask::poll__downcast_type_mismatchCowBTreeMapSummarylenInsertionIdis_baseStartfragment_idEnd_,0x3b,0x109789f48);
    v68 = SUB168(v25._0_16_,8);
    v89 = SUB168(v25._0_16_,0);
  }
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTINtNtCs3D23YHuNlAj_7deltadb4seal14SealedBoundaryNtNtB15_5delta7DeltaIdEbB1M_ENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_7sort_byNCINvMs6_NtB15_14fragment_indexINtB38_13FragmentIndexB1M_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27rebuild_effective_seal_runsINtNtNtNtB8_4iter8adapters3map3MapINtNtB6_4iter4IterINtB13_21IndexedSealedIntervalB1M_EENCNvB34_26ensure_effective_seal_runs0EE0E0INtNtB2n_3vec3VecBZ_EEB15_(v89,v68,&mut v34);
  /* kuna: unstructured goto to label_103fae544 */ panic!("kuna: unstructured goto to label_103fae544");
// label_103faf3d0:
  if v89 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v89 * 0x98,8);
  }
// label_103faf3f4:
  memcpy(a0,v40,0x118);
  v94 = *(&mut a1[0x10][8] as *mut u64);
  a0[0x62] = *(a1[0x10] as *mut u64);
  a0[99] = v94;
  *((a0 as i64 + 0x31d) as *mut u64) = *(&mut a1[0x10][0xd] as *mut u64);
  a0[0x25] = v140;
  a0[0x26] = v141;
  a0[0x27] = v142;
  a0[0x28] = v128 as u64;
  a0[0x29] = 0;
  a0[0x2c] = 0;
  a0[0x2d] = v132 as u64;
  a0[0x2e] = 0;
  a0[0x31] = 0;
  a0[0x32] = v136 as u64;
  a0[0x33] = 0;
  a0[0x36] = 0;
  a0[0x37] = v134 as u64;
  a0[0x38] = 0;
  a0[0x3b] = 0;
  a0[0x3c] = v135 as u64;
  a0[0x3d] = 0;
  a0[0x40] = 0;
  a0[0x41] = v131 as u64;
  a0[0x42] = 0;
  a0[0x45] = 0;
  a0[0x5c] = v161;
  a0[0x58] = v157;
  a0[0x59] = v158;
  a0[0x5a] = v159;
  a0[0x5b] = v160;
  a0[0x54] = v153;
  a0[0x55] = v154;
  a0[0x56] = v155;
  a0[0x57] = v156;
  a0[0x50] = v149;
  a0[0x51] = v150;
  a0[0x52] = v151;
  a0[0x53] = v152;
  a0[0x4c] = v8._0_8_;
  a0[0x4d] = v8._8_8_;
  a0[0x4e] = v147;
  a0[0x4f] = v148;
  a0[0x48] = v145;
  a0[0x49] = v146;
  a0[0x4a] = v7._0_8_;
  a0[0x4b] = v7._8_8_;
  a0[0x46] = v143;
  a0[0x47] = v144;
  a0[0x23] = v129;
  a0[0x24] = v130;
  a0[0x5d] = 0;
  return;
}
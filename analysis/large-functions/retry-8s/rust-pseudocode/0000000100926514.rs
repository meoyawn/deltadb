// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100926514; symbol: __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECs8hsSsqM5tuH_9delta_app

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut i64) -> *mut u64
{
  let mut v1: *mut u16; // tmp
  let mut v2: i64; // x1 | x24 | x26 | x27
  let mut v3: u64; // stack - 0x800 | x11
  let mut v4: *mut [u8; 16]; // x10
  let mut v5: *mut [u8; 16]; // x11
  let mut v6: u32; // w10 | w28
  let mut v7: u8; // stack - 0x428 | stack - 0x5c8 | stack - 0x678 | stack - 0x7e0 | w10 | w19 | w20 | w27 | w28 | w9
  let mut v8: u8; // stack - 0x7e0 | w28 | w9
  let mut v9: u16; // stack - 0x800 | w19 | w22 | w23 | w25 | w8 | w9
  let mut v10: u16; // w25
  let mut v11: u8; // tmp
  let mut v12: *mut u64; // x22 | x9
  let mut v13: [u8; 9]; // q0 | stack - 0x280 | stack - 0x290 | stack - 0x410 | stack - 0x420 | stack - 0x428 | stack - 0x430 | stack - 0x5c7 | stack - 0x5c8 | stack - 0x677 | stack - 0x678 | stack - 0x860 | w10 | w20 | w27 | w8 | x1 | x10 | x19 | x24 | x8 | x9
  let mut v14: [u8; 8]; // q0 | q1 | stack - 0x410 | stack - 0x420 | stack - 0x430 | stack - 0x5b7 | stack - 0x5b8 | stack - 0x663 | stack - 0x667 | stack - 0x668 | stack - 0x66f | stack - 0x670 | stack - 0x6e0 | stack - 0x6e1 | x26 | x8
  let mut v15: [u8; 8]; // d1 | q0 | q1 | stack - 0x230 | stack - 0x240 | stack - 0x250 | stack - 0x649 | stack - 0x650 | stack - 0x663 | stack - 0x667 | stack - 0x668 | stack - 0x808 | stack - 0x820 | w13 | x10 | x11 | x13 | x23 | x8
  let mut v16: [u8; 8]; // d0 | q0 | stack - 0x230 | stack - 0x240 | stack - 0x250 | stack - 0x651 | stack - 0x658 | stack - 0x660 | stack - 0x808 | stack - 0x838 | stack - 0x848 | stack - 0x870 | x11 | x19 | x27 | x8 | x9
  let mut v17: [u8; 16]; // q0 | q1 | stack - 0x5c0 | stack - 0x5d0 | stack - 0x611 | stack - 0x618
  let mut v18: *mut (); // x22
  let mut v19: [u8; 16]; // q0 | stack - 0x218 | stack - 0x5c7 | stack - 0x5c8
  let mut v20: [u8; 16]; // d1 | q0 | q1 | stack - 0x200 | stack - 0x208 | stack - 0x5b7 | stack - 0x5b8 | stack - 0x5bf | stack - 0x5c0 | stack - 0x770 | stack - 0x778 | x8
  let mut v21: [u8; 16]; // q0 | stack - 0x228 | stack - 0x238 | stack - 0x240 | stack - 0x5d0 | stack - 0x677 | x11 | x1:x0
  let mut v22: [u8; 8]; // stack - 0x250 | stack - 0x808 | stack - 0x848 | x8
  let mut v23: *mut *const (); // tmp
  let mut v24: [u8; 8]; // stack - 0x240 | stack - 0x808 | x23
  let mut v25: u64; // d0 | stack - 0x250 | stack - 0x7c0 | x9
  let mut v26: *mut u64; // stack - 0x220 | stack - 0x240 | stack - 0x6c0 | stack - 0x708 | x0 | x19 | x20 | x9
  let mut v27: u64; // d0 | stack - 0x5c7 | stack - 0x6f0 | w8
  let mut v28: [u64; 4]; // d0 | d1 | q0 | q1 | stack - 0x1f0 | stack - 0x748 | stack - 0x750 | stack - 0x758 | stack - 0x760 | w8
  let mut v29: [u8; 7]; // stack - 0x427
  let mut v30: *mut u64; // d0 | stack - 0x6b0 | stack - 0x6d0 | x11
  let mut v31: *mut u64; // stack - 0x680 | x20
  let mut v32: *mut u64; // d0 | stack - 0x600 | stack - 0x660 | stack - 0x680 | stack - 0x6d0
  let mut v33: u64; // q0 | stack - 0x248 | stack - 0x7b8 | x11
  let mut v34: *mut u64; // stack - 0x430 | stack - 0x5d0 | stack - 0x620 | stack - 0xa0 | stack - 0xb0 | x0 | x1 | x11 | x19 | x20 | x21 | x22 | x8
  let mut v35: *mut u64; // d0 | stack - 0x600 | stack - 0x620 | stack - 0x660 | stack - 0x6d0 | stack - 0xa0 | stack - 0xb0 | x20 | x8 | x9
  let mut v36: i64; // stack - 0x278 | x0
  let mut v37: [i64; 3]; // stack - 0x268 | x8
  let mut v38: *mut u64; // d0 | stack - 0x600 | stack - 0x620 | stack - 0x660 | x19 | x8
  let mut v39: [u8; 17]; // stack - 0x71
  let mut v40: u64; // stack - 0x5e8 | stack - 0x848 | x8
  let mut v41: u64; // stack - 0x798
  let mut v42: u64; // d1 | stack - 0x200 | stack - 0x770
  let mut v43: [u8; 16]; // q0 | stack - 0x410 | stack - 0x420 | stack - 0x430 | x8
  let mut v44: u64; // q1 | stack - 0x748 | x8
  let mut v45: [*mut u64; 2]; // d0 | q0 | q1 | stack - 0x230 | stack - 0x238 | stack - 0x250 | stack - 0x700 | stack - 0x7a0 | stack - 0x7a8 | stack - 0x840 | w8 | x0 | x10 | x22 | x23 | x28 | x8 | x9
  let mut v46: bool; // tmpzr | w9 | zr
  let mut v47: bool; // tmpzr | zr
  let mut v48: bool; // tmpzr | w19 | zr
  let mut v49: bool; // tmpzr | w26 | zr
  let mut v50: bool; // tmpzr | w19 | zr
  let mut v51: i32; // w0 | w8
  let mut v52: *mut u64; // stack - 0x430 | stack - 0x5d0 | stack - 0x700 | stack - 0x820 | x0 | x1 | x11 | x19 | x21 | x26 | x27 | x8
  let mut v53: *mut u64; // stack - 0x430 | stack - 0x5d0 | stack - 0x708 | stack - 0x820 | x0 | x11 | x19 | x21 | x27
  let mut v54: u64; // q0 | stack - 0x248 | stack - 0x430 | x0 | x1 | x10 | x19 | x20 | x28
  let mut v55: i64; // x1 | x12 | x19 | x20 | x22 | x23 | x24 | x26 | x8
  let mut v56: i64; // x1 | x20 | x22 | x24 | x26 | x27
  let mut v57: i64; // x1
  let mut v58: u8; // w8
  let mut v59: *mut u64; // stack - 0x210 | stack - 0x430 | stack - 0x5d0 | stack - 0x600 | stack - 0x620 | stack - 0x680 | stack - 0x700 | stack - 0x708 | stack - 0xa8 | x0 | x1 | x12 | x13 | x19 | x20 | x21 | x22 | x26 | x8 | x9
  let mut v60: *mut *const (); // x10 | x8
  let mut v61: *mut u64; // stack - 0x210 | stack - 0x5d0 | stack - 0x600 | stack - 0x700 | stack - 0x708 | x0 | x20 | x22 | x26 | x8
  let mut v62: *mut u64; // stack - 0x230 | stack - 0x238 | stack - 0x418 | stack - 0x5e0 | stack - 0x7f8 | x0 | x10 | x11 | x12 | x19 | x22 | x23 | x25 | x28 | x8 | x9
  let mut v63: [u8; 8]; // stack - 0x250 | stack - 0xa8 | x23 | x8
  let mut v64: *mut i64; // stack - 0x248 | stack - 0x428 | stack - 0x7d8 | x11 | x12 | x27 | x8 | x9
  let mut v65: u64; // d0 | stack - 0x238 | stack - 0x5c7 | stack - 0x5d8 | stack - 0x668 | stack - 0x6f0 | x11 | x19 | x21 | x24 | x28 | x8 | x9
  let mut v66: u64; // d1 | q0 | stack - 0x6e8 | stack - 0x7e8 | x12 | x22 | x9
  let mut v67: *mut u64; // stack - 0x7d0 | stack - 0x7f0 | x10 | x11 | x12 | x24 | x8 | x9
  let mut v68: *mut i64; // x9
  let mut v69: i64; // stack - 0x228 | stack - 0x240 | stack - 0x250 | stack - 0x850 | x12 | x22 | x26 | x8 | x9
  let mut v70: *mut u64; // x9
  let mut v71: i64; // stack - 0x220 | stack - 0x228 | stack - 0x240 | stack - 0x248 | stack - 0x250 | tmp_ldxn | x0 | x1 | x10 | x12 | x19 | x21 | x22 | x24 | x26 | x27 | x28 | x8 | x9
  let mut v72: *mut u64; // stack - 0x7f8 | stack - 0x808 | x10 | x25 | x28 | x8 | x9
  let mut v73: i64; // stack - 0x248 | x0 | x10 | x9
  let mut v74: *mut u64; // stack - 0x218 | stack - 0x238 | stack - 0x430 | stack - 0x5d0 | stack - 0x600 | stack - 0x800 | stack - 0xa0 | stack - 0xb0 | x1 | x11 | x19 | x20 | x21 | x22 | x26 | x8 | x9
  let mut v75: u64; // q1 | stack - 0x430 | stack - 0x7e8 | stack - 0x818 | stack - 0x860 | x12 | x22 | x26 | x8 | x9
  let mut v76: *mut u64; // stack - 0x5e0 | stack - 0x7f0 | x0 | x10 | x11 | x12 | x22 | x24 | x8 | x9
  let mut v77: *mut u8; // stack - 0x7d0 | x10 | x13 | x22
  let mut v78: [u8; 8]; // stack - 0x240 | stack - 0x5d8 | stack - 0x820 | x1 | x13 | x20
  let mut v79: [u8; 8]; // stack - 0x230 | stack - 0x240 | stack - 0x250 | stack - 0x420 | stack - 0x838 | x11 | x19 | x26 | x8 | x9
  let mut v80: u64; // stack - 0x280 | stack - 0x290 | stack - 0x430 | x19 | x23 | x8 | x9
  let mut v81: *mut *const (); // x20
  let mut v82: *mut u64; // x22 | x24 | x8
  let mut v83: u64; // x11 | x19 | x22
  let mut v84: *mut u64; // stack - 0x430 | stack - 0x5d0 | stack - 0x708 | stack - 0xa0 | stack - 0xb0 | x0 | x1 | x11 | x19 | x20 | x21 | x22 | x23 | x26 | x8
  let mut v85: u64; // d2 | x1 | x22
  let mut v86: *mut u8; // stack - 0x7d0 | x10 | x13 | x22
  let mut v87: *mut *mut u64; // x23 | x25
  let mut v88: *mut u64; // stack - 0x7f8 | x0 | x22 | x23 | x8 | x9
  let mut v89: u64; // stack - 0x7f8 | stack - 0x800 | x10 | x11 | x23 | x24 | x9
  let mut v90: *mut *const (); // stack - 0x428 | stack - 0x810 | x0 | x24 | x26 | x9
  let mut v91: u64; // stack - 0x7f0 | x24
  let mut v92: *mut *const (); // stack - 0x5e0 | stack - 0x818 | x24
  let mut v93: *mut *mut u64; // x23 | x25
  let mut v94: i64; // x25 | x27
  let mut v95: [u8; 8]; // stack - 0x250 | stack - 0x288 | x24 | x26 | x27 | x8
  let mut v96: *mut u64; // stack - 0x418 | stack - 0x7f8 | stack - 0x808 | x0 | x10 | x11 | x22 | x23 | x25 | x28 | x8 | x9
  let mut v97: u64; // x28 | x8
  let mut v98: u64; // d0 | stack - 0x250 | stack - 0x7f8 | x24 | x28
  let mut v99: u64; // q2
  let mut v100: *mut u64; // stack - 0x230 | stack - 0x250 | stack - 0x870 | x8 | x9
  let mut v101: u64; // stack - 0x848 | x8
  let mut v102: *mut u64; // stack - 0x828 | x11 | x24
  let mut v103: u64; // d1 | stack - 0x240 | stack - 0x7b0
  let mut v104: *mut u64; // q1 | stack - 0x238 | stack - 0x7a8
  let mut v105: *mut u64; // stack - 0x7a0 | x10
  let mut v106: [u8; 16]; // q1 | stack - 0x220 | stack - 0x790
  let mut v107: u64; // d0 | stack - 0x780
  let mut v108: u64; // q0 | stack - 0x208 | stack - 0x778
  let mut v109: u64; // q1 | stack - 0x768
  let mut v110: u64; // d0 | stack - 0x760
  let mut v111: u64; // q0 | stack - 0x758
  let mut v112: u64; // d1 | stack - 0x750
  let mut v113: u64; // d0 | stack - 0x740
  let mut v114: u64; // q0 | stack - 0x738
  let mut v115: u64; // d1 | stack - 0x730
  let mut v116: u64; // q1 | stack - 0x728
  let mut v117: u64; // d0 | stack - 0x720
  let mut v118: u64; // q0 | stack - 0x718
  let mut v119: u64; // stack - 0x710 | x8
  let mut v120: *mut u64; // stack - 0x238 | stack - 0x700 | x10 | x20 | x26 | x8
  let mut v121: *mut u64; // stack - 0x6f8 | x8
  let mut v122: [u8; 7]; // stack - 0x5bf | stack - 0x6e8
  let mut v123: u8; // stack - 0x5b8 | stack - 0x6e1
  let mut v124: [u8; 7]; // stack - 0x5b7 | stack - 0x6e0
  let mut v125: [u8; 7]; // stack - 0x6c8
  let mut v126: u8; // stack - 0x6c1
  let mut v127: [u8; 7]; // stack - 0x6c0
  let mut v128: u8; // stack - 0x6b9
  let mut v129: *mut u64; // stack - 0x6b8 | stack - 0x700 | x10 | x26 | x8
  let mut v130: *mut u64; // stack - 0x6b0 | stack - 0x6d0 | x11
  let mut v131: u64; // stack - 0x6a8
  let mut v132: *mut u64; // stack - 0x6a0 | stack - 0x6c0 | stack - 0x708 | x0 | x20 | x9
  let mut v133: *mut u64; // stack - 0x698 | stack - 0x700 | x10 | x26 | x8
  let mut v134: *mut u64; // stack - 0x690 | stack - 0x6f8 | x8
  let mut v135: u8; // stack - 0x678 | w19
  let mut v136: [u8; 7]; // stack - 0x677
  let mut v137: u8; // stack - 0x670
  let mut v138: [u8; 7]; // stack - 0x66f
  let mut v139: u8; // stack - 0x668
  let mut v140: i32; // stack - 0x667 | w13
  let mut v141: [u8; 3]; // stack - 0x663
  let mut v142: [u8; 7]; // stack - 0x5f8 | stack - 0x658 | stack - 0x6c8
  let mut v143: u8; // stack - 0x5f1 | stack - 0x651 | stack - 0x6c1
  let mut v144: [u8; 7]; // stack - 0x5f0 | stack - 0x650 | stack - 0x6c0
  let mut v145: [u8; 9]; // stack - 0x649
  let mut v146: *mut u64; // d0 | stack - 0x600 | stack - 0x620 | stack - 0x640 | stack - 0x660 | stack - 0x6d0
  let mut v147: [u8; 7]; // stack - 0x5f8 | stack - 0x618 | stack - 0x638 | stack - 0x658 | stack - 0x6c8
  let mut v148: u8; // stack - 0x5f1 | stack - 0x611 | stack - 0x631 | stack - 0x651 | stack - 0x6c1
  let mut v149: [u8; 7]; // stack - 0x5f0 | stack - 0x610 | stack - 0x630 | stack - 0x650 | stack - 0x6c0
  let mut v150: [u8; 7]; // stack - 0x5f8 | stack - 0x618 | stack - 0x658
  let mut v151: u8; // stack - 0x5f1 | stack - 0x611 | stack - 0x651
  let mut v152: [u8; 7]; // stack - 0x5f0 | stack - 0x610 | stack - 0x650
  let mut v153: u8; // stack - 0x609
  let mut v154: [u8; 7]; // stack - 0x5f8 | stack - 0x618 | stack - 0x658 | stack - 0x6c8
  let mut v155: u8; // stack - 0x5f1 | stack - 0x611 | stack - 0x651 | stack - 0x6c1
  let mut v156: [u8; 7]; // stack - 0x5f0 | stack - 0x610 | stack - 0x650 | stack - 0x6c0
  let mut v157: u8; // stack - 0x5e9
  let mut v158: *mut u64; // stack - 0x5e0 | x0 | x12 | x24
  let mut v159: u64; // stack - 0x5d8 | x1 | x21
  let mut v160: u8; // stack - 0x428 | stack - 0x5c8 | w10 | w20 | w27
  let mut v161: [u8; 7]; // stack - 0x5c7
  let mut v162: u8; // stack - 0x5c0
  let mut v163: [u8; 7]; // stack - 0x5bf | stack - 0x6e8
  let mut v164: u8; // stack - 0x5b8 | stack - 0x6e1
  let mut v165: [u8; 7]; // stack - 0x5b7 | stack - 0x6e0
  let mut v166: i64; // stack - 0x598 | x8
  let mut v167: u64; // stack - 0x590
  let mut v168: u64; // stack - 0x588
  let mut v169: u64; // stack - 0x580
  let mut v170: *mut u64; // stack - 0x418 | stack - 0x808 | w8 | w9 | x19 | x28 | x8
  let mut v171: u32; // stack - 0x400
  let mut v172: u64; // stack - 0x280 | stack - 0x290 | stack - 0x430 | x19 | x9
  let mut v173: u64; // stack - 0x288
  let mut v174: u64; // stack - 0x280 | stack - 0x290 | stack - 0x430 | x19 | x9
  let mut v175: i64; // stack - 0x270 | x8
  let mut v176: u64; // q0 | stack - 0x240 | stack - 0x248 | stack - 0x677 | stack - 0x678 | stack - 0x800 | stack - 0x818 | stack - 0x828 | x10 | x11 | x20 | x24 | x8 | x9
  let mut v177: u64; // q0 | stack - 0x228 | stack - 0x798 | stack - 0x850 | x19 | x22 | x8
  let mut v178: u32; // stack - 0x220
  let mut v179: u32; // stack - 0x21c
  let mut v180: *mut u64; // q1 | stack - 0x218 | stack - 0x238 | stack - 0x5d0 | stack - 0x700 | x10 | x22
  let mut v181: *mut u64; // d0 | stack - 0x210 | stack - 0x6f8 | x20 | x8
  let mut v182: u64; // q1 | stack - 0x1f8 | stack - 0x768
  let mut v183: u64; // d0 | stack - 0x1d0 | stack - 0x740
  let mut v184: u64; // q0 | stack - 0x1c8 | stack - 0x738
  let mut v185: u64; // d1 | stack - 0x1c0 | stack - 0x730
  let mut v186: u64; // q1 | stack - 0x1b8 | stack - 0x728
  let mut v187: u64; // d0 | stack - 0x1b0 | stack - 0x720
  let mut v188: u64; // q0 | stack - 0x1a8 | stack - 0x718
  let mut v189: u64; // stack - 0x1a0 | stack - 0x710 | x8
  let mut v190: *mut u64; // stack - 0x430 | stack - 0x5d0 | stack - 0x600 | stack - 0xa0 | stack - 0xb0 | x0 | x1 | x20 | x21 | x22 | x9
  let mut v191: *mut u64; // stack - 0x430 | stack - 0x5d0 | stack - 0xa8 | x1 | x21 | x22
  let mut v192: *mut u64; // stack - 0x430 | stack - 0x5d0 | stack - 0x600 | stack - 0xa0 | stack - 0xb0 | x0 | x1 | x20 | x21 | x22 | x9
  let mut v193: i64; // stack - 0x98 | x8
  let mut v194: i64; // stack - 0x90 | x8 | x9
  let mut v195: i64; // stack - 0x88 | x8
  let mut v196: i64; // stack - 0x80 | x9
  
  __RNvXs5_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&mut v25,a0);
  __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20drain_legacy_extentsCs8hsSsqM5tuH_9delta_app(&mut v25);
  v26 = core::ptr::null_mut__;
  v121 = core::ptr::null_mut__;
  v71 = *(*(&mut a1[0x14] as *mut [u8; 16]) as *mut i64);
  v74 = a1[0x15] as *mut u64;
  v21._0_16_ = *(&mut a1[0x14] as *mut [u8; 16]);
  v59 = a1[0x16] as *mut u64;
  if v71 == 0 {
    v59 = core::ptr::null_mut__;
  }
  v79 = CONCAT71(0,v71 != 0) as *mut u64;
  v64 = a1[9] as *mut i64;
  if a1[6] == 0 {
    v13._0_8_ = 1;
    if v64 == core::ptr::null_mut__ {
      v13._0_8_ = 2;
    }
// label_10092659c:
    v170._0_4_ = 0;
    v90 = v16 as *mut u64;
    v14._0_8_ = &mut a1[5] as [u8; 8];
    v13._8_8_ = v64 as *mut *const ();
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(v13);
    memcpy(v20,v13,0x120);
    v176 = 0;
    v16._0_8_ = v79;
    v179 = ((v71 as u64) >> 0x20) as u32;
    v178 = v71 as u32;
    v177 = 0;
    v15._0_16_ = v21._0_16_;
    v45[1] = v79 as *mut u64;
    v180 = v74;
    v181 = v59;
// label_10092662c:
    v88 = &mut v27;
    if v79 != 2 {
      if v181 == core::ptr::null_mut__ {
// label_100926708:
        v16._0_8_ = 2;
        /* kuna: unstructured goto to label_100926710 */ panic!("kuna: unstructured goto to label_100926710");
      }
      v181 = (v181 as i64 - 1) as *mut u64;
      if (v79 != 1 || (v176 != 0)) {
        v60 = v176 as *mut *const ();
        if v79 as u64 & 1 == 0 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953cc38);
          v45[1] = v70;
          /* kuna: unstructured goto to label_100928744 */ panic!("kuna: unstructured goto to label_100928744");
        }
      }
      else {
        v176 = v15._0_8_;
        while v45[0] != core::ptr::null_mut__ {
          v176 = *((v176 as i64 + 0x220) as *mut [u8; 8]);
          v45[0] = (v45[0] as i64 + -1) as *mut u64;
        }
        v16._0_8_ = 1;
        v15._0_16_ = ZEXT816(0);
        v60 = v176 as *mut *const ();
      }
      v71 = v60 as i64;
      v79 = v15._0_8_;
      if ((*((v60 as i64 + 0x21a) as *mut u16) as u64) as *mut u64) <= v45[0] { // branch-flip
        loop {
          v60 = *((v71 + 0x210) as *mut *mut *const ());
          if v60 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1009287e0 */ panic!("kuna: unstructured goto to label_1009287e0");
          }
          v79 = (v79 as i64 + 1) as i64;
          v1 = (v71 + 0x218) as *mut u16;
          v62 = (*v1 as u64) as *mut u64;
          v71 = v60 as i64;
          if !(*((v60 as i64 + 0x21a) as *mut u16) <= *v1) {
            break;
          }
        }
      }
      else {
        v62 = v45[0];
      }
      if v79 != 0 { // branch-flip
        v64 = (v60 as i64 + v62 as i64 * 8 + 0x228) as *mut i64;
        loop {
          v71 = *v64;
          v64 = (v71 + 0x220) as *mut i64;
          v79 = (v79 as i64 + -1) as i64;
          if !(v79 != 0) {
            break;
          }
        }
        v65 = 0;
      }
      else {
        v65 = v62 as i64 + 1;
        v71 = v60 as i64;
      }
      v176 = v71 as [u8; 8];
      v21._8_8_ = 0;
      v21._0_8_ = v65;
      v15._0_16_ = v21._0_16_ << 0x40;
      v59 = (v60 as i64 + v62 as i64 * 0x20) as *mut u64;
      v7 = *(&mut v59[1] as *mut u8);
      if v7 == 2 {
        /* kuna: unstructured goto to label_100926708 */ panic!("kuna: unstructured goto to label_100926708");
      }
      v74 = *v59 as *mut u64;
      v71 = v60 as i64 + v62 as i64 * 0x10;
      v90 = *((v71 + 0x160) as *mut *mut *const ());
      v77 = *((v71 + 0x168) as *mut *mut u8);
      v27 = *((v59 as i64 + 9) as *mut u64);
      v124 = ((v59[3] as u64) >> 8) as [u8; 7];
      v123 = ((*((v59 as i64 + 0x11) as *mut u64) as u64) >> 0x38) as u8;
      v122 = *((v59 as i64 + 0x11) as *mut u64) as [u8; 7];
// label_10092678c:
      v162 = (v27 >> 0x38) as u8;
      v161 = v27 as [u8; 7];
      v163 = v122;
      v165 = v124;
      v164 = v123;
      v13[8] = v7;
      v13._0_8_ = v74 as u64;
      v13._9_7_ = v161;
      v79 = CONCAT71(v122,v162) as *mut u64;
      v14[8] = v123;
      v14._0_8_ = v79;
      v14._9_7_ = v124;
      v34 = v74;
      v160 = v7;
      if v26 != core::ptr::null_mut__ {
        v84 = 0x10 as *mut u64;
        v59 = v26;
        v52 = v120;
        if v7 & 1 == 0 {
          v84 = 0x14 as *mut u64;
        }
        loop {
          v9 = *((v59 as i64 + 0x21a) as *mut u16);
          v87 = (v9 as u64) as *mut *mut u64;
          v86 = (v59 as i64 + 9) as *mut u8;
          v96 = ((v87 as i64) << 5) as *mut u64;
          v93 = 0xffffffffffffffff as *mut *mut u64;
          loop {
            if v96 == core::ptr::null_mut__ {
              v96 = core::ptr::null_mut__;
              v93 = v87;
              v65 = v27;
              /* kuna: unstructured goto to label_100926868 */ panic!("kuna: unstructured goto to label_100926868");
            }
            v61 = *(&mut v86[-9] as *mut *mut u64);
            v58 = v61 < v74;
            if v74 < v61 {
              v58 = 0xff;
            }
            if (v74 == v61 && (v58 = v7 - v86[-1], v58 == b'\0')) {
              v51 = memcmp(v29,v86,v84 as u64);
              v58 = 0 < v51;
              if v51 <= -1 {
                v58 = 0xff;
              }
            }
            v86 = &mut v86[0x20];
            v93 = (v93 as i64 + 1) as *mut *mut u64;
            v96 = &mut v96[-4];
            if !(v58 == 0x1) {
              break;
            }
          }
          v65 = v27;
          if v58 == b'\0' {
            v79 = v59 as [u8; 8];
            /* kuna: unstructured goto to label_100926880 */ panic!("kuna: unstructured goto to label_100926880");
          }
// label_100926868:
          v27 = v65;
          if v52 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_100926918 */ panic!("kuna: unstructured goto to label_100926918");
          }
          v52 = (v52 as i64 - 1) as *mut u64;
          v59 = v59[v93 as i64 + 0x44] as *mut u64;
        }
      }
      v59 = (v7 as u64) as *mut u64;
      if v7 == 2 {
        v93 = &mut v26;
        /* kuna: unstructured goto to label_10092660c */ panic!("kuna: unstructured goto to label_10092660c");
      }
      v62 = v170;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x220,8) as *mut u64;
      v84 = v74;
      v86 = v77;
      if v52 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10092876c */ panic!("kuna: unstructured goto to label_10092876c");
      }
      v52[0x42] = 0;
      v26 = v52;
      v120 = core::ptr::null_mut__;
      *((v52 as i64 + 0x21a) as *mut u16) = 1;
      *v52 = v74 as u64;
      *(&mut v52[1] as *mut u8) = v7;
      *((v52 as i64 + 9) as *mut u32) = v27 as u32;
      *((v52 as i64 + 0xc) as *mut u32) = v27._3_4_;
      v52[2] = v79;
      v52[3] = v62 as u64;
      v52[0x2c] = v90 as u64;
      v52[0x2d] = v77 as u64;
      /* kuna: unstructured goto to label_1009268e8 */ panic!("kuna: unstructured goto to label_1009268e8");
    }
// label_100926710:
    if v20._0_8_ != -1 {
      if ((v28[0] as i32 != 0 && (v64 = v28[(v28[0] & 0xffffffff) * 2 + -1] as *mut i64, *v64 == 1)) && (v65 = v28[(v28[0] & 0xffffffff) * 2], v65 < *(&mut v64[0x83] as *mut u32))) {
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryuNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v20);
        v90 = v64[v65 * 6 + 0x88] as *mut u64;
        v77 = v64[v65 * 6 + 0x89] as *mut u8;
        v74 = v64[v65 * 6 + 0x84] as *mut u64;
        v7 = *(&mut v64[v65 * 6 + 0x85] as *mut u8);
        v124 = ((v64[v65 * 6 + 0x87] as u64) >> 8) as [u8; 7];
        v27 = *((v64 as i64 + v65 * 0x30 + 0x429) as *mut u64);
        v66 = *((v64 as i64 + v65 * 0x30 + 0x431) as *mut u64);
        v123 = ((v66 as u64) >> 0x38) as u8;
        v122 = v66 as [u8; 7];
        if v7 != 2 {
          /* kuna: unstructured goto to label_10092678c */ panic!("kuna: unstructured goto to label_10092678c");
        }
      }
    }
    v134 = v121;
    if v26 == core::ptr::null_mut__ {
      v134 = core::ptr::null_mut__;
    }
    v30 = ((v26 != core::ptr::null_mut__) as u64) as *mut u64;
    v126 = 0;
    v125 = 0;
    v128 = ((v26 as u64) >> 0x38) as u8;
    v127 = SUB87(v26,0);
    v129 = v120;
    v131 = 0;
    v132 = v26;
    v133 = v120;
    v130 = v30;
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8hsSsqM5tuH_9delta_app(v16,&mut v30);
    if v16._0_8_ == 0 {
      /* kuna: unstructured goto to label_1009282e8 */ panic!("kuna: unstructured goto to label_1009282e8");
    }
    v71 = a1[1];
    v46 = v71 == 0;
    v64 = a1[4] as *mut i64;
    if !v46 {
      v64 = &mut a1[1];
    }
    v47 = a1[4] as *mut i64 == core::ptr::null_mut__;
    v66 = 1;
    if v47 {
      v66 = 2;
    }
    v73 = a1[10];
    v94 = *a1;
    if v71 != 0 {
      v66 = 0;
    }
    /* kuna: unstructured goto to label_1009270f0 */ panic!("kuna: unstructured goto to label_1009270f0");
  }
  if v64 == core::ptr::null_mut__ {
    v13._0_8_ = 0;
    v64 = &mut a1[6];
    /* kuna: unstructured goto to label_10092659c */ panic!("kuna: unstructured goto to label_10092659c");
  }
// label_1009285d8:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
// label_1009285f0:
  v90 = v102 as *mut *const ();
// label_1009285f4:
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8hsSsqM5tuH_9delta_app(v16,&mut v30);
    if !(v16._0_8_ != 0) {
      break;
    }
  }
  if v90 != core::ptr::null_mut__ {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&mut v25); // return-dupe
    return v90 as *mut u64;
  }
  /* kuna: unstructured goto to label_100928618 */ panic!("kuna: unstructured goto to label_100928618");
// label_100926918:
  v79 = v14._0_8_;
  if v7 != 2 { // branch-flip
    v96 = v170;
    if 0xb <= v9 { // branch-flip
      if 5 <= v93 { // branch-flip
        if v93 != 0x5 as *mut *mut u64 { // branch-flip
          if v93 != 0x6 as *mut *mut u64 { // branch-flip
            v93 = (v93 as i64 - 7) as *mut *mut u64;
            v46 = 1;
            v88 = 0x6 as *mut u64;
          }
          else {
            v93 = core::ptr::null_mut__;
            v46 = 1;
            v88 = 0x5 as *mut u64;
          }
        }
        else {
          v46 = 0;
          v88 = 0x5 as *mut u64;
        }
      }
      else {
        v46 = 0;
        v88 = 0x4 as *mut u64;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x220,8) as *mut u64;
      if v52 == core::ptr::null_mut__ {
// label_10092876c:
        v52 = v84;
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x220);
// label_100928778:
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v86,0xb,0x10953c650);
        v71 = v57;
// label_100928790:
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v71,0xc,0x10953bfc8);
        v53 = v52;
// label_1009287a4:
        v52 = v53;
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x280);
// label_1009287b0:
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_assertion_failed__src_len______dst_len__internal_error__entered_unreachable_code_,0x28,0x10953c1c0);
        /* kuna: unstructured goto to label_1009287c8 */ panic!("kuna: unstructured goto to label_1009287c8");
      }
      v52[0x42] = 0;
      *((v52 as i64 + 0x21a) as *mut u16) = 0;
      v86 = (*((v59 as i64 + 0x21a) as *mut u16) as u64 + !(v88 as u64)) as *mut u8;
      *((v52 as i64 + 0x21a) as *mut i16) = v86 as i16;
      v84 = &mut v59[v88 as i64 * 4];
      v66 = *v84;
      v8 = *(&mut v84[1] as *mut u8);
      v125 = SUB167(*((v84 as i64 + 9) as *mut [u8; 16]),8);
      v30 = SUB168(*((v84 as i64 + 9) as *mut [u8; 16]),0);
      v127 = ((v84[3] as u64) >> 8) as [u8; 7];
      v126 = v84[3] as u8;
      if (0xc as *mut u8) <= v86 {
        /* kuna: unstructured goto to label_100928778 */ panic!("kuna: unstructured goto to label_100928778");
      }
      v62 = v59[v88 as i64 * 2 + 0x2c] as *mut u64;
      v76 = (&mut v59[v88 as i64 * 2 + 0x2c])[1] as *mut u64;
      memcpy(v52,&mut v59[(v88 as i64 + 1) * 4],v86 as i64 * 0x20);
      memcpy(&mut v52[0x2c],&mut v59[(v88 as i64 + 1) * 2 + 0x2c],v86 as i64 * 0x10);
      *((v59 as i64 + 0x21a) as *mut i16) = v88 as i16;
      v32 = v30;
      v142 = v125;
      v144 = v127;
      v143 = v126;
      v84 = v52;
      if !v46 {
        v84 = v59;
      }
      v9 = *((v84 as i64 + 0x21a) as *mut u16);
      v61 = &mut v84[v93 as i64 * 4];
      v71 = v9 as u64 - v93 as i64;
      if v93 <= ((v9 as u64) as *mut *mut u64) && v71 != 0 { // branch-flip
        memmove(&mut v84[(v93 as i64 + 1) * 4],v61,v71 * 0x20);
        *v61 = v74 as u64;
        *(&mut v61[1] as *mut u8) = v7;
        *((v61 as i64 + 9) as *mut u32) = v27 as u32;
        *((v61 as i64 + 0xc) as *mut u32) = v27._3_4_;
        v61[2] = v79;
        v61[3] = v96 as u64;
        memmove(&mut v84[(v93 as i64 + 1) * 2 + 0x2c],&mut v84[v93 as i64 * 2 + 0x2c],v71 * 0x10);
      }
      else {
        *v61 = v74 as u64;
        *(&mut v61[1] as *mut u8) = v7;
        *((v61 as i64 + 9) as *mut u32) = v27 as u32;
        *((v61 as i64 + 0xc) as *mut u32) = v27._3_4_;
        v61[2] = v79;
        v61[3] = v96 as u64;
      }
      v84[v93 as i64 * 2 + 0x2c] = v90 as u64;
      v84[v93 as i64 * 2 + 0x2d] = v77 as u64;
      *((v84 as i64 + 0x21a) as *mut u16) = v9 + 1;
      v35 = v32;
      v154 = v142;
      v156 = v144;
      v155 = v143;
      v96 = (v8 as u64) as *mut u64;
      if v8 != 2 {
        v147 = v142;
        v146 = v32;
        v149 = v144;
        v148 = v143;
        if v59[0x42] as *mut u64 != core::ptr::null_mut__ { // branch-flip
          v74 = core::ptr::null_mut__;
          v84 = v59[0x42] as *mut u64;
          v67 = v76;
          v72 = v62;
          v75 = v66;
          v61 = v59;
          v53 = v52;
          loop {
            v59 = v84;
            v90 = &mut v27 as *mut u64;
            v9 = *(&mut v61[0x43] as *mut u16);
            v82 = (v9 as u64) as *mut u64;
            v10 = *((v59 as i64 + 0x21a) as *mut u16);
            v11 = SUB81(v96,0);
            if v10 <= 10 {
              v65 = v82 as i64 + 1;
              v74 = &mut v59[v82 as i64 * 4];
              if v10 <= v9 { // branch-flip
                *v74 = v75;
                *(&mut v74[1] as *mut u8) = v11;
                *((v74 as i64 + 9) as *mut *mut u64) = v146;
                *((v74 as i64 + 0x11) as *mut u64) = CONCAT17(v148,v147);
                v74[3] = CONCAT71(v149,v148);
                v59[v82 as i64 * 2 + 0x2c] = v72 as u64;
                v59[v82 as i64 * 2 + 0x2d] = v67 as u64;
              }
              else {
                memmove(&mut v59[v65 * 4],v74,(v10 as u64 - v82 as i64) * 0x20);
                *v74 = v75;
                *(&mut v74[1] as *mut u8) = v11;
                *((v74 as i64 + 9) as *mut *mut u64) = v146;
                *((v74 as i64 + 0x11) as *mut u64) = CONCAT17(v148,v147);
                v74[3] = CONCAT71(v149,v148);
                v74 = &mut v59[v82 as i64 * 2 + 0x2c];
                memmove(&mut v59[v65 * 2 + 0x2c],v74,(v10 as u64 - v82 as i64) * 0x10);
                *v74 = v72 as u64;
                v74[1] = v67 as u64;
                memmove(&mut v59[v82 as i64 + 0x46],&mut v59[v82 as i64 + 0x45],(v10 as u64 - v82 as i64) * 8);
                v96 = v72;
              }
              v59[v82 as i64 + 0x45] = v53 as u64;
              *((v59 as i64 + 0x21a) as *mut u16) = v10 + 1;
              if v65 < v10 as u64 + 2 {
                v71 = v82 as i64 + 0x45;
                loop {
                  v73 = v59[v71];
                  *((v73 + 0x210) as *mut *mut u64) = v59;
                  *((v73 + 0x218) as *mut i16) = v71 as i16 + -0x44;
                  v71 += 1;
                  if !(v71 - v10 as u64 != 0x46) {
                    break;
                  }
                }
              }
              /* kuna: unstructured goto to label_1009268e8 */ panic!("kuna: unstructured goto to label_1009268e8");
            }
            v74 = (v74 as i64 + 1) as *mut u64;
            v62 = (v82 as i64 + -7) as *mut u64;
            v88 = 0x5 as *mut u64;
            if v9 != 6 {
              v88 = 0x6 as *mut u64;
            }
            if v9 == 6 {
              v62 = core::ptr::null_mut__;
            }
            v76 = v82;
            v12 = v82;
            if v9 != 5 {
              v76 = v62;
              v12 = v88;
            }
            v88 = 0x4 as *mut u64;
            if 5 <= v9 {
              v82 = v76;
              v88 = v12;
            }
            v6 = 0;
            if 5 <= v9 {
              v6 = (v9 != 5) as u32;
            }
            v96 = (v6 as u64) as *mut u64;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x280,8) as *mut u64;
            if v52 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1009287a4 */ panic!("kuna: unstructured goto to label_1009287a4");
            }
            v52[0x42] = 0;
            *((v52 as i64 + 0x21a) as *mut u16) = 0;
            v86 = (*((v59 as i64 + 0x21a) as *mut u16) as u64 + !(v88 as u64)) as *mut u8;
            *((v52 as i64 + 0x21a) as *mut i16) = v86 as i16;
            v84 = &mut v59[v88 as i64 * 4];
            v66 = *v84;
            v7 = *(&mut v84[1] as *mut u8);
            v125 = SUB167(*((v84 as i64 + 9) as *mut [u8; 16]),8);
            v30 = SUB168(*((v84 as i64 + 9) as *mut [u8; 16]),0);
            v127 = ((v84[3] as u64) >> 8) as [u8; 7];
            v126 = v84[3] as u8;
            if v86 > (0xb as *mut u8) {
              /* kuna: unstructured goto to label_100928778 */ panic!("kuna: unstructured goto to label_100928778");
            }
            v62 = v59[v88 as i64 * 2 + 0x2c] as *mut u64;
            v76 = (&mut v59[v88 as i64 * 2 + 0x2c])[1] as *mut u64;
            memcpy(v52,&mut v59[(v88 as i64 + 1) * 4],v86 as i64 * 0x20);
            memcpy(&mut v52[0x2c],&mut v59[(v88 as i64 + 1) * 2 + 0x2c],v86 as i64 * 0x10);
            *((v59 as i64 + 0x21a) as *mut i16) = v88 as i16;
            v142 = v125;
            v32 = v30;
            v144 = v127;
            v143 = v126;
            v9 = *((v52 as i64 + 0x21a) as *mut u16);
            v71 = v9 as u64 + 1;
            if v9 > 0xb {
              /* kuna: unstructured goto to label_100928790 */ panic!("kuna: unstructured goto to label_100928790");
            }
            if v10 as u64 - v88 as i64 != v71 {
              /* kuna: unstructured goto to label_1009287b0 */ panic!("kuna: unstructured goto to label_1009287b0");
            }
            memcpy(&mut v52[0x44],&mut v59[v88 as i64 + 0x45],v71 * 8);
            v65 = 0;
            loop {
              v71 = v52[v65 + 0x44];
              *((v71 + 0x210) as *mut *mut u64) = v52;
              *((v71 + 0x218) as *mut i16) = v65 as i16;
              if v9 <= v65 {
                break;
              }
              v65 += 1;
              if !(v65 <= v9) {
                break;
              }
            }
            v35 = v32;
            v154 = v142;
            v156 = v144;
            v155 = v143;
            v84 = v52;
            if v6 == 0 {
              v84 = v59;
            }
            v9 = *((v84 as i64 + 0x21a) as *mut u16);
            v65 = v82 as i64 + 1;
            v61 = &mut v84[v82 as i64 * 4];
            v71 = v9 as u64 - v82 as i64;
            if v82 <= ((v9 as u64) as *mut u64) && v71 != 0 { // branch-flip
              memmove(&mut v84[v65 * 4],v61,v71 * 0x20);
              *v61 = v75;
              *(&mut v61[1] as *mut u8) = v11;
              *((v61 as i64 + 9) as *mut *mut u64) = v146;
              *((v61 as i64 + 0x11) as *mut u64) = CONCAT17(v148,v147);
              v61[3] = CONCAT71(v149,v148);
              v61 = &mut v84[v82 as i64 * 2 + 0x2c];
              memmove(&mut v84[v65 * 2 + 0x2c],v61,v71 * 0x10);
              *v61 = v72 as u64;
              v61[1] = v67 as u64;
              memmove(&mut v84[v82 as i64 + 0x46],&mut v84[v82 as i64 + 0x45],v71 * 8);
            }
            else {
              *v61 = v75;
              *(&mut v61[1] as *mut u8) = v11;
              *((v61 as i64 + 9) as *mut *mut u64) = v146;
              *((v61 as i64 + 0x11) as *mut u64) = CONCAT17(v148,v147);
              v61[3] = CONCAT71(v149,v148);
              v84[v82 as i64 * 2 + 0x2c] = v72 as u64;
              v84[v82 as i64 * 2 + 0x2d] = v67 as u64;
            }
            v84[v82 as i64 + 0x45] = v53 as u64;
            *((v84 as i64 + 0x21a) as *mut u16) = v9 + 1;
            if v65 < v9 as u64 + 2 {
              v71 = v82 as i64 + 0x45;
              loop {
                v73 = v84[v71];
                *((v73 + 0x210) as *mut *mut u64) = v84;
                *((v73 + 0x218) as *mut i16) = v71 as i16 + -0x44;
                v71 += 1;
                if !(v71 - v9 as u64 != 0x46) {
                  break;
                }
              }
            }
            v38 = v35;
            v150 = v154;
            v152 = v156;
            v151 = v155;
            v96 = (v7 as u64) as *mut u64;
            v90 = v82 as *mut *const ();
            if v7 == 2 {
              /* kuna: unstructured goto to label_1009268e8 */ panic!("kuna: unstructured goto to label_1009268e8");
            }
            v147 = v154;
            v146 = v35;
            v149 = v156;
            v148 = v155;
            v84 = v59[0x42] as *mut u64;
            v67 = v76;
            v72 = v62;
            v75 = v66;
            v61 = v59;
            v53 = v52;
            if !(v59[0x42] as *mut u64 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        else {
          v74 = core::ptr::null_mut__;
          v61 = v59;
        }
        v59 = v120;
        v84 = v26;
        if v26 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1009287ec */ panic!("kuna: unstructured goto to label_1009287ec");
        }
        v53 = __RNvMs_NtCshxvaOLs88l5_5alloc5boxedINtB4_3BoxINtNtNtNtB6_11collections5btree4node12InternalNodeTyNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtNtBL_7set_val9SetValZSTEE13new_uninit_inCs8hsSsqM5tuH_9delta_app() as *mut u64;
        v53[0x42] = 0;
        *((v53 as i64 + 0x21a) as *mut u16) = 0;
        v53[0x44] = v84 as u64;
        v61 = (v59 as i64 + 1) as *mut u64;
        if (0xffffffffffffffff as *mut u64) <= v59 {
          /* kuna: unstructured goto to label_1009287f8 */ panic!("kuna: unstructured goto to label_1009287f8");
        }
        v84[0x42] = v53 as u64;
        *(&mut v84[0x43] as *mut u16) = 0;
        v26 = v53;
        v120 = v61;
        if v74 != v59 {
          /* kuna: unstructured goto to label_100928804 */ panic!("kuna: unstructured goto to label_100928804");
        }
        v9 = *((v53 as i64 + 0x21a) as *mut u16);
        if 0xb <= v9 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778facf,0x20,0x10953c7f8); // return-dupe
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v59); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *((v53 as i64 + 0x21a) as *mut u16) = v9 + 1;
        v74 = &mut v53[v9 as u64 * 4];
        *v74 = v66;
        *(&mut v74[1] as *mut u8) = v96 as u8;
        *((v74 as i64 + 9) as *mut *mut u64) = v146;
        *((v74 as i64 + 0x11) as *mut u64) = CONCAT17(v148,v147);
        v74[3] = CONCAT71(v149,v148);
        v53[v9 as u64 * 2 + 0x2c] = v62 as u64;
        v53[v9 as u64 * 2 + 0x2d] = v76 as u64;
        v53[v9 as u64 + 0x45] = v52 as u64;
        v52[0x42] = v53 as u64;
        *(&mut v52[0x43] as *mut u16) = v9 + 1;
        v90 = v76 as *mut *const ();
      }
    }
    else {
      v84 = &mut v59[v93 as i64 * 4];
      v71 = v87 as i64 - v93 as i64;
      if v93 <= v87 && v71 != 0 { // branch-flip
        memmove(&mut v59[(v93 as i64 + 1) * 4],v84,v71 * 0x20);
        *v84 = v74 as u64;
        *(&mut v84[1] as *mut u8) = v7;
        *((v84 as i64 + 9) as *mut u32) = v27 as u32;
        *((v84 as i64 + 0xc) as *mut u32) = v27._3_4_;
        v84[2] = v79;
        v84[3] = v96 as u64;
        memmove(&mut v59[(v93 as i64 + 1) * 2 + 0x2c],&mut v59[v93 as i64 * 2 + 0x2c],v71 * 0x10);
      }
      else {
        *v84 = v74 as u64;
        *(&mut v84[1] as *mut u8) = v7;
        v27._0_4_ = v65 as u32;
        *((v84 as i64 + 9) as *mut u32) = v27 as u32;
        v27._3_4_ = (v65 >> 0x18) as u32;
        *((v84 as i64 + 0xc) as *mut u32) = v27._3_4_;
        v84[2] = v14._0_8_;
        v84[3] = v170 as u64;
      }
      v59[v93 as i64 * 2 + 0x2c] = v90 as u64;
      v59[v93 as i64 * 2 + 0x2d] = v77 as u64;
      *((v59 as i64 + 0x21a) as *mut u16) = v9 + 1;
    }
// label_1009268e8:
    v121 = (v121 as i64 + 1) as *mut u64;
  }
  else {
    v93 = &mut v26;
// label_100926880:
// label_10092660c:
    v88 = *((v79 as i64 + (v93 as i64 * 2 + 0x2c) * 8) as *mut *mut u64);
    v86 = *((v79 as i64 + (v93 as i64 * 2 + 0x2d) * 8) as *mut *mut u8);
    *((v79 as i64 + (v93 as i64 * 2 + 0x2c) * 8) as *mut *mut *const ()) = v90;
    *((v79 as i64 + (v93 as i64 * 2 + 0x2d) * 8) as *mut *mut u8) = v77;
    if v88 as *mut *const () != v90 || v86 != v77 {
      /* kuna: unstructured goto to label_1009286e4 */ panic!("kuna: unstructured goto to label_1009286e4");
    }
  }
  v79 = v16._0_8_;
  /* kuna: unstructured goto to label_10092662c */ panic!("kuna: unstructured goto to label_10092662c");
// label_1009286e4:
  v13._8_8_ = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v13._0_8_ = &mut v34 as u64;
  v90 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff79,v13) as *mut u64;
  v45[1] = core::ptr::null_mut__; // branch-flip
  if v26 != core::ptr::null_mut__ {
    v176 = 0;
    v45[0] = v120;
    v15._0_8_ = v26 as [u8; 8];
    v177 = 0;
    v179 = ((v26 as u64) >> 0x20) as u32;
    v178 = SUB84(v26,0);
    v180 = v120;
    v45[1] = 0x1 as *mut u64;
    v181 = v121;
  }
  else {
// label_100928744:
    v181 = core::ptr::null_mut__;
  }
  v16._0_8_ = v45[1] as [u8; 8];
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8hsSsqM5tuH_9delta_app(v13,v16);
    if !(v13._0_8_ != 0) {
      break;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&mut v25);
  return v90 as *mut u64;
// label_1009287c8:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v96,v52);
// label_1009287d4:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v88,v52);
// label_1009287e0:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c340);
  v61 = v59;
// label_1009287ec:
  v59 = v61;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c2f8);
// label_1009287f8:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953bf98);
// label_100928804:
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778faef,0x30,0x10953c7e0);
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778facf,0x20,0x10953c7f8);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v59);
// label_1009270f0:
  loop {
    v88 = (v16._0_8_ as i64 + v15._0_8_ as i64 * 0x20) as *mut u64;
    v7 = *(&mut v88[1] as *mut u8);
    if v7 == 2 {
      break;
    }
    v59 = *v88 as *mut u64;
    v71 = v16._0_8_ as i64 + v15._0_8_ as i64 * 0x10;
    v69 = *((v71 + 0x168) as *mut i64);
    v21._0_16_ = *((v88 as i64 + 9) as *mut [u8; 16]);
    v138 = SUB167(v21._0_16_,8);
    v137 = SUB161(v21._0_16_,7);
    v136 = SUB167(v21._0_16_,0);
    v65 = v88[3];
    v141 = (v65 >> 0x28) as [u8; 3];
    v140 = (v65 >> 8) as i32;
    v139 = v65 as u8;
    v31 = v59;
    v135 = v7;
    __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24validated_insertion_runsCs8hsSsqM5tuH_9delta_app(v16,a1,&mut v31,*((v71 + 0x160) as *mut u64),v69);
    v79 = v16._0_8_;
    v60 = v176 as *mut *const ();
    v102 = v176 as *mut u64;
    if v16._0_8_ == 0xffffffffffffffff {
      /* kuna: unstructured goto to label_1009285f0 */ panic!("kuna: unstructured goto to label_1009285f0");
    }
    v24 = v15._0_8_;
    v13[8] = v135;
    v13._0_8_ = v31 as u64;
    v13._9_7_ = v136;
    v14._1_7_ = v138;
    v14[0] = v137;
    v14[8] = v139;
    v14._9_4_ = v140;
    v14._13_3_ = v141;
    v177 = 0;
    v176._0_1_ = 2;
    v45[1] = (v73 + 0x10) as *mut u64;
    v88 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v16,v13) as *mut u64;
    if ((v88 != core::ptr::null_mut__ && (*v88 as *mut u64 == v59)) && (*(&mut v88[1] as *mut u8) == v7)) {
      if v7 & 1 != 0 { // branch-flip
        v50 = *((v88 as i64 + 9) as *mut i64) == CONCAT17(v137,v136) && *((v88 as i64 + 0x11) as *mut i64) == CONCAT17(v139,v138);
      }
      else {
        v50 = 0;
        if *((v88 as i64 + 9) as *mut i64) == CONCAT17(v137,v136) && *((v88 as i64 + 0x11) as *mut i64) == CONCAT17(v139,v138) {
          v50 = *((v88 as i64 + 0x19) as *mut i32) == v140;
        }
      }
    }
    else {
      v50 = 0;
    }
    v176._0_1_ = v135;
    v16._0_8_ = v31 as [u8; 8];
    v176._1_7_ = v136;
    v15[8] = v139;
    v15._0_8_ = CONCAT71(v138,v137) as [u8; 8];
    v15._9_4_ = v140;
    v15._13_3_ = v141;
    v143 = ((v136 as [u8; 7]) >> 0x30) as u8;
    v142 = SUB167(v16._0_16_,8);
    v32 = v31;
    v145 = SUB169(v15._0_16_,7);
    v144 = CONCAT71(v138,v137) as [u8; 7];
    __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24checked_insertion_extentCs8hsSsqM5tuH_9delta_app(v13,&mut v25,v16);
    v75 = v13._0_8_;
    v90 = v13._8_8_;
    if v13._0_8_ != 2 { // branch-flip
      if v13._0_8_ == 1 {
        if v14._0_8_ != v69 as [u8; 8] { // branch-flip
          v176 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as [u8; 8];
          v16._0_8_ = &mut v32 as [u8; 8];
          v90 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff4b,v16) as *mut u64;
        }
        else {
          __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24validated_insertion_runsCs8hsSsqM5tuH_9delta_app(v16,&mut v25,&mut v32,v13._8_8_,v69);
          v22 = v16._0_8_;
          v92 = v176 as *mut *const ();
          v90 = v176 as *mut *const ();
          if v16._0_8_ != 0xffffffffffffffff {
            v78 = v15._0_8_;
            v101 = v16._0_8_ as u64;
            if (v24 != 0 && (v15._0_8_ != 0)) {
              v65 = 0;
              v83 = 0;
              loop {
                v88 = (v92 as i64 + v65 * 3 * 8) as *mut u64;
                v80 = *v88;
                v62 = (v60 as i64 + v83 * 3 * 8) as *mut u64;
                v97 = *v62;
                v98 = v88[2] + v80;
                v54 = v97;
                if v97 <= v80 {
                  v54 = v80;
                }
                v3 = v62[2] + v97;
                v89 = v3;
                if v98 <= v3 {
                  v89 = v98;
                }
                v71 = v89 - v54;
                if v54 <= v89 && v71 != 0 {
                  v91 = v62[1];
                  v89 = v88[1];
                  v178 = 0;
                  v16._0_16_ = ZEXT816(0);
                  v177 = 0;
                  v45[1] = core::ptr::null_mut__;
                  v15._0_16_ = v16._0_16_; // branch-flip
                  if *((v25 + 0x20) as *mut u32) != 0 {
                    v55 = *((v25 + 0x20) as *mut u32) as u64 * 0x38;
                    v56 = v25 + 0x28;
                    loop {
                      v2 = v56 + 0x38;
                      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v56,1);
                      v55 -= 0x38;
                      v56 = v2;
                      if !(v55 != 0) {
                        break;
                      }
                    }
                    v95 = v16._0_8_;
                  }
                  else {
                    v95 = 0;
                  }
                  v89 += v54 - v80;
                  v80 = v95 as u64;
                  if v89 <= (v95 as u64) {
                    v80 = v89;
                  }
                  v13._0_8_ = v80;
                  if v33 != 0 { // branch-flip
                    if v105 != core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
                    }
                    v16._0_8_ = 0;
                    v176 = &mut v33 as [u8; 8];
                  }
                  else {
                    v16._0_8_ = 1;
                    if v105 == core::ptr::null_mut__ {
                      v16._0_8_ = 2;
                    }
                    v176 = v105 as [u8; 8];
                  }
                  v45[0]._0_4_ = 0;
                  if v89 + v71 <= (v95 as u64) {
                    v95 = (v89 + v71) as [u8; 8];
                  }
                  v15._0_8_ = &mut v25 as [u8; 8];
                  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v16,v13,1);
                  memcpy(&mut v34,v16,0x1a0);
                  v178 = 0;
                  v16._0_16_ = ZEXT816(0);
                  v177 = 0;
                  v45[1] = core::ptr::null_mut__;
                  v15._0_16_ = v16._0_16_; // branch-flip
                  if *((v94 + 0x20) as *mut u32) != 0 {
                    v55 = *((v94 + 0x20) as *mut u32) as u64 * 0x38;
                    v56 = v94 + 0x28;
                    loop {
                      v2 = v56 + 0x38;
                      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v56,1);
                      v55 -= 0x38;
                      v56 = v2;
                      if !(v55 != 0) {
                        break;
                      }
                    }
                    v63 = v16._0_8_;
                  }
                  else {
                    v63 = 0;
                  }
                  v59 = (v91 + (v54 - v97)) as *mut u64;
                  v74 = v63 as *mut u64;
                  if v59 <= (v63 as u64) {
                    v74 = v59;
                  }
                  v35 = v74;
                  if !v47 && !v46 {
                    /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
                  }
                  v170._0_4_ = 0;
                  if ((v59 as i64 + v71) as *mut u64) <= (v63 as u64) {
                    v63 = ((v59 as i64 + v71) as *mut u64) as [u8; 8];
                  }
                  v14._0_8_ = a1 as [u8; 8];
                  v13._8_8_ = v64 as *mut *const ();
                  v13._0_8_ = v66;
                  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v13,&mut v35,1);
                  memcpy(v16,v13,0x1a0);
                  memcpy(v13,&mut v34,0x1a0);
                  v37[0] = 0;
                  v193 = 0;
                  v195 = 0;
                  v35 = v16 as *mut u64;
                  v36 = 0;
                  v172 = v80;
                  v173 = v95 as u64;
                  v174 = v80;
                  v190 = v74;
                  v191 = v63 as *mut u64;
                  v192 = v74;
                  if v13._0_8_ != 0xffffffffffffffff { // branch-flip
                    loop {
                      v21._0_16_ = __RNvXsg_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(v13);
                      v36 = SUB168(v21._0_16_,0);
                      if v36 == 0 {
                        if v13._0_8_ != 0xffffffffffffffff && v170 as i32 != 0 {
                          v170._0_4_ = 0;
                        }
                        v13._0_8_ = 0xffffffffffffffff;
                        v36 = 0;
                        if (v37[0] == 0 || (v54 = __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copiedINtB5_6CopiedINtNtNtBb_5slice4iter4IterhEENtNtNtB9_6traits8iterator8Iterator8try_folduQNCINvNvB1v_12try_for_each4callhINtNtNtBb_3ops12control_flow11ControlFlowIB2K_uNtNtBb_3cmp8OrderingEENCINvNvB1x_12iter_compare7compareINtNtB7_7flatten7FlatMapINtNtCs3D23YHuNlAj_7deltadb4rope14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEBP_NCINvNtB4Q_13worktree_text34ensure_matching_insertion_overlapsB5x_B5x_Es_0EhuNCINvNvB1v_5eq_by7comparehhNCINvYIB4o_B4L_BP_NCB6C_0EB1v_2eqB4n_E0E0E0E0B2J_ECs8hsSsqM5tuH_9delta_app(v37,&mut v35), v54 as u32 & 0xff == 2)) {
                          /* kuna: unstructured goto to label_100927598 */ panic!("kuna: unstructured goto to label_100927598");
                        }
                        break;
                      }
                      v175 = v36 + SUB168(v21._0_16_,8);
                      v54 = __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copiedINtB5_6CopiedINtNtNtBb_5slice4iter4IterhEENtNtNtB9_6traits8iterator8Iterator8try_folduQNCINvNvB1v_12try_for_each4callhINtNtNtBb_3ops12control_flow11ControlFlowIB2K_uNtNtBb_3cmp8OrderingEENCINvNvB1x_12iter_compare7compareINtNtB7_7flatten7FlatMapINtNtCs3D23YHuNlAj_7deltadb4rope14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEBP_NCINvNtB4Q_13worktree_text34ensure_matching_insertion_overlapsB5x_B5x_Es_0EhuNCINvNvB1v_5eq_by7comparehhNCINvYIB4o_B4L_BP_NCB6C_0EB1v_2eqB4n_E0E0E0E0B2J_ECs8hsSsqM5tuH_9delta_app(&mut v36,&mut v35);
                      if !(v54 as u32 & 0xff == 2) {
                        break;
                      }
                    }
                    if v54 & 0xff != 0 {
                      /* kuna: unstructured goto to label_10092763c */ panic!("kuna: unstructured goto to label_10092763c");
                    }
                  }
                  else {
// label_100927598:
                    v37[0] = 0;
                    if v193 == 0 {
                      /* kuna: unstructured goto to label_1009275cc */ panic!("kuna: unstructured goto to label_1009275cc");
                    }
                    if v193 == v194 {
                      loop {
                        v193 = 0;
// label_1009275cc:
                        if v16._0_8_ == 0xffffffffffffffff {
// label_100927614:
                          v48 = 0;
                          if v195 == 0 {
                            /* kuna: unstructured goto to label_1009272ac */ panic!("kuna: unstructured goto to label_1009272ac");
                          }
                          if v195 != v196 {
                            /* kuna: unstructured goto to label_10092763c */ panic!("kuna: unstructured goto to label_10092763c");
                          }
                          /* kuna: unstructured goto to label_1009272c0 */ panic!("kuna: unstructured goto to label_1009272c0");
                        }
                        v21._0_16_ = __RNvXsg_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(v16);
                        if SUB168(v21._0_16_,0) == 0 {
                          if (v16._0_8_ != 0xffffffffffffffff && (v45[0] as i32 != 0)) {
                            v45[0]._0_4_ = 0;
                          }
                          v16._0_8_ = 0xffffffffffffffff;
                          /* kuna: unstructured goto to label_100927614 */ panic!("kuna: unstructured goto to label_100927614");
                        }
                        v194 = SUB168(v21._0_16_,0) + SUB168(v21._0_16_,8);
                        if !(SUB168(v21._0_16_,8) == 0) {
                          break;
                        }
                      }
                    }
                    v48 = 1;
// label_1009272ac:
                    if v48 {
// label_10092763c:
                      v90 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_insertion_payloads_differ_for_the_same_delta_idattempt_to_join_into_collection_with_len___usize::MAXvalueassertion_failed__src_len______dst_len__internal_error__entered_unreachable_code_,0x2f) as *mut u64;
                      if v22 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v22 as i64 * 0x18,8);
                      }
                      /* kuna: unstructured goto to label_1009271fc */ panic!("kuna: unstructured goto to label_1009271fc");
                    }
                  }
                }
// label_1009272c0:
                if v98 <= v3 {
                  v65 += 1;
                }
                if v3 <= v98 {
                  v83 += 1;
                }
                if !(v65 < (v78 as u64) && v83 < (v24 as u64)) {
                  break;
                }
              }
            }
            /* kuna: unstructured goto to label_100927680 */ panic!("kuna: unstructured goto to label_100927680");
          }
        }
        /* kuna: unstructured goto to label_1009271fc */ panic!("kuna: unstructured goto to label_1009271fc");
      }
      v101 = 0;
      v78 = 0;
      v92 = 0x8 as *mut *const ();
// label_100927680:
      v178 = 0;
      v16._0_16_ = ZEXT816(0);
      v177 = 0;
      v45[1] = core::ptr::null_mut__;
      v15._0_16_ = v16._0_16_; // branch-flip
      if *((v25 + 0x20) as *mut u32) != 0 {
        v71 = *((v25 + 0x20) as *mut u32) as u64 * 0x38;
        v55 = v25 + 0x28;
        loop {
          v56 = v55 + 0x38;
          __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v55,1);
          v71 -= 0x38;
          v55 = v56;
          if !(v71 != 0) {
            break;
          }
        }
        v100 = v16._0_8_;
      }
      else {
        v100 = 0;
      }
      v153 = 0;
      v152 = 0;
      v151 = 0;
      v150 = 8;
      v38 = core::ptr::null_mut__;
      if v24 != 0 {
        v153 = 0;
        v152 = 0;
        v151 = 0;
        v150 = 8;
        v38 = core::ptr::null_mut__;
        v90 = v60;
        loop {
          v65 = *(v90 as *mut u64);
          v83 = *((v90 as i64 + 8) as *mut u64);
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text26uncovered_insertion_ranges(v16,v65,*((v90 as i64 + 0x10) as *mut u64) + v65,v92,v78);
          v23 = v176 as *mut *const ();
          v22 = v16._0_8_;
          if v15._0_8_ != 0 {
            v88 = (v176 as i64 + v15._0_8_ as i64 * 2 * 8) as *mut u64;
            v81 = v176 as *mut *const ();
            loop {
              v98 = *(v81 as *mut u64);
              v54 = *((v81 as i64 + 8) as *mut u64);
              v178 = 0;
              v16._0_16_ = ZEXT816(0);
              v177 = 0;
              v45[1] = core::ptr::null_mut__;
              if *((v25 + 0x20) as *mut u32) != 0 { // branch-flip
                v71 = *((v25 + 0x20) as *mut u32) as u64 * 0x38;
                v55 = v25 + 0x28;
                v15._0_16_ = v16._0_16_;
                loop {
                  v56 = v55 + 0x38;
                  __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v55,1);
                  v71 -= 0x38;
                  v55 = v56;
                  if !(v71 != 0) {
                    break;
                  }
                }
                v95 = v16._0_8_;
              }
              else {
                v95 = 0;
              }
              v59 = (v98 + (v83 - v65)) as *mut u64;
              v80 = 0;
              if v98 <= v54 {
                v80 = v54 - v98;
              }
              v13._0_8_ = v59 as u64;
              v178 = 0;
              v16._0_16_ = ZEXT816(0);
              v177 = 0;
              v45[1] = core::ptr::null_mut__;
              v15._0_16_ = v16._0_16_;
              if *((v94 + 0x20) as *mut u32) == 0 {
                v48 = 1;
                if v59 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100927874 */ panic!("kuna: unstructured goto to label_100927874");
                }
// label_10092854c:
                v90 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_imported_insertion_range_splits_a_UTF_8_charactermerge_insertion_range_overflowedassertion_failed__edge_height____self_node_height___1range_start_is_greater_than_range_end_in_BTreeSetworktree_file_inserted_overlay_is_not_valid_UTF_8invalid_worktree_text_merge_identity_copyWorktreeTextFile_text_not_loadedcaptured_source_range_overflowedcaptured_source_does_not_cover_selected_bytesassertion_failed__self_height___0merge_source_backing_offset_overflowedmerge_blob_offset_overflowedcaptured_merge_text_is_not_UTF_8planned_merge_source_is_not_source_backedmerge_payload_length_overflowedaccepted_marker_range_splits_a_UTF_8_charactermerge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idattempt_to_join_into_collection_with_len___usize::MAXvalueassertion_failed__src_len______dst_len__internal_error__entered_unreachable_code_,0x31) as *mut u64;
                if v22 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(v22 as i64) << 4,8);
                }
                if v79 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v79 as i64 * 0x18,8);
                }
                if v38 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v151,v150),v38 as i64 * 0x18,8);
                }
                /* kuna: unstructured goto to label_1009285b4 */ panic!("kuna: unstructured goto to label_1009285b4");
              }
              v71 = *((v94 + 0x20) as *mut u32) as u64 * 0x38;
              v55 = v94 + 0x28;
              loop {
                v56 = v55 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v55,1);
                v71 -= 0x38;
                v55 = v56;
                if !(v71 != 0) {
                  break;
                }
              }
              v48 = v59 as [u8; 8] == v16._0_8_;
              if (v16._0_8_ as u64) < v59 {
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
// label_100927874:
              if v48 {
                /* kuna: unstructured goto to label_100927920 */ panic!("kuna: unstructured goto to label_100927920");
              }
              if !v47 && !v46 {
                /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
              }
              v45[0]._0_4_ = 0;
              v15._0_8_ = a1 as [u8; 8];
              v176 = v64 as [u8; 8];
              v16._0_8_ = v66 as [u8; 8];
              __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v16,v13,1);
              if v45[0] as u32 == 0 {
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
              v68 = *(&mut v15[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
              if (*v68 != 1 || (v54 = *(&mut v15[(v45[0] as u32) as u64 * 0x18] as *mut u64), *(&mut v68[0xe3] as *mut u32) <= v54)) {
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
              v97 = v59 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
              if v97 != 0 {
                v6 = *((v68 as i64 + v54 * 0x84 + 0x71c) as *mut u32);
                if v6 <= v97 { // branch-flip
                  if v97 == v6 {
                    /* kuna: unstructured goto to label_100927920 */ panic!("kuna: unstructured goto to label_100927920");
                  }
                }
                else if 0xbf < *((v68 as i64 + v97 + v54 * 0x84 + 0x720) as *mut u8) {
                  /* kuna: unstructured goto to label_100927920 */ panic!("kuna: unstructured goto to label_100927920");
                }
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
// label_100927920:
              v74 = (v80 + v59 as i64) as *mut u64;
              v13._0_8_ = v74 as u64;
              v178 = 0;
              v16._0_16_ = ZEXT816(0);
              v177 = 0;
              v45[1] = core::ptr::null_mut__;
              v15._0_16_ = v16._0_16_;
              if *((v94 + 0x20) as *mut u32) == 0 {
                v48 = 1;
                if v74 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100927988 */ panic!("kuna: unstructured goto to label_100927988");
                }
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
              v71 = *((v94 + 0x20) as *mut u32) as u64 * 0x38;
              v55 = v94 + 0x28;
              loop {
                v56 = v55 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v55,1);
                v71 -= 0x38;
                v55 = v56;
                if !(v71 != 0) {
                  break;
                }
              }
              v48 = v74 as [u8; 8] == v16._0_8_;
              if (v16._0_8_ as u64) < v74 {
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
// label_100927988:
              if v48 {
                /* kuna: unstructured goto to label_100927a34 */ panic!("kuna: unstructured goto to label_100927a34");
              }
              if !v47 && !v46 {
                /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
              }
              v45[0]._0_4_ = 0;
              v15._0_8_ = a1 as [u8; 8];
              v176 = v64 as [u8; 8];
              v16._0_8_ = v66 as [u8; 8];
              __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v16,v13,1);
              if v45[0] as u32 == 0 {
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
              v68 = *(&mut v15[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
              if (*v68 != 1 || (v54 = *(&mut v15[(v45[0] as u32) as u64 * 0x18] as *mut u64), *(&mut v68[0xe3] as *mut u32) <= v54)) {
                /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
              }
              v97 = v74 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
              if v97 != 0 {
                v6 = *((v68 as i64 + v54 * 0x84 + 0x71c) as *mut u32);
                if v6 <= v97 { // branch-flip
                  if v97 != v6 {
                    /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
                  }
                }
                else if *((v68 as i64 + v97 + v54 * 0x84 + 0x720) as *mut u8) <= 0xbf {
                  /* kuna: unstructured goto to label_10092854c */ panic!("kuna: unstructured goto to label_10092854c");
                }
              }
// label_100927a34:
              v178 = 0;
              v16._0_16_ = ZEXT816(0);
              v177 = 0;
              v45[1] = core::ptr::null_mut__;
              if *((v94 + 0x20) as *mut u32) != 0 { // branch-flip
                v71 = *((v94 + 0x20) as *mut u32) as u64 * 0x38;
                v55 = v94 + 0x28;
                v15._0_16_ = v16._0_16_;
                loop {
                  v56 = v55 + 0x38;
                  __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v55,1);
                  v71 -= 0x38;
                  v55 = v56;
                  if !(v71 != 0) {
                    break;
                  }
                }
              }
              else {
                v16._0_8_ = 0;
              }
              v84 = v16._0_8_ as *mut u64;
              if v59 <= (v16._0_8_ as u64) {
                v84 = v59;
              }
              v13._0_8_ = v84 as u64;
              if v74 <= (v16._0_8_ as u64) {
                v16._0_8_ = v74 as [u8; 8];
              }
              v178 = 0;
              v59 = v84;
              if v84 <= (v16._0_8_ as u64) {
                v59 = v16._0_8_ as *mut u64;
              }
              v16._0_16_ = ZEXT816(0);
              v177 = 0;
              v45[1] = core::ptr::null_mut__;
              v15._0_16_ = v16._0_16_; // branch-flip
              if *((v94 + 0x20) as *mut u32) != 0 {
                v71 = *((v94 + 0x20) as *mut u32) as u64 * 0x38;
                v55 = v94 + 0x28;
                loop {
                  v56 = v55 + 0x38;
                  __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v55,1);
                  v71 -= 0x38;
                  v55 = v56;
                  if !(v71 != 0) {
                    break;
                  }
                }
                v48 = v84 as [u8; 8] == v16._0_8_;
                if (v16._0_8_ as u64) < v84 {
                  /* kuna: unstructured goto to label_100927bb0 */ panic!("kuna: unstructured goto to label_100927bb0");
                }
// label_100927b00:
                if !v48 {
                  if v47 || v46 {
                    v45[0]._0_4_ = 0;
                    v15._0_8_ = a1 as [u8; 8];
                    v176 = v64 as [u8; 8];
                    v16._0_8_ = v66 as [u8; 8];
                    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v16,v13,1);
                    if v45[0] as u32 != 0 {
                      v68 = *(&mut v15[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                      if (*v68 == 1 && (v54 = *(&mut v15[(v45[0] as u32) as u64 * 0x18] as *mut u64), v54 < *(&mut v68[0xe3] as *mut u32))) {
                        v97 = v84 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
                        if v97 == 0 {
                          /* kuna: unstructured goto to label_100927b04 */ panic!("kuna: unstructured goto to label_100927b04");
                        }
                        v6 = *((v68 as i64 + v54 * 0x84 + 0x71c) as *mut u32);
                        v48 = v97 == v6;
                        if v97 < v6 {
                          v48 = 0xbf < *((v68 as i64 + v97 + v54 * 0x84 + 0x720) as *mut u8);
                        }
                        /* kuna: unstructured goto to label_100927bb4 */ panic!("kuna: unstructured goto to label_100927bb4");
                      }
                    }
                    /* kuna: unstructured goto to label_100927bb0 */ panic!("kuna: unstructured goto to label_100927bb0");
                  }
                  /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
                }
// label_100927b04:
                v48 = 1;
              }
              else {
                v48 = 1;
                if v84 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100927b00 */ panic!("kuna: unstructured goto to label_100927b00");
                }
// label_100927bb0:
                v48 = 0;
              }
// label_100927bb4:
              v13._0_8_ = v59 as u64;
              v178 = 0;
              v16._0_16_ = ZEXT816(0);
              v177 = 0;
              v45[1] = core::ptr::null_mut__;
              v74 = v59;
              v15._0_16_ = v16._0_16_;
              if *((v94 + 0x20) as *mut u32) != 0 {
                v71 = *((v94 + 0x20) as *mut u32) as u64 * 0x38;
                v55 = v94 + 0x28;
                loop {
                  v56 = v55 + 0x38;
                  __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v16,v55,1);
                  v71 -= 0x38;
                  v55 = v56;
                  if !(v71 != 0) {
                    break;
                  }
                }
                v49 = v59 as [u8; 8] == v16._0_8_;
                if (v16._0_8_ as u64) >= v59 {
                  /* kuna: unstructured goto to label_100927c08 */ panic!("kuna: unstructured goto to label_100927c08");
                }
// label_100927db8:
                if !v48 {
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17log_char_boundaryB7_(a1,v84,0x10953bf80);
                }
                /* kuna: unstructured goto to label_100927dc0 */ panic!("kuna: unstructured goto to label_100927dc0");
              }
              v49 = 1;
              if v59 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_100927db8 */ panic!("kuna: unstructured goto to label_100927db8");
              }
// label_100927c08:
              if v49 {
                v74 = v84;
                if !v48 {
                  /* kuna: unstructured goto to label_100927dc0 */ panic!("kuna: unstructured goto to label_100927dc0");
                }
// label_100927cac:
                v34 = v84;
                if !v47 && !v46 {
                  /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
                }
              }
              else {
                if !v47 && !v46 {
                  /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
                }
                v45[0]._0_4_ = 0;
                v15._0_8_ = a1 as [u8; 8];
                v176 = v64 as [u8; 8];
                v16._0_8_ = v66 as [u8; 8];
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v16,v13,1);
                if v45[0] as u32 != 0 { // branch-flip
                  v68 = *(&mut v15[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                  if (*v68 != 1 || (v54 = *(&mut v15[(v45[0] as u32) as u64 * 0x18] as *mut u64), *(&mut v68[0xe3] as *mut u32) <= v54)) {
                    /* kuna: unstructured goto to label_100927c9c */ panic!("kuna: unstructured goto to label_100927c9c");
                  }
                  v97 = v59 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
                  if v97 != 0 { // branch-flip
                    v6 = *((v68 as i64 + v54 * 0x84 + 0x71c) as *mut u32);
                    v49 = v97 == v6;
                    if v97 < v6 {
                      v49 = 0xbf < *((v68 as i64 + v97 + v54 * 0x84 + 0x720) as *mut u8);
                    }
                  }
                  else {
                    v49 = 1;
                  }
                }
                else {
// label_100927c9c:
                  v49 = 0;
                }
                if v48 {
                  if v49 {
                    /* kuna: unstructured goto to label_100927cac */ panic!("kuna: unstructured goto to label_100927cac");
                  }
// label_100927dc0:
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17log_char_boundaryB7_(a1,v74,0x10953bf80);
                }
                else {
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17log_char_boundaryB7_(a1,v84,0x10953bf80);
                  if !v49 {
                    /* kuna: unstructured goto to label_100927dc0 */ panic!("kuna: unstructured goto to label_100927dc0");
                  }
                }
                v21._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25narrow_to_char_boundariesCs8hsSsqM5tuH_9delta_app(a1,v84,v59);
                v59 = SUB168(v21._0_16_,8);
                v84 = SUB168(v21._0_16_,0);
                v34 = v84;
                if !v47 && !v46 {
                  /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
                }
              }
              v170._0_4_ = 0;
              v14._0_8_ = a1 as [u8; 8];
              v13._8_8_ = v64 as *mut *const ();
              v13._0_8_ = v66;
              v34 = v84;
              __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v13,&mut v34,1);
              memcpy(v16,v13,0x1a0);
              v190 = v84;
              v191 = v59;
              v192 = v84;
              v21._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(v16);
              v85 = SUB168(v21._0_16_,8);
              v71 = SUB168(v21._0_16_,0);
              if v71 != 0 {
                loop {
                  v171 = 0;
                  v13._0_16_ = ZEXT816(0);
                  v14._0_16_ = v13._0_16_; // branch-flip
                  v43._0_16_ = v13._0_16_;
                  if *((v25 + 0x20) as *mut u32) != 0 {
                    v55 = *((v25 + 0x20) as *mut u32) as u64 * 0x38;
                    v56 = v25 + 0x28;
                    loop {
                      v2 = v56 + 0x38;
                      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v13,v56,1);
                      v55 -= 0x38;
                      v56 = v2;
                      if !(v55 != 0) {
                        break;
                      }
                    }
                    v54 = v13._0_8_;
                  }
                  else {
                    v54 = 0;
                  }
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8hsSsqM5tuH_9delta_app(&mut v25,v54,v54,v71,v85);
                  v21._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(v16);
                  v85 = SUB168(v21._0_16_,8);
                  v71 = SUB168(v21._0_16_,0);
                  if !(v71 != 0) {
                    break;
                  }
                }
              }
              v59 = CONCAT17(v153,v152) as *mut u64;
              if v59 == v38 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut v38);
              }
              v81 = (v81 as i64 + 0x10) as *mut u64;
              v62 = (CONCAT17(v151,v150) + v59 as i64 * 0x18) as *mut u64;
              *v62 = v98;
              v62[1] = v95 as u64;
              v62[2] = v80;
              v153 = (v59 as i64 + 1 >> 0x38) as u8;
              v152 = SUB87((v59 as i64 + 1) as *mut u8,0);
              if !(v81 != v88 as *mut *const ()) {
                break;
              }
            }
          }
          if v22 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(v22 as i64) << 4,8);
          }
          v90 = (v90 as i64 + 0x18) as *mut u64;
          if !(v90 != (v60 as i64 + v24 as i64 * 3 * 8) as *mut *const ()) {
            break;
          }
        }
      }
      if v79 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v79 as i64 * 0x18,8);
      }
      v59 = v38;
      v88 = v13 as *mut u64;
      if v75 != 1 { // branch-flip
        v16._8_7_ = v142;
        v16._0_8_ = v32 as [u8; 8];
        v16[0xf] = v143;
        v15._7_9_ = v145;
        v15._0_7_ = v144;
        v45[1] = v100 as *mut u64;
        v177 = v69;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorE6upsertCs8hsSsqM5tuH_9delta_app(v13,&mut v41,v16);
        if !v50 {
// label_100928078:
          if v38 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v151,v150),v38 as i64 * 0x18,8);
          }
        }
        else {
          v17._8_7_ = v150;
          v17._0_8_ = v38 as u64;
          v17[0xf] = v151;
          v161 = SUB167(v17._0_16_,9);
          v160 = v150 as u8;
          v34 = v38;
          v163 = (CONCAT17(v153,v152) >> 8) as [u8; 7];
          v162 = v152 as u8;
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text23coalesce_insertion_runs(&mut v35,&mut v34);
          v59 = v35;
          v90 = CONCAT17(v155,v154) as *mut u64;
          if v35 == 0xffffffffffffffff as *mut u64 {
// label_1009285b4:
            if v101 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v101 * 0x18,8);
            }
            /* kuna: unstructured goto to label_1009285f4 */ panic!("kuna: unstructured goto to label_1009285f4");
          }
          v71 = CONCAT17(v157,v156);
          v65 = v71 * 0x18;
          v21._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v65);
          v52 = SUB168(v21._0_16_,8);
          v88 = SUB168(v21._0_16_,0);
          v62 = v88;
          if v52 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,v88) as *mut u64;
          }
          if v62 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1009287d4 */ panic!("kuna: unstructured goto to label_1009287d4");
          }
          *v62 = 1;
          v62[1] = 1;
          memcpy(&mut v62[2],v90,v65);
          if v59 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v59 as i64 * 0x18,8);
          }
          v16._8_7_ = v142;
          v16._0_8_ = v32 as [u8; 8];
          v16[0xf] = v143;
          v15._7_9_ = v145;
          v15._0_7_ = v144;
          v45[1] = v62;
          v177 = v71;
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB7_9allocator12ArcAllocatorE6upsertCs8hsSsqM5tuH_9delta_app(v13,&mut v42,v16);
          if v13[8] != 0x2 {
            v71 = *(v43._0_8_ as *mut i64);
            *(v43._0_8_ as *mut i64) = v71 + -1;
            LORelease();
            if v71 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(v43);
            }
          }
        }
        if v101 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v101 * 0x18,8);
        }
      }
      else {
        v65 = CONCAT17(v153,v152);
        if v65 == 0 {
          /* kuna: unstructured goto to label_100928078 */ panic!("kuna: unstructured goto to label_100928078");
        }
        v40 = v101;
        v18 = CONCAT17(v151,v150) as *mut ();
        v158 = v92 as *mut u64;
        v159 = v78 as u64;
        if v101 - v78 as i64 < v65 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v40,v78,v65,8,0x18);
          v78 = v159 as [u8; 8];
          v92 = v158 as *mut *const ();
        }
        memcpy((v92 as i64 + v78 as i64 * 3 * 8) as *mut u64,v18,v65 * 0x18);
        v65 = v78 as i64 + v65;
        v159 = v65;
        if v59 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v59 as i64 * 0x18,8);
        }
        v13._0_8_ = v39 as u64;
        if 2 <= v65 {
          if 0x15 <= v65 { // branch-flip
            __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunNCINvMB6_SBT_20sort_unstable_by_keyjNCINvMs7_BV_INtBV_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE21import_insertion_runsB2U_E0E0ECs4aaFWX6sHoc_10diff_store(v158,v65,v13);
          }
          else {
            v71 = 0;
            v62 = &mut v158[3];
            v76 = v158;
            loop {
              v67 = v62;
              v83 = v76[3];
              if v83 < *v76 {
                v98 = *(*(&mut v76[4] as *mut [u8; 16]) as *mut u64);
                v54 = v76[5];
                v16._0_16_ = *(&mut v76[4] as *mut [u8; 16]);
                v69 = v71;
                loop {
                  v55 = v69;
                  v59 = (v158 as i64 + v55) as *mut u64;
                  v59[3] = *v59;
                  v59[4] = v59[1];
                  v59[5] = v59[2];
                  if v55 == 0 {
                    v62 = v158;
                    /* kuna: unstructured goto to label_100928264 */ panic!("kuna: unstructured goto to label_100928264");
                  }
                  v69 = v55 + -0x18;
                  if !(v83 < (v59[-3] as u64)) {
                    break;
                  }
                }
                v62 = (v158 as i64 + v55) as *mut u64;
// label_100928264:
                *v62 = v83;
                v62[1] = v98;
                v62[2] = v54;
              }
              v62 = &mut v67[3];
              v71 += 0x18;
              v76 = v67;
              if !(v62 != &mut v158[v65 * 3]) {
                break;
              }
            }
          }
        }
        __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text23coalesce_insertion_runs(&mut v34,&mut v40);
        v59 = v34;
        v90 = CONCAT71(v161,v160) as *mut u64;
        if v34 == 0xffffffffffffffff as *mut u64 {
          /* kuna: unstructured goto to label_1009285f4 */ panic!("kuna: unstructured goto to label_1009285f4");
        }
        v71 = CONCAT71(v163,v162);
        v65 = v71 * 0x18;
        v21._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v65);
        v52 = SUB168(v21._0_16_,8);
        v96 = SUB168(v21._0_16_,0);
        v62 = v96;
        if v52 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,v96) as *mut u64;
        }
        if v62 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1009287c8 */ panic!("kuna: unstructured goto to label_1009287c8");
        }
        *v62 = 1;
        v62[1] = 1;
        memcpy(&mut v62[2],v90,v65);
        if v59 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v59 as i64 * 0x18,8);
        }
        v16._8_7_ = v142;
        v16._0_8_ = v32 as [u8; 8];
        v16[0xf] = v143;
        v15._7_9_ = v145;
        v15._0_7_ = v144;
        v45[1] = v62;
        v177 = v71;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB7_9allocator12ArcAllocatorE6upsertCs8hsSsqM5tuH_9delta_app(v13,&mut v42,v16);
        if v13[8] != 0x2 {
          v71 = *(v43._0_8_ as *mut i64);
          *(v43._0_8_ as *mut i64) = v71 + -1;
          LORelease();
          if v71 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(v43);
          }
        }
      }
    }
    else {
// label_1009271fc:
      if v79 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v79 as i64 * 0x18,8);
      }
      if v90 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1009285f4 */ panic!("kuna: unstructured goto to label_1009285f4");
      }
    }
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8hsSsqM5tuH_9delta_app(v16,&mut v30);
    if !(v16._0_8_ != 0) {
      break;
    }
  }
// label_1009282e8:
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextCs8hsSsqM5tuH_9delta_app(v16,&mut v30);
    if !(v16._0_8_ != 0) {
      break;
    }
  }
  v64 = a1[0x13] as *mut i64;
  if a1[0x10] != 0 { // branch-flip
    if v64 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1009285d8 */ panic!("kuna: unstructured goto to label_1009285d8");
    }
    v16._0_8_ = 0;
    v64 = &mut a1[0x10];
  }
  else {
    v16._0_8_ = 1;
    if v64 == core::ptr::null_mut__ {
      v16._0_8_ = 2;
    }
  }
  v45[0]._0_4_ = 0;
  v15._0_8_ = &mut a1[0xf] as [u8; 8];
  v176 = v64 as [u8; 8];
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(v16);
  memcpy(v13,v16,0x120);
  while v170 as u32 != 0 {
    v64 = *(&mut v14[(v170 as u32) as u64 * 0x10] as *mut *mut i64);
    if (*v64 != 1 || (v65 = *(&mut v43[(v170 as u32) as u64 * 0x10 + -8] as *mut u64), *(&mut v64[0x83] as *mut u32) <= v65)) {
      break;
    }
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryuNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v13);
    v21._0_16_ = *(&mut v64[v65 * 0xb + 0x87] as *mut [u8; 16]);
    v17._0_16_ = *(&mut v64[v65 * 0xb + 0x89] as *mut [u8; 16]);
    v161 = SUB167(v21._0_16_,9);
    v160 = SUB161(v21._0_16_,8);
    v34 = SUB168(v21._0_16_,0);
    v165 = SUB167(v17._0_16_,9);
    v164 = SUB161(v17._0_16_,8);
    v163 = SUB167(v17._0_16_,1);
    v162 = SUB161(v17._0_16_,0);
    v45[1] = (v44 + 0x10) as *mut u64;
    v177 = 0;
    v176._0_1_ = 2;
    v71 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v16,&mut v34);
    if (v71 != 0 && ((*((v71 + 0x18) as *mut i64) == v64[v65 * 0xb + 0x87] && (*((v71 + 0x20) as *mut u8) == *(&mut v64[v65 * 0xb + 0x88] as *mut u8))))) {
      if *((v71 + 0x20) as *mut u8) != b'\0' { // branch-flip
        if *((v71 + 0x29) as *mut i64) != *((v64 as i64 + v65 * 0x58 + 0x449) as *mut i64) || *((v71 + 0x21) as *mut i64) != *((v64 as i64 + v65 * 0x58 + 0x441) as *mut i64) {
          /* kuna: unstructured goto to label_100928468 */ panic!("kuna: unstructured goto to label_100928468");
        }
      }
      else if (*((v71 + 0x21) as *mut i64) != *((v64 as i64 + v65 * 0x58 + 0x441) as *mut i64) || *((v71 + 0x29) as *mut i64) != *((v64 as i64 + v65 * 0x58 + 0x449) as *mut i64)) || *((v71 + 0x31) as *mut i32) != *((v64 as i64 + v65 * 0x58 + 0x451) as *mut i32) {
        /* kuna: unstructured goto to label_100928468 */ panic!("kuna: unstructured goto to label_100928468");
      }
    }
    else {
// label_100928468:
      v45[1] = v64[v65 * 0xb + 0x88] as *mut u64;
      v45[0] = v64[v65 * 0xb + 0x87] as *mut u64;
      v21._0_16_ = *(&mut v64[v65 * 0xb + 0x89] as *mut [u8; 16]);
      v179 = SUB164(v21._0_16_,0xc);
      v178 = SUB164(v21._0_16_,8);
      v177 = SUB168(v21._0_16_,0);
      v71 = v64[v65 * 0xb + 0x86];
      if v71 != 0 { // branch-flip
        v94 = v64[v65 * 0xb + 0x85];
        v59 = (v71 * 0x38) as *mut u64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v73 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v59,8);
        if v73 == 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v59);
        }
        v74 = core::ptr::null_mut__;
        v69 = v71;
        loop {
          if v59 == v74 {
            break;
          }
          v4 = (v94 + v74 as i64) as *mut [u8; 16];
          v5 = (v73 + v74 as i64) as *mut [u8; 16];
          v21._0_16_ = *v4;
          v66 = *(v4[1] as *mut u64);
          v75 = *(&mut v4[1][8] as *mut u64);
          v85 = *(v4[2] as *mut u64);
          v99 = *(&mut v4[2][8] as *mut u64);
          *(v5[3] as *mut u64) = *(v4[3] as *mut u64);
          *(v5[1] as *mut u64) = v66;
          *(&mut v5[1][8] as *mut u64) = v75;
          *(v5[2] as *mut u64) = v85;
          *(&mut v5[2][8] as *mut u64) = v99;
          *v5 = v21._0_16_;
          v74 = &mut v74[7];
          v69 -= 1;
          if !(v69 != 0) {
            break;
          }
        }
      }
      else {
        v73 = 8;
      }
      v176 = v73 as [u8; 8];
      v16._0_8_ = v71 as [u8; 8];
      v15._0_8_ = v71 as [u8; 8];
      (**(v64[v65 * 0xb + 0x8b] as *mut *mut *const ()))(&mut v34,&mut v64[v65 * 0xb + 0x8e],v64[v65 * 0xb + 0x8c],v64[v65 * 0xb + 0x8d]);
      v19[8] = v160;
      v19._0_8_ = v34 as u64;
      v19._9_7_ = v161;
      v20._1_7_ = v163;
      v20[0] = v162;
      v20[8] = v164;
      v20._9_7_ = v165;
      v181 = SUB168(v19._0_16_,8);
      v180 = v34;
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB7_9allocator12ArcAllocatorE6upsertCs8hsSsqM5tuH_9delta_app(&mut v34,&mut v44,v16);
      if v34 != 0xffffffffffffffff as *mut u64 {
        if v34 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v161,v160),v34 as i64 * 0x38,8);
        }
        (**((v166 + 0x20) as *mut *mut *const ()))(v169,v167,v168);
      }
    }
  }
// label_100928618:
  v183 = v113;
  v184 = v114;
  v185 = v115;
  v186 = v116;
  v187 = v117;
  v188 = v118;
  v189 = v119;
  v181 = v107 as *mut u64;
  v20._0_8_ = v108;
  v20._8_8_ = v42;
  v182 = v109;
  v28[0] = v110;
  v28[1] = v111;
  v28[2] = v112;
  v28[3] = v44;
  v16._0_8_ = v25 as [u8; 8];
  v176 = v33 as [u8; 8];
  v15._0_8_ = v103 as [u8; 8];
  v45[0] = v104;
  v177 = v41;
  v45[1] = v105;
  v180 = SUB168(v106._0_16_,8);
  v179 = SUB164(v106._0_16_,4);
  v178 = SUB164(v106._0_16_,0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(a0);
  a0[0x16] = v189;
  a0[0x10] = v183;
  a0[0x11] = v184;
  a0[0x12] = v185;
  a0[0x13] = v186;
  a0[0x14] = v187;
  a0[0x15] = v188;
  a0[8] = v181 as u64;
  a0[9] = v20._0_8_;
  a0[10] = v20._8_8_;
  a0[0xb] = v182;
  a0[0xc] = v28[0];
  a0[0xd] = v28[1];
  a0[0xe] = v28[2];
  a0[0xf] = v28[3];
  *a0 = v16._0_8_ as u64;
  a0[1] = v176 as u64;
  a0[2] = v15._0_8_ as u64;
  a0[3] = v45[0] as u64;
  a0[4] = v45[1] as u64;
  a0[5] = v177;
  a0[6] = CONCAT44(v179,v178);
  a0[7] = v180 as u64;
  return core::ptr::null_mut__;
}
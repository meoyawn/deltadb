// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1016510ac; symbol: __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22apply_merge_at_versionB17_B17_B17_ECsaMBZRxWanwt_11local_turns

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22apply_merge_at_versionB17_B17_B17_ECsaMBZRxWanwt_11local_turns(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut (), mut a3: i64, mut a4: i64, mut a5: i64, mut a6: u32) -> *mut u8
{
  let mut v1: u64; // stack - 0xb70 | stack - 0xc8 | x11 | x19 | x20 | x23 | x24 | x9
  let mut v2: u32; // stack - 0x16f | w0 | w12
  let mut v3: u32; // stack - 0x5ff | w1 | w13
  let mut v4: u8; // w20
  let mut v5: u8; // w8
  let mut v6: u8; // w10 | w12 | w13 | w9
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x618 | stack - 0x750 | stack - 0x788 | stack - 0x790
  let mut v8: [u64; 2]; // d0 | q0 | stack - 0x60f | stack - 0x610 | stack - 0x618 | stack - 0x7e8 | stack - 0x7f0
  let mut v9: [u64; 2]; // d0 | q0 | stack - 0x60f | stack - 0x610 | stack - 0x618 | stack - 0x7b8 | stack - 0x7c0
  let mut v10: [u8; 16]; // q1 | stack - 0x5fc | stack - 0x600 | stack - 0x607 | stack - 0x608 | stack - 0x7e0
  let mut v11: [u8; 16]; // q1 | stack - 0x5fc | stack - 0x600 | stack - 0x607 | stack - 0x608 | stack - 0x7b0
  let mut v12: [u8; 16]; // q1 | stack - 0x5fc | stack - 0x600 | stack - 0x607 | stack - 0x608 | stack - 0x740 | stack - 0x780
  let mut v13: [u8; 16]; // q1 | stack - 0x2e0 | stack - 0x5fc | stack - 0x600 | stack - 0x6b0
  let mut v14: [u8; 16]; // q0 | stack - 0x5ec | stack - 0x5f0 | stack - 0x7d0
  let mut v15: [u8; 16]; // q0 | stack - 0x5ec | stack - 0x5f0 | stack - 0x7a0
  let mut v16: [u8; 16]; // q0 | q2 | stack - 0x5ec | stack - 0x5f0 | stack - 0x730 | stack - 0x770
  let mut v17: [u8; 16]; // q0 | stack - 0x2d0 | stack - 0x5ec | stack - 0x5f0 | stack - 0x6a0
  let mut v18: [u8; 16]; // q0 | stack - 0x5e8 | stack - 0x5ec | stack - 0x5f0 | stack - 0x810 | stack - 0xe8 | stack - 0xf0 | x1
  let mut v19: [u8; 16]; // q1 | stack - 0x16c | stack - 0x170 | stack - 0x240 | stack - 0x2d8
  let mut v20: [u8; 16]; // d1 | q1 | stack - 0x16c | stack - 0x170 | stack - 0x177 | stack - 0x178 | stack - 0x210
  let mut v21: [u8; 16]; // q0 | q1 | stack - 0x178 | stack - 0x180 | stack - 0x610 | stack - 0x620 | stack - 0xd8
  let mut v22: [u8; 16]; // q1 | stack - 0x1d8
  let mut v23: [u8; 16]; // stack - 0x2e8
  let mut v24: [u8; 16]; // stack - 0x1e8
  let mut v25: u64; // stack - 0x188 | stack - 0x1e0 | stack - 0xe8 | x0 | x23 | x24 | x25 | x26
  let mut v26: [u8; 280]; // stack - 0xb50
  let mut v27: [u8; 16]; // d0 | q0 | stack - 0x190 | stack - 0x220 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x618 | stack - 0x6b8 | stack - 0x6c0 | x1 | x23 | x24 | x25 | x27 | x8
  let mut v28: i64; // stack - 0x610 | stack - 0x828 | x8 | x9
  let mut v29: u64; // stack - 0xb70 | stack - 0xc8 | x11 | x19 | x20 | x9
  let mut v30: [u8; 16]; // q0 | stack - 0x810 | stack - 0xf0 | x0 | x1 | x19 | x24 | x8
  let mut v31: [u8; 16]; // q0 | stack - 0x150 | stack - 0x158 | stack - 0x1f0 | stack - 0x620 | stack - 0x98 | x0 | x19 | x24 | x8
  let mut v32: [u8; 16]; // d0 | q0 | stack - 0x188 | stack - 0x190 | stack - 0x250 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x860 | stack - 0x868 | stack - 0xe8 | w8 | x0 | x19 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v33: [u8; 16]; // d0 | q0 | stack - 0x190 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x2f0 | stack - 0x600 | stack - 0x610 | stack - 0x618 | stack - 0x620 | stack - 0x6c0 | stack - 0x790 | stack - 0x820 | stack - 0x828 | stack - 0xf0 | w8 | x0 | x1 | x20 | x22 | x26 | x8 | x9
  let mut v34: u8; // stack - 0x178 | stack - 0x608
  let mut v35: u32; // stack - 0x5f0
  let mut v36: [u8; 280]; // stack - 0x508
  let mut v37: [u8; 184]; // stack - 0x3f0
  let mut v38: [i64; 9]; // stack - 0x338 | x8
  let mut v39: [u8; 184]; // stack - 0x920
  let mut v40: i64; // d1 | q0 | stack - 0x120 | stack - 0x1b8 | stack - 0x280 | x8
  let mut v41: i64; // stack - 0x190 | stack - 0x688 | x8
  let mut v42: u64; // d0 | stack - 0x650 | stack - 0x98
  let mut v43: i64; // stack - 0x620 | stack - 0x758 | x8
  let mut v44: u64; // d0 | stack - 0x188 | stack - 0x250 | stack - 0x2e8
  let mut v45: [u8; 280]; // stack - 0xa38
  let mut v46: i64; // d0 | stack - 0x190 | stack - 0x868 | x8
  let mut v47: u64; // d0 | stack - 0x618 | stack - 0x790
  let mut v48: u64; // d0 | stack - 0x2f0 | stack - 0x618 | stack - 0x6c0
  let mut v49: u64; // d0 | stack - 0x188 | stack - 0x220 | stack - 0x2e8
  let mut v50: bool; // tmpzr | w8 | zr
  let mut v51: u8; // stack - 0xb8c | tmpzr | w26 | w8 | w9 | zr
  let mut v52: *mut u8; // stack - 0x2e0 | stack - 0xb68 | x0 | x10 | x20 | x21 | x25 | x26 | x28
  let mut v53: *mut u64; // stack - 0x5e0 | stack - 0x5f8 | x0 | x19 | x20 | x27 | x8
  let mut v54: *mut [u8; 16]; // x0 | x23 | x8
  let mut v55: *mut (); // x0
  let mut v56: u64; // stack - 0x190 | stack - 0x2f0 | stack - 0xe0 | x0 | x19 | x24 | x26
  let mut v57: u64; // stack - 0x190 | stack - 0x1f0 | stack - 0x2f0 | stack - 0x620 | stack - 0xf0 | x0 | x1 | x19 | x2 | x22 | x23 | x8
  let mut v58: *mut u64; // x0
  let mut v59: i64; // stack - 0x188 | stack - 0x190 | stack - 0x1e0 | stack - 0x60f | stack - 0x610 | stack - 0xb98 | stack - 0xe8 | x0 | x1 | x15 | x19 | x20 | x24 | x25 | x8
  let mut v60: *mut u8; // stack - 0x2e0 | stack - 0x618 | stack - 0x620 | stack - 0xb80 | x0 | x28 | x8
  let mut v61: *mut u8; // x8
  let mut v62: i64; // x1 | x27 | x8
  let mut v63: *mut u64; // x20 | x8
  let mut v64: u64; // stack - 0xb78 | x19 | x20 | x23 | x24 | x8
  let mut v65: *mut i64; // x8
  let mut v66: u64; // stack - 0x607 | x1 | x17 | x27 | x9
  let mut v67: *mut u64; // d0 | stack - 0x2d0 | stack - 0xb68 | x19 | x20 | x21 | x25 | x27 | x9
  let mut v68: u64; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x620 | stack - 0xb70 | stack - 0xc8 | x11 | x19 | x20 | x23 | x24 | x25 | x9
  let mut v69: *mut u8; // stack - 0xb68 | x10 | x20
  let mut v70: *mut u8; // x10
  let mut v71: u64; // x10
  let mut v72: *mut i32; // x11
  let mut v73: *mut u8; // x11 | x13
  let mut v74: i64; // x11
  let mut v75: i64; // stack - 0x17f | stack - 0x190 | stack - 0x1e0 | stack - 0x2d8 | stack - 0x608 | stack - 0x620 | stack - 0x820 | stack - 0xb60 | stack - 0xb88 | stack - 0xba8 | tmp_ldxn | x0 | x1 | x10 | x14 | x19 | x20 | x21 | x22 | x23 | x25 | x3 | x4 | x5 | x8
  let mut v76: u64; // stack - 0x1e0 | stack - 0xb78 | stack - 0xc8 | x19 | x23 | x24
  let mut v77: *mut u64; // x19 | x20 | x21 | x8
  let mut v78: i64; // stack - 0x188 | stack - 0x1e0 | stack - 0x618 | stack - 0xb60 | stack - 0xb88 | stack - 0xba8 | tmp_ldxn | x0 | x19 | x20 | x21 | x22 | x23 | x25 | x3 | x4 | x5 | x8
  let mut v79: *mut u64; // d0 | stack - 0x2d0 | stack - 0xb68 | x19 | x20 | x21 | x25 | x27
  let mut v80: *mut u64; // d0 | stack - 0x2d0 | stack - 0xb68 | x19 | x20 | x21 | x25 | x27
  let mut v81: i64; // stack - 0x177 | stack - 0x188 | stack - 0xb78 | tmp_ldxn | x11 | x15 | x16 | x21 | x22 | x24 | x25 | x27 | x8
  let mut v82: u64; // x2 | x25
  let mut v83: *mut u8; // stack - 0x2e0 | stack - 0x818 | stack - 0xb80 | x0 | x10 | x19 | x20 | x26 | x28
  let mut v84: *mut u8; // stack - 0x1e8 | stack - 0x1f0 | stack - 0x2e0 | stack - 0x618 | stack - 0x620 | stack - 0xb68 | stack - 0xb80 | x0 | x10 | x20 | x21 | x26 | x28
  let mut v85: u64; // stack - 0xb80 | x10 | x23 | x24 | x26 | x8 | x9
  let mut v86: *mut u64; // d0 | stack - 0x180 | stack - 0x2d0 | stack - 0x5e0 | stack - 0xb68 | x19 | x20 | x21 | x25 | x27
  let mut v87: [u8; 16]; // d0 | q0
  let mut v88: *mut u64; // q0 | stack - 0x2c8 | stack - 0xb68 | x20 | x21 | x25
  let mut v89: u64; // q0 | stack - 0x188 | stack - 0x860
  let mut v90: u64; // d1 | stack - 0x180 | stack - 0x858
  let mut v91: u64; // q1 | stack - 0x178 | stack - 0x850
  let mut v92: u64; // stack - 0x170 | stack - 0x848 | x8
  let mut v93: i64; // stack - 0x618 | stack - 0x620 | stack - 0x820 | x19 | x8
  let mut v94: *mut u8; // stack - 0x610 | stack - 0x818 | x10 | x20 | x26 | x8
  let mut v95: *mut u64; // stack - 0x5e0 | stack - 0x800 | stack - 0xe0 | x8
  let mut v96: u64; // q0 | stack - 0x788
  let mut v97: [u8; 16]; // q1 | stack - 0x740 | stack - 0x780
  let mut v98: [u8; 16]; // q0 | q2 | stack - 0x730 | stack - 0x770
  let mut v99: i64; // d0 | stack - 0x5e8 | stack - 0x720
  let mut v100: *mut u64; // q0 | stack - 0x5e0 | stack - 0x718
  let mut v101: u64; // d0 | stack - 0x5d8 | stack - 0x710
  let mut v102: u64; // q0 | stack - 0x5d0 | stack - 0x708
  let mut v103: u64; // d0 | stack - 0x5c8 | stack - 0x700
  let mut v104: u64; // q0 | stack - 0x5c0 | stack - 0x6f8
  let mut v105: u64; // d0 | stack - 0x5b8 | stack - 0x6f0
  let mut v106: u64; // q0 | stack - 0x5b0 | stack - 0x6e8
  let mut v107: u64; // d0 | stack - 0x5a8 | stack - 0x6e0
  let mut v108: u64; // q0 | stack - 0x5a0 | stack - 0x6d8
  let mut v109: u64; // d0 | stack - 0x598 | stack - 0x6d0
  let mut v110: u64; // q0 | stack - 0x590 | stack - 0x6c8
  let mut v111: u64; // q0 | stack - 0x2e8 | stack - 0x6b8
  let mut v112: i64; // stack - 0x188 | stack - 0x680 | x19
  let mut v113: u64; // d0 | stack - 0x678 | stack - 0xc0
  let mut v114: u64; // q0 | stack - 0x670 | stack - 0xb8
  let mut v115: u64; // d1 | stack - 0x668 | stack - 0xb0
  let mut v116: *mut u64; // q1 | stack - 0x168 | stack - 0x660 | stack - 0xa8
  let mut v117: u64; // stack - 0x160 | stack - 0x658 | stack - 0xa0 | x8 | x9
  let mut v118: u64; // q0 | stack - 0x648 | stack - 0x90
  let mut v119: u64; // d1 | stack - 0x1e0 | stack - 0x640 | stack - 0x88
  let mut v120: u64; // q1 | stack - 0x1d8 | stack - 0x638 | stack - 0x80
  let mut v121: u64; // stack - 0x1d0 | stack - 0x630 | stack - 0x78 | x8 | x9
  let mut v122: u8; // stack - 0x180 | stack - 0x610
  let mut v123: [u8; 7]; // stack - 0x17f | stack - 0x60f
  let mut v124: [u8; 7]; // stack - 0x177 | stack - 0x607
  let mut v125: u32; // stack - 0x170 | stack - 0x600
  let mut v126: u32; // stack - 0x16c | stack - 0x5fc
  let mut v127: *mut u64; // stack - 0x168 | stack - 0x5f8 | x19 | x27 | x8
  let mut v128: u32; // stack - 0x5ec
  let mut v129: i64; // d0 | stack - 0x5e8 | stack - 0xe8 | x1 | x8
  let mut v130: *mut u64; // q0 | stack - 0x5e0 | stack - 0x800 | stack - 0xe0 | x20 | x27 | x8
  let mut v131: u64; // d0 | stack - 0x5d8
  let mut v132: u64; // q0 | stack - 0x5d0
  let mut v133: u64; // d0 | stack - 0x5c8
  let mut v134: u64; // q0 | stack - 0x5c0
  let mut v135: u64; // d0 | stack - 0x5b8
  let mut v136: u64; // q0 | stack - 0x5b0
  let mut v137: u64; // d0 | stack - 0x5a8
  let mut v138: u64; // q0 | stack - 0x5a0
  let mut v139: u64; // d0 | stack - 0x598
  let mut v140: u64; // q0 | stack - 0x590
  let mut v141: *mut u8; // q0 | stack - 0x218 | stack - 0x248 | stack - 0x2e0 | x19 | x28
  let mut v142: i64; // d1 | stack - 0x210 | stack - 0x2d8 | x8
  let mut v143: *mut u64; // d0 | stack - 0x170 | stack - 0x2d0 | stack - 0x5f8 | x21
  let mut v144: *mut u64; // q0 | stack - 0x168 | stack - 0x2c8 | x20
  let mut v145: u64; // d1 | q0 | stack - 0x160 | stack - 0x1f8 | stack - 0x2c0
  let mut v146: [u8; 16]; // d0 | q0 | q1 | stack - 0x150 | stack - 0x158 | stack - 0x1f0 | stack - 0x2b0 | stack - 0x2b8
  let mut v147: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x140 | stack - 0x148 | stack - 0x1e0 | stack - 0x2a0 | stack - 0x2a8 | x8
  let mut v148: u64; // d0 | d1 | q1 | stack - 0x138 | stack - 0x1d0 | stack - 0x298
  let mut v149: u64; // d0 | q0 | q1 | stack - 0x130 | stack - 0x1c8 | stack - 0x290
  let mut v150: u64; // d0 | q0 | stack - 0x128 | stack - 0x1c0 | stack - 0x288
  let mut v151: u64; // d0 | q1 | stack - 0x118 | stack - 0x1b0 | stack - 0x278
  let mut v152: u64; // d0 | q0 | stack - 0x110 | stack - 0x1a8 | stack - 0x270
  let mut v153: [u8; 16]; // d0 | q0 | q2 | stack - 0x100 | stack - 0x108 | stack - 0x198 | stack - 0x1a0 | stack - 0x260 | stack - 0x268 | x8
  let mut v154: *mut u8; // q0 | stack - 0x248 | stack - 0x2e0
  let mut v155: *mut u8; // q0 | stack - 0x218
  let mut v156: [u8; 16]; // d0 | q0 | stack - 0x160 | stack - 0x200
  let mut v157: [u8; 16]; // d1 | q1 | stack - 0x140 | stack - 0x148 | stack - 0x1e0 | stack - 0x1f0 | stack - 0x607 | stack - 0x608 | stack - 0x60f | stack - 0x610 | stack - 0x620 | stack - 0x80 | stack - 0x88 | stack - 0xb70 | stack - 0xc8 | x11 | x19 | x20 | x22 | x26 | x8 | x9
  let mut v158: u64; // d0 | d1 | stack - 0x138 | stack - 0x1d0 | stack - 0x78 | x8 | x9
  let mut v159: u64; // q0 | q1 | stack - 0x130 | stack - 0x1c8
  let mut v160: u64; // d0 | d1 | stack - 0x128 | stack - 0x1c0
  let mut v161: i64; // q0 | q1 | stack - 0x120 | stack - 0x1b8 | stack - 0x280 | x8
  let mut v162: u64; // d0 | stack - 0x118 | stack - 0x1b0
  let mut v163: u64; // q0 | stack - 0x110 | stack - 0x1a8
  let mut v164: u64; // d1 | stack - 0x108 | stack - 0x1a0
  let mut v165: u64; // q1 | stack - 0x100 | stack - 0x198
  let mut v166: u8; // stack - 0x180
  let mut v167: [u8; 7]; // stack - 0x17f
  let mut v168: u8; // stack - 0x178
  let mut v169: [u8; 7]; // stack - 0x177
  let mut v170: u32; // stack - 0x170
  let mut v171: u32; // stack - 0x16c
  let mut v172: *mut u64; // q0 | q1 | stack - 0x168 | stack - 0x2c8 | stack - 0xa8 | x8 | x9
  let mut v173: u64; // d1 | stack - 0x160 | stack - 0x2c0 | stack - 0xa0 | x8 | x9
  let mut v174: u64; // d0 | q1 | stack - 0x158 | stack - 0x2b8
  let mut v175: u64; // d0 | q0 | stack - 0x150 | stack - 0x2b0
  let mut v176: u64; // d0 | q0 | stack - 0x148 | stack - 0x2a8
  let mut v177: u64; // d1 | q0 | stack - 0x140 | stack - 0x2a0
  let mut v178: u64; // d0 | q1 | stack - 0x138 | stack - 0x298
  let mut v179: u64; // d0 | q0 | stack - 0x130 | stack - 0x290
  let mut v180: u64; // d0 | d1 | q0 | stack - 0x128 | stack - 0x288
  let mut v181: i64; // d1 | q0 | q1 | stack - 0x120 | stack - 0x280
  let mut v182: u64; // d0 | q1 | stack - 0x118 | stack - 0x278
  let mut v183: u64; // d0 | q0 | stack - 0x110 | stack - 0x270
  let mut v184: u64; // d0 | d1 | q0 | stack - 0x108 | stack - 0x268
  let mut v185: u64; // q0 | q1 | stack - 0x100 | stack - 0x260 | x8
  let mut v186: [u8; 16]; // q1 | stack - 0xe0 | x2 | x21 | x26
  let mut v187: u64; // d0 | stack - 0x678 | stack - 0xc0
  let mut v188: u64; // q0 | stack - 0x670 | stack - 0xb8
  let mut v189: u64; // d1 | stack - 0x668 | stack - 0xb0
  let mut v190: *mut u64; // q1 | stack - 0x168 | stack - 0xa8
  let mut v191: u64; // stack - 0x160 | stack - 0xa0 | x8 | x9
  let mut v192: [u8; 16]; // d0 | q0 | stack - 0x1f0 | stack - 0x620 | stack - 0x98
  let mut v193: u64; // d1 | stack - 0x1e0 | stack - 0x88
  let mut v194: u64; // q1 | stack - 0x1d8 | stack - 0x80
  let mut v195: u64; // stack - 0x1d0 | stack - 0x78 | x8 | x9
  
  v51 = a6 == 0x18;
  if 0x19 <= a6 {
    v51 = 0x2;
  }
  __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsaMBZRxWanwt_11local_turns(v26,a0);
  v75 = 8;
  v28 = 0;
  v93 = 8;
  v94 = core::ptr::null_mut__;
  if *((a2 as i64 + 0x28) as *mut i64) != 0 { // branch-flip
    v83 = core::ptr::null_mut__;
    v78 = *((a2 as i64 + 0x28) as *mut i64) << 5;
    v77 = (*((a2 as i64 + 0x20) as *mut i64) + 0x10) as *mut u64;
    v75 = 8;
    loop {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE36aliases_between_equal_visible_rangesB1q_B1q_ECsaMBZRxWanwt_11local_turns(v27,a5,*v77,v77[1],a4,v77[-2],v77[-1]);
      v52 = v141;
      v57 = v27._0_8_;
      v86 = v27._8_8_ as *mut u64;
      if v27._0_8_ == -1 {
        /* kuna: unstructured goto to label_101651d54 */ panic!("kuna: unstructured goto to label_101651d54");
      }
      if v141 <= ((v28 - v83 as i64) as *mut u8) { // branch-flip
        if v141 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10165118c */ panic!("kuna: unstructured goto to label_10165118c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(&mut v28,v83,v141,8,0x78);
        v75 = v93;
        v83 = v94;
// label_10165118c:
        memcpy((v75 + v83 as i64 * 0x78) as *mut (),v86,v52 as i64 * 0x78);
      }
      v83 = &mut v83[v52 as i64];
      v94 = v83;
      if v57 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v57 * 0x78,8);
      }
      v77 = &mut v77[4];
      v78 -= 0x20;
      if !(v78 != 0) {
        break;
      }
    }
  }
  else {
    v83 = core::ptr::null_mut__;
  }
  if *((a2 as i64 + 0x58) as *mut u8) != b'\0' { // branch-flip
    if *((a2 as i64 + 0x58) as *mut u8) == 0x2 {
      if __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE21identity_join_appliesB17_B17_B17_ECsaMBZRxWanwt_11local_turns(a2,v26,a4,a5) == 0 {
        /* kuna: unstructured goto to label_101651314 */ panic!("kuna: unstructured goto to label_101651314");
      }
      if v83 != core::ptr::null_mut__ {
        v78 = v83 as i64 * 0x78;
        v72 = (v75 + 0x39) as *mut i32;
        loop {
          if *((v72 as i64 + 0x37) as *mut u8) == 0x1 {
            v75 = *(&mut v72[-4] as *mut i64);
            v81 = *(&mut v72[-2] as *mut i64);
            v2 = *v72;
            v171._1_3_ = ((*((v72 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
            v171._0_1_ = (v2 >> 0x18) as u8;
            v170._0_1_ = ((v81 as u64) >> 0x38) as u8;
            v170 = CONCAT31(v2 as [u8; 3],v170 as u8);
            v169 = v81 as [u8; 7];
            v168 = ((v75 as u64) >> 0x38) as u8;
            v167 = v75 as [u8; 7];
            v59 = *(&mut v72[6] as *mut i64);
            v66 = *(&mut v72[8] as *mut i64);
            v3 = v72[10];
            v126._1_3_ = ((*((v72 as i64 + 0x2b) as *mut u32) as u32) >> 8) as [u8; 3];
            v126._0_1_ = (v3 >> 0x18) as u8;
            v125._0_1_ = (v66 >> 0x38) as u8;
            v125 = CONCAT31(v3 as [u8; 3],v125 as u8);
            v124 = v66 as [u8; 7];
            v34 = ((v59 as u64) >> 0x38) as u8;
            v123 = v59 as [u8; 7];
            if ((*((v72 as i64 + 7) as *mut u8) != *((v72 as i64 + 0x2f) as *mut u8) || (*((v72 as i64 + -0x19) as *mut i64) != *((v72 as i64 + 0xf) as *mut i64))) || ((*((v72 as i64 + 0x17) as *mut u8) ^ *((v72 as i64 + -0x11) as *mut u8)) & 1 != 0)) {
              /* kuna: unstructured goto to label_101651314 */ panic!("kuna: unstructured goto to label_101651314");
            }
            if *((v72 as i64 + -0x11) as *mut u8) & 1 != 0 { // branch-flip
              v50 = v75 == v59 && v81 == v66;
            }
            else {
              v50 = 0;
              if v75 == v59 && v81 == v66 {
                v50 = v2 == v3;
              }
            }
            if (*((v72 as i64 + -0x39) as *mut i64) != *((v72 as i64 + -0x31) as *mut i64) || (!v50)) {
              /* kuna: unstructured goto to label_101651314 */ panic!("kuna: unstructured goto to label_101651314");
            }
          }
          v72 = &mut v72[0x1e];
          v78 -= 0x78;
          if !(v78 != 0) {
            break;
          }
        }
      }
    }
    v23._8_8_ = 0;
    v23._0_8_ = v27._8_8_;
    v27._0_16_ = v23._0_16_ << 0x40;
    v33._8_8_ = *((a2 as i64 + 8) as *mut i64) + *((a2 as i64 + 0x10) as *mut i64) * 0x38;
    v33._0_8_ = *((a2 as i64 + 8) as *mut i64);
    v123 = ((v27 as u64) >> 8) as [u8; 7];
    v122 = SUB81(v27,0);
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBV_EEINtB2_12SpecFromIterBU_INtNtNtB12_4iter8adapters12GenericShuntINtNtB28_3map3MapINtNtNtB12_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history21WorktreeTextMergeHunkENCINvMsf_NtB3u_13worktree_textINtB4v_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20apply_incoming_hunksB5f_B5f_E0EINtNtB12_6result6ResultNtNtB12_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterCsaMBZRxWanwt_11local_turns(v32,v33);
    v57 = v32._0_8_;
    v25 = v32._8_8_;
    if v27._0_8_ as *mut u8 == core::ptr::null_mut__ {
      v52 = v32._8_8_ as *mut u8;
      if v32._0_8_ != -1 {
        v56 = CONCAT71(v167,v166);
        __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsaMBZRxWanwt_11local_turns(v33,v26);
        v32._0_16_ = *a1;
        v21._0_16_ = a1[1];
        v169 = SUB167(v21._0_16_,9);
        v168 = SUB161(v21._0_16_,8);
        v167 = SUB167(v21._0_16_,1);
        v166 = SUB161(v21._0_16_,0);
        __RINvMs7_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24join_incoming_selectionsB1q_B1q_ECsaMBZRxWanwt_11local_turns(v26,a4,a5,v32,v25,v56);
        v30._0_16_ = *a1;
        v186._0_16_ = a1[1];
        __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1n_ECsaMBZRxWanwt_11local_turns(v32,v30,v33,v26,v33,a5,v51 == b'\0');
        v154 = CONCAT71(v167,v166) as *mut u8;
        v75 = CONCAT71(v169,v168);
        v19._8_4_ = v170;
        v19._0_8_ = v75;
        v19._12_4_ = v171;
        v44 = v32._8_8_;
        if v32._0_8_ != -1 { // branch-flip
          v148 = v178;
          v149 = v179;
          v150 = v180;
          v40 = v181;
          v151 = v182;
          v152 = v183;
          v153._8_8_ = v185;
          v153._0_8_ = v184;
          v146._8_8_ = v175;
          v146._0_8_ = v174;
          v147._8_8_ = v177;
          v147._0_8_ = v176;
          v143 = SUB168(v19._0_16_,8);
          v145 = v173;
          v144 = v172;
          v27._0_16_ = v32._0_16_;
          v141 = v154; // branch-flip
          v142 = v75;
          if v51 != b'\0' {
// label_101651bc0:
            v179 = v149;
            v180 = v150;
            v181 = v40;
            v182 = v151;
            v183 = v152;
            v184 = v153._0_8_;
            v185 = v153._8_8_;
            v171 = ((v143 as u64) >> 0x20) as u32;
            v170 = SUB84(v143,0);
            v172 = v144;
            v173 = v145;
            v174 = v146._0_8_;
            v175 = v146._8_8_;
            v176 = v147._0_8_;
            v177 = v147._8_8_;
            v178 = v148;
            v32._0_16_ = v27._0_16_;
            v169 = ((v142 as u64) >> 8) as [u8; 7];
            v168 = v142 as u8;
            v167 = ((v141 as u64) >> 8) as [u8; 7];
            v166 = SUB81(v141,0);
            v52 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planCsaMBZRxWanwt_11local_turns(v26,a1,v32) as *mut u8;
          }
          else {
            v52 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECsaMBZRxWanwt_11local_turns(v39,a5 + 0x230) as *mut u8;
            v83 = v141;
            if v52 == core::ptr::null_mut__ {
              if v40 != 0 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(&mut v40);
              }
              v40 = 0;
              v75 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23validate_splice_backingCsaMBZRxWanwt_11local_turns(v39,v27._8_8_,v141);
              v32._0_8_ = v75;
              if v75 == 0 {
                /* kuna: unstructured goto to label_101651bc0 */ panic!("kuna: unstructured goto to label_101651bc0");
              }
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v32);
              v30._0_16_ = *a1;
              v186._0_16_ = a1[1];
              __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1n_ECsaMBZRxWanwt_11local_turns(v32,v30,v33,v26,v33,a5,0);
              v56 = v32._0_8_;
              v155 = CONCAT71(v167,v166) as *mut u8;
              v20._1_7_ = v169;
              v20[0] = v168;
              v20._8_4_ = v170;
              v20._12_4_ = v171;
              v49 = v32._8_8_;
              v156._8_8_ = v173;
              v156._0_8_ = v172 as u64;
              if v32._0_8_ != -1 {
                v158 = v178;
                v159 = v179;
                v160 = v180;
                v161 = v181;
                v162 = v182;
                v163 = v183;
                v164 = v184;
                v165 = v185;
                v31._8_8_ = v175;
                v31._0_8_ = v174;
                v157._8_8_ = v177;
                v157._0_8_ = v176;
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(v27);
                if v27._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27._8_8_,v27._0_8_ * 0x38,8);
                }
                if v142 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v142 * 0x38,8);
                }
                (**((v147._8_8_ + 0x20) as *mut *mut *const ()))(v150,v148,v149);
                if v40 != 0 {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(&mut v40);
                }
                v141 = v155;
                v142 = v20._0_8_;
                v143 = v20._8_8_ as *mut u64;
                v144 = v156._0_8_ as *mut u64;
                v145 = v156._8_8_;
                v150 = v160;
                v40 = v161;
                v153._8_8_ = v165;
                v153._0_8_ = v164;
                v151 = v162;
                v152 = v163;
                v148 = v158;
                v149 = v159;
                v146._0_16_ = v31._0_16_;
                v27._8_8_ = v49;
                v27._0_8_ = v56;
                v147._0_16_ = v157._0_16_;
                if v161 != 0 {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(&mut v40);
                }
                v40 = 0;
                __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsaMBZRxWanwt_11local_turns(v30,v27);
                v179 = v149;
                v180 = v150;
                v181 = v40;
                v182 = v151;
                v183 = v152;
                v184 = v153._0_8_;
                v185 = v153._8_8_;
                v171 = ((v143 as u64) >> 0x20) as u32;
                v170 = SUB84(v143,0);
                v172 = v144;
                v173 = v145;
                v174 = v146._0_8_;
                v175 = v146._8_8_;
                v176 = v147._0_8_;
                v177 = v147._8_8_;
                v178 = v148;
                v32._0_16_ = v27._0_16_;
                v169 = ((v142 as u64) >> 8) as [u8; 7];
                v168 = v142 as u8;
                v167 = ((v141 as u64) >> 8) as [u8; 7];
                v166 = SUB81(v141,0);
                v52 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planCsaMBZRxWanwt_11local_turns(v26,a1,v32) as *mut u8;
                if v52 == core::ptr::null_mut__ {
                  v56 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23validate_splice_backingCsaMBZRxWanwt_11local_turns(v39,v30._8_8_,v186._0_8_);
                  __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage3new(v32,a1,4);
                  v52 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtB5_5ErrorEINtB5_7ContextuB1b_E7contextNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageECsaMBZRxWanwt_11local_turns(v56,v32) as *mut u8;
                }
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(v30);
                if v30._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30._8_8_,v30._0_8_ * 0x38,8);
                }
                /* kuna: unstructured goto to label_101651c24 */ panic!("kuna: unstructured goto to label_101651c24");
              }
              v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCsaMBZRxWanwt_11local_turns(&mut v49) as *mut u8;
              v83 = v141;
            }
            v141 = v83;
            if v83 != core::ptr::null_mut__ {
              v77 = (v27._8_8_ + 0x28) as *mut u64;
              loop {
                if v77[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v77,v77[-1] << 6,8);
                }
                v77 = &mut v77[7];
                v83 = &mut v83[-1];
                if !(v83 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            if v27._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27._8_8_,v27._0_8_ * 0x38,8);
            }
            if v142 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v142 * 0x38,8);
            }
            (**((v147._8_8_ + 0x20) as *mut *mut *const ()))(v150,v148,v149);
            if v40 != 0 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(&mut v40);
            }
          }
        }
        else {
          v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCsaMBZRxWanwt_11local_turns(&mut v44) as *mut u8;
        }
// label_101651c24:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v33);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v36);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v37);
        if v38[0] != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v38);
        }
        if v57 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v57 << 5,8);
        }
      }
      if v52 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101652910 */ panic!("kuna: unstructured goto to label_101652910");
      }
// label_101651a54:
      v33._8_8_ = v93;
      v33._0_8_ = v28;
      v123 = ((v94 as u64) >> 8) as [u8; 7];
      v122 = SUB81(v94,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEECsaMBZRxWanwt_11local_turns(v26,v33);
// label_101651a74:
      memcpy(v33,v26,0x328);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(a0);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x118);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x230);
      if *((a0 as i64 + 0x2e8) as *mut i64) != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x2e8);
      }
      memcpy(a0,v33,0x328);
      return core::ptr::null_mut__;
    }
    v52 = v27._0_8_ as *mut u8;
    if v32._0_8_ == 0 {
      /* kuna: unstructured goto to label_101652910 */ panic!("kuna: unstructured goto to label_101652910");
    }
    v59 = v32._0_8_ << 5;
    v84 = v32._8_8_ as *mut u8;
  }
  else {
// label_101651314:
    v75 = *((a2 as i64 + 0x10) as *mut i64);
    if v75 == 0 {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesB1q_ECsaMBZRxWanwt_11local_turns(v26,a5);
      /* kuna: unstructured goto to label_101651a54 */ panic!("kuna: unstructured goto to label_101651a54");
    }
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30join_distinct_merge_insertionsB1q_ECsaMBZRxWanwt_11local_turns(v26,a5);
    v83 = *((a2 as i64 + 8) as *mut *mut u8);
    v76 = v75 << 5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v76,8);
    if v78 == 0 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v76); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v33._8_8_ = v78;
    v33._0_8_ = v75;
    v124 = 0;
    v34 = 0;
    v123 = 0;
    v122 = 0;
    v126 = 0;
    v125 = 8;
    v127 = core::ptr::null_mut__;
    v78 = 0x48;
    v128 = 0;
    v35 = 0;
    v129 = 8;
    v130 = core::ptr::null_mut__;
    v29 = 0;
    v52 = v83;
    v84 = v83;
    loop {
      v1 = v29;
      v30._0_16_ = ZEXT816(8) << 0x40;
      v21._8_8_ = 0;
      v21._0_8_ = v186._8_8_;
      v186._0_16_ = v21._0_16_ << 0x40;
      v69 = &mut v52[0x38];
      v31._0_16_ = ZEXT816(8) << 0x40;
      v22._8_8_ = 0;
      v22._0_8_ = v157._8_8_;
      v157._0_16_ = v22._0_16_ << 0x40;
      if *v52 == 0x1 {
        __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(0,&mut v29,v30);
        v64 = *(&mut v84[8] as *mut u64);
        v85 = *(&mut v84[0x10] as *mut u64);
        v52 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECsaMBZRxWanwt_11local_turns(a4,1,v64,v85,a1,&mut v29,v30,v31) as *mut u8;
        if v52 == core::ptr::null_mut__ {
          if v84[1] & 1 != 0 {
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(4,&mut v29,v30);
          }
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(1,&mut v29,v30);
          v52 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECsaMBZRxWanwt_11local_turns(a3,0,*(&mut v84[0x18] as *mut u64),*(&mut v84[0x20] as *mut u64),a1,&mut v29,v30,v31) as *mut u8;
          if v52 == core::ptr::null_mut__ {
            if v84[2] & 1 != 0 {
              __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(4,&mut v29,v30);
            }
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(2,&mut v29,v30);
            v52 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECsaMBZRxWanwt_11local_turns(a5,2,*(&mut v84[0x28] as *mut u64),*(&mut v84[0x30] as *mut u64),a1,&mut v29,v30,v31) as *mut u8;
            if v52 == core::ptr::null_mut__ {
              if v84[3] & 1 != 0 {
                __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(4,&mut v29,v30);
              }
              __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(3,&mut v29,v30);
              v59 = CONCAT71(v123,v122);
              /* kuna: unstructured goto to label_1016514bc */ panic!("kuna: unstructured goto to label_1016514bc");
            }
          }
        }
// label_1016527f0:
        if v157._0_8_ != 0 {
          v77 = (v31._8_8_ + 0x18) as *mut u64;
          v75 = v157._0_8_;
          loop {
            v65 = *v77 as *mut i64;
            if v65 != core::ptr::null_mut__ {
              v78 = *v65;
              *v65 = v78 + -1;
              LORelease();
              if v78 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v77);
              }
            }
            v77 = &mut v77[0xf];
            v75 -= 1;
            if !(v75 != 0) {
              break;
            }
          }
        }
        if v31._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31._8_8_,v31._0_8_ * 0x78,8);
        }
        if v30._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30._8_8_,v30._0_8_ * 0x48,8);
        }
        if v33._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33._8_8_,v33._0_8_ << 5,8);
        }
        if CONCAT71(v124,v34) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v126,v125),CONCAT71(v124,v34) * 0x48,8);
        }
        if v130 != core::ptr::null_mut__ {
          v77 = (v129 + 0x18) as *mut u64;
          v53 = v130;
          loop {
            v65 = *v77 as *mut i64;
            if v65 != core::ptr::null_mut__ {
              v75 = *v65;
              *v65 = v75 + -1;
              LORelease();
              if v75 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v77);
              }
            }
            v77 = &mut v77[0xf];
            v53 = (v53 as i64 + -1) as *mut u64;
            if !(v53 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if CONCAT44(v128,v35) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v129,CONCAT44(v128,v35) * 0x78,8);
        }
        /* kuna: unstructured goto to label_10165290c */ panic!("kuna: unstructured goto to label_10165290c");
      }
      v52 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECsaMBZRxWanwt_11local_turns(a5,2,*(&mut v84[0x18] as *mut u64),*(&mut v84[0x20] as *mut u64),a1,&mut v29,v30,v31) as *mut u8;
      if v52 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1016527f0 */ panic!("kuna: unstructured goto to label_1016527f0");
      }
      v64 = *(&mut v84[8] as *mut u64);
      v85 = *(&mut v84[0x10] as *mut u64);
      v59 = CONCAT71(v123,v122);
// label_1016514bc:
      if (v59 != 0 && (v64 < *((v33._8_8_ + v59 * 0x20 + -0x18) as *mut u64))) {
        v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InvalidWorktreeMergeE4fromCsaMBZRxWanwt_11local_turns(a1) as *mut u8;
        /* kuna: unstructured goto to label_1016527f0 */ panic!("kuna: unstructured goto to label_1016527f0");
      }
      if a6 == 0x18 {
        v76 = v64;
        v68 = v1;
        v52 = v186._0_8_ as *mut u8;
        v59 = v30._8_8_;
        loop {
          v84 = v52;
          if v52 != 0x1 as *mut u8 { // branch-flip
            if v52 == core::ptr::null_mut__ {
              break;
            }
            v84 = 0x1 as *mut u8;
            v60 = (v59 + 0x88) as *mut u8;
            loop {
              v61 = &mut v60[0x48];
              if v60[-0x48] != 0x2 || *v60 != 0x2 {
                /* kuna: unstructured goto to label_10165156c */ panic!("kuna: unstructured goto to label_10165156c");
              }
              v84 = &mut v84[1];
              v60 = v61;
              if !(v52 != v84) {
                break;
              }
            }
            v84 = v52;
          }
          else {
// label_10165156c:
            if v52 < v84 {
              __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_mid___lencaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storageunknownpush_rejectedcheckpoint_would_orphan_local_deltasCreateThreadSchemaSpawnSubthreadSchemaDeltaSettingsSchemaDirSymlinkEditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingFragmentLineagePositioninsertion_idis_baseoffsetTimelineIdHistoryVersionInvalidFragmentLineagefailurecontextNewerSerializedVersionOlderSerializedVersionRequiresReloadUnreadableHistoryReclaiminghistory_idVersionMovedOffTimelinetimeline_idrequested_versionreset_versionTimelineNotPublishedOtherHistoryIdDeltaBatchIddestination_and_source_slices_have_different_lengthsIncompatibleIdentityStubTimelineMismatchErrorbase_history_idobserved_history_idobserved_timeline_idReplicationPackDownloadsUnavailableUnsupportedReplicationPackFormatformat_versionReplicationPackPlanTooLargeUnsupportedWorktreeLabelcreated_threadcreated_subthreadDelta_settingsdescription___is_deprecated__use_Display_,0x13,0x1095ab6b8);
              /* kuna: unstructured goto to label_101651d54 */ panic!("kuna: unstructured goto to label_101651d54");
            }
          }
          v81 = v59 + v84 as i64 * 0x48;
          if *((v59 + 0x40) as *mut u8) == 0x2 {
            v32._8_8_ = v81;
            v32._0_8_ = v59;
            v167 = 0;
            v166 = 0;
            v171 = 0;
            v170 = 0;
            __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VechEINtB2_12SpecFromIterhINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtB1q_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb13worktree_text17PlannedMergeChunkENtNtNtB1q_3str4iter5BytesNCINvMsk_B2G_NtB2G_21WorktreeTextMergePlan10from_hunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB4U_B4U_B4U_Es0_0EE9from_iterCsaMBZRxWanwt_11local_turns(v27,v32);
            v60 = v141;
            v86 = v27._8_8_ as *mut u64;
            if v141 != core::ptr::null_mut__ { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v60,1) as *mut u64;
              if v53 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v60);
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v76);
              }
              memcpy(v53,v86,v60 as u64);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
            }
            else {
              v53 = 0x1 as *mut u64;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
            }
            if v54 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
              /* kuna: unstructured goto to label_101651dec */ panic!("kuna: unstructured goto to label_101651dec");
            }
            v87._8_8_ = 1;
            v87._0_8_ = 1;
            *v54 = v87._0_16_;
            *(v54[1] as *mut *mut u8) = v60;
            *(&mut v54[1][8] as *mut *mut u64) = v53;
            *(v54[2] as *mut *mut u8) = v60;
            *(&mut v54[2][8] as *mut u64) = 0;
            v76 = v157._0_8_;
            if v157._0_8_ == v31._0_8_ {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v31);
            }
            v53 = (v31._8_8_ + v76 * 0x78) as *mut u64;
            *v53 = v68;
            v53[1] = v68;
            v53[2] = v60 as u64;
            v53[3] = v54 as u64;
            v21._0_16_ = *a1;
            v22._0_16_ = a1[1];
            *(&mut v53[4] as *mut [u8; 16]) = v21._0_16_;
            *(&mut v53[6] as *mut [u8; 16]) = v22._0_16_;
            *(&mut v53[8] as *mut u8) = 0;
            *(&mut v53[9] as *mut [u8; 16]) = v21._0_16_;
            *(&mut v53[0xb] as *mut [u8; 16]) = v22._0_16_;
            *(&mut v53[0xd] as *mut u8) = 0;
            *(&mut v53[0xe] as *mut u16) = 1;
            v157._0_8_ = v76 + 1;
            if v27._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v27._0_8_,1);
            }
          }
          v66 = 0;
          v62 = 0;
          v52 = &mut v52[-(v84 as i64)];
          v70 = (v59 + 0x40) as *mut u8;
          loop {
            v74 = v59 + v66 * 0x48;
            v6 = *v70 - 2;
            if *v70 <= 1 {
              v6 = 1;
            }
            if 2 <= v6 { // branch-flip
              v73 = (v74 + 0x18) as *mut u8;
              if v6 != 2 {
                v73 = &mut v70[-0x28];
              }
            }
            else if v6 != 0 { // branch-flip
              v73 = (v74 + 0x10) as *mut u8;
            }
            else {
              v73 = (v70[-0x30] as u64 * 8 + 0x107db1380) as *mut u8;
            }
            v62 = *(v73 as *mut i64) + v62;
            v66 += 1;
            v70 = &mut v70[0x48];
            v84 = &mut v84[-1];
            if !(v84 != core::ptr::null_mut__) {
              break;
            }
          }
          v68 = v62 + v68;
          v59 = v81;
        }
      }
      if v51 != b'\0' { // branch-flip
// label_10165170c:
        v76 = v29;
        v59 = CONCAT71(v123,v122);
        if v59 == v33._0_8_ {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v33);
        }
        v53 = (v33._8_8_ + v59 * 0x20) as *mut u64;
        *v53 = v64;
        v53[1] = v85;
        v53[2] = v1;
        v53[3] = v76;
        v123 = (((v59 + 1) as u64) >> 8) as [u8; 7];
        v122 = (v59 + 1) as u8;
        v57 = v30._0_8_;
        v25 = v30._8_8_;
        v56 = v186._0_8_;
        if (v186._0_8_ as u64) <= ((CONCAT71(v124,v34) - v127 as i64) as u64) { // branch-flip
          v53 = v127;
          if v186._0_8_ != 0 {
            /* kuna: unstructured goto to label_10165176c */ panic!("kuna: unstructured goto to label_10165176c");
          }
        }
        else {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(&mut v34,v127,v186._0_8_,8,0x48);
// label_10165176c:
          v53 = v127;
          memcpy((CONCAT44(v126,v125) + v127 as i64 * 0x48) as *mut (),v25 as *mut (),v56 * 0x48);
        }
        v127 = (v53 as i64 + v56) as *mut u64;
        if v57 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v57 * 0x48,8);
        }
        v55 = v31._8_8_ as *mut ();
        v57 = v31._0_8_;
        v25 = v157._0_8_;
        if (v157._0_8_ as u64) <= ((CONCAT44(v128,v35) - v130 as i64) as u64) { // branch-flip
          v86 = v130;
          if v157._0_8_ != 0 {
            /* kuna: unstructured goto to label_1016517c8 */ panic!("kuna: unstructured goto to label_1016517c8");
          }
        }
        else {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(&mut v35,v130,v157._0_8_,8,0x78);
// label_1016517c8:
          v86 = v130;
          memcpy((v129 + v130 as i64 * 0x78) as *mut (),v55,v25 * 0x78);
        }
        v130 = (v86 as i64 + v25) as *mut u64;
        if v57 != 0 {
          v59 = v57 * 0x78;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v59,8); // crossjump-dupe
        }
      }
      else {
        v59 = v157._0_8_ * 0x78;
        v77 = v31._8_8_ as *mut u64;
        loop {
          v63 = v77;
          if v59 == 0 {
            /* kuna: unstructured goto to label_10165170c */ panic!("kuna: unstructured goto to label_10165170c");
          }
          v59 -= 0x78;
          v77 = &mut v63[0xf];
          if !(*(&mut v63[0xe] as *mut u8) & 1 == 0) {
            break;
          }
        }
        v167 = ((v63[5] as u64) >> 8) as [u8; 7];
        v166 = v63[5] as u8;
        v21._0_16_ = *(&mut v63[6] as *mut [u8; 16]);
        v171 = SUB164(v21._0_16_,0xc);
        v170 = SUB164(v21._0_16_,8);
        v169 = SUB167(v21._0_16_,1);
        v168 = SUB161(v21._0_16_,0);
        v172 = v63[8] as *mut u64;
        v32._8_8_ = v63[4];
        v32._0_8_ = *v63;
        v57 = v63[2];
        if __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30has_concurrent_alias_for_rangeB1q_ECsaMBZRxWanwt_11local_turns(v26,v32,v57,a4) & 1 == 0 {
          /* kuna: unstructured goto to label_10165170c */ panic!("kuna: unstructured goto to label_10165170c");
        }
        if v59 != 0 {
          v81 = 0;
          loop {
            v77 = (&mut v63[0xf] as i64 + v81) as *mut u64;
            if *(&mut v77[0xe] as *mut u8) == 0x1 {
              v167 = ((v77[5] as u64) >> 8) as [u8; 7];
              v166 = v77[5] as u8;
              v21._0_16_ = *(&mut v77[6] as *mut [u8; 16]);
              v171 = SUB164(v21._0_16_,0xc);
              v170 = SUB164(v21._0_16_,8);
              v169 = SUB167(v21._0_16_,1);
              v168 = SUB161(v21._0_16_,0);
              v172 = v77[8] as *mut u64;
              v32._8_8_ = v77[4];
              v32._0_8_ = *v77;
              v57 = v77[2];
              if __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30has_concurrent_alias_for_rangeB1q_ECsaMBZRxWanwt_11local_turns(v26,v32,v57,a4) == 0 {
                /* kuna: unstructured goto to label_10165170c */ panic!("kuna: unstructured goto to label_10165170c");
              }
            }
            v81 += 0x78;
            if !(v59 != v81) {
              break;
            }
          }
        }
        v59 = CONCAT71(v123,v122);
        if v59 == v33._0_8_ {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v33);
        }
        v53 = (v33._8_8_ + v59 * 0x20) as *mut u64;
        *v53 = v64;
        v53[1] = v85;
        v53[2] = v1;
        v53[3] = v1;
        v123 = (((v59 + 1) as u64) >> 8) as [u8; 7];
        v122 = (v59 + 1) as u8;
        v29 = v1;
        if v157._0_8_ != 0 {
          v77 = (v31._8_8_ + 0x18) as *mut u64;
          v59 = v157._0_8_;
          loop {
            v65 = *v77 as *mut i64;
            if v65 != core::ptr::null_mut__ {
              v81 = *v65;
              *v65 = v81 + -1;
              LORelease();
              if v81 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v77);
              }
            }
            v77 = &mut v77[0xf];
            v59 -= 1;
            if !(v59 != 0) {
              break;
            }
          }
        }
        if v31._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31._8_8_,v31._0_8_ * 0x78,8);
        }
        if v30._0_8_ != 0 {
          v59 = v30._0_8_ * 0x48;
          v55 = v30._8_8_ as *mut ();
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v59,8);
        }
      }
      v53 = v127;
      v21._0_16_ = v33._0_16_;
      v52 = v69;
      v84 = v69;
      if !(v69 != &mut v83[v75 * 0x38]) {
        break;
      }
    }
    v78 = CONCAT71(v123,v122);
    v59 = CONCAT71(v124,v34);
    v60 = CONCAT44(v126,v125) as *mut u8;
    v18._4_4_ = v128;
    v18._0_4_ = v35;
    v18._8_8_ = v129;
    v95 = v130;
    v52 = v33._8_8_ as *mut u8;
    if v33._0_8_ == 0xffffffffffffffff {
// label_10165290c:
      /* kuna: unstructured goto to label_101652910 */ panic!("kuna: unstructured goto to label_101652910");
    }
    v186._0_8_ = v130 as u64;
    v68 = v33._0_8_;
    v84 = v33._8_8_ as *mut u8;
    v30._0_16_ = v18._0_16_;
    if v51 == b'\0' {
// label_101651dec:
      v52 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECsaMBZRxWanwt_11local_turns(v39,a3 + 0x230) as *mut u8;
      if ((v52 != core::ptr::null_mut__ || (v52 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECsaMBZRxWanwt_11local_turns(v39,a4 + 0x230) as *mut u8, v52 != core::ptr::null_mut__)) || (v52 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECsaMBZRxWanwt_11local_turns(v39,a5 + 0x230) as *mut u8, v52 != core::ptr::null_mut__)) {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(v30);
        if v30._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30._8_8_,v30._0_8_ * 0x78,8);
        }
        if v59 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v59 * 0x48,8);
        }
        if v68 == 0 {
          /* kuna: unstructured goto to label_101652910 */ panic!("kuna: unstructured goto to label_101652910");
        }
        v59 = v68 << 5;
        /* kuna: unstructured goto to label_101651a3c */ panic!("kuna: unstructured goto to label_101651a3c");
      }
      v31._8_8_ = v84 as u64;
      v31._0_8_ = v84 as u64;
      v157._8_8_ = &mut v84[v78 * 0x20] as u64;
      v157._0_8_ = v68;
      v32._0_16_ = *a1;
      v21._0_16_ = a1[1];
      v169 = SUB167(v21._0_16_,9);
      v168 = SUB161(v21._0_16_,8);
      v167 = SUB167(v21._0_16_,1);
      v166 = SUB161(v21._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_editB1q_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTINtNtNtB2P_3ops5range5RangejEB4j_EENCINvMsf_NtB8_13worktree_textINtB51_16WorktreeTextFileB1q_E17apply_merge_innerB1q_B1q_B1q_Es0_0EECsaMBZRxWanwt_11local_turns(v33,v26,v32,v31,a4);
      v111 = CONCAT71(v123,v122);
      v83 = CONCAT71(v124,v34) as *mut u8;
      v13._8_4_ = v125;
      v13._0_8_ = v83 as u64;
      v13._12_4_ = v126;
      v48 = v33._8_8_;
      v17._8_4_ = v35;
      v17._0_8_ = v127 as u64;
      v17._12_4_ = v128;
      if v33._0_8_ == 1 {
        v58 = &mut v48;
        /* kuna: unstructured goto to label_101652ae0 */ panic!("kuna: unstructured goto to label_101652ae0");
      }
      v27._8_8_ = v111;
      v27._0_8_ = v33._8_8_;
      v142 = SUB168(v13._0_16_,8);
      v144 = SUB168(v17._0_16_,8);
      v143 = v127;
      v33._8_8_ = v60 as u64;
      v33._0_8_ = v60 as u64;
      v123 = ((v59 as u64) >> 8) as [u8; 7];
      v122 = v59 as u8;
      v124 = ((&mut v60[v53 as i64 * 0x48] as u64) >> 8) as [u8; 7];
      v34 = SUB81(&mut v60[v53 as i64 * 0x48],0);
      v141 = v83;
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionChunkEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterNtB10_17PlannedMergeChunkENCINvMsf_B10_INtB10_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17apply_merge_innerB4V_B4V_B4V_Es1_0EE9from_iterCsaMBZRxWanwt_11local_turns(v32,v33);
      __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12insert_mergeCsaMBZRxWanwt_11local_turns(v39,a1,v32);
      v33._0_16_ = *a1;
      v21._0_16_ = a1[1];
      v124 = SUB167(v21._0_16_,9);
      v34 = SUB161(v21._0_16_,8);
      v123 = SUB167(v21._0_16_,1);
      v122 = SUB161(v21._0_16_,0);
      __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_editCsaMBZRxWanwt_11local_turns(v32,v26,v33,v27);
      if v32[8] != 0x2 {
        v33._0_16_ = v32._0_16_;
        v124 = v169;
        v34 = v168;
        v123 = v167;
        v122 = v166;
        v127 = v172;
        v126 = v171;
        v125 = v170;
        v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCsaMBZRxWanwt_11local_turns(v33) as *mut u8;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditECsaMBZRxWanwt_11local_turns(&mut v48);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1d_5delta7DeltaIdEEECsaMBZRxWanwt_11local_turns(v30);
        /* kuna: unstructured goto to label_101652910 */ panic!("kuna: unstructured goto to label_101652910");
      }
      if v46 != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(&mut v46);
      }
      v46 = 0;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditECsaMBZRxWanwt_11local_turns(&mut v48);
// label_101652748:
      v75 = v93 + v94 as i64 * 0x78;
      v33._8_8_ = v93;
      v33._0_8_ = v93;
      v123 = ((v28 as u64) >> 8) as [u8; 7];
      v122 = v28 as u8;
      v124 = ((v75 as u64) >> 8) as [u8; 7];
      v34 = v75 as u8;
      __RNvXs0_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB7_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBZ_5delta7DeltaIdEEINtB5_10SpecExtendBU_INtNtB7_9into_iter8IntoIterBU_EE11spec_extendCsaMBZRxWanwt_11local_turns(v30,v33);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesB1q_ECsaMBZRxWanwt_11local_turns(v26,a5);
      v33._0_16_ = v30._0_16_;
      v123 = SUB167(v186._0_16_,1);
      v122 = SUB161(v186._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEECsaMBZRxWanwt_11local_turns(v26,v33);
      if (v51 != b'\0' && (v59 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v59 * 0x48,8);
      }
      /* kuna: unstructured goto to label_101651a74 */ panic!("kuna: unstructured goto to label_101651a74");
    }
    if a6 != 0x18 { // branch-flip
      v31._0_16_ = v33._0_16_;
      v157._0_8_ = v78;
      v32._0_16_ = *a1;
      v21._0_16_ = a1[1];
      v169 = SUB167(v21._0_16_,9);
      v168 = SUB161(v21._0_16_,8);
      v167 = SUB167(v21._0_16_,1);
      v166 = SUB161(v21._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE39apply_replayed_edit_with_payload_rangesB1q_INtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB3H_EEECsaMBZRxWanwt_11local_turns(v33,v26,v32,v31,a4);
      v9[1]._1_7_ = v123;
      v9[1]._0_1_ = v122;
      v11._1_7_ = v124;
      v11[0] = v34;
      v11._8_4_ = v125;
      v11._12_4_ = v126;
      v9[0] = v33._8_8_;
      v15._8_4_ = v35;
      v15._0_8_ = v127 as u64;
      v15._12_4_ = v128;
      if v33._0_4_ & 1 != 0 {
        v58 = v9;
        /* kuna: unstructured goto to label_101652ae0 */ panic!("kuna: unstructured goto to label_101652ae0");
      }
      v54 = v9 as *mut [u8; 16];
// label_101651ed0:
      v79 = *(v54[2] as *mut *mut u64);
      v88 = *((v54[2] as i64 + 8) as *mut *mut u64);
      v27._0_16_ = *v54;
      v142 = SUB168(v54[1],8);
      v141 = SUB168(v54[1],0);
      v32._0_16_ = ZEXT816(8) << 0x40;
      v169 = 0;
      v168 = 0;
      v167 = 0;
      v166 = 0;
      v173 = 0;
      v171 = 0;
      v170 = 1;
      v172 = core::ptr::null_mut__;
      v143 = v79; // branch-flip
      v144 = v88;
      if v46 != 0 {
        __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3newCsaMBZRxWanwt_11local_turns(v33);
        v157._1_7_ = v123;
        v157[0] = v122;
        v157._9_7_ = v124;
        v157[8] = v34;
        v31._0_16_ = v33._0_16_;
        v158 = CONCAT44(v126,v125);
      }
      else {
        v24._8_8_ = 0;
        v24._0_8_ = v31._8_8_;
        v31._0_16_ = v24._0_16_ << 0x40;
      }
      if v53 != core::ptr::null_mut__ { // branch-flip
        v50 = 0;
        v88 = &mut v79[v88 as i64 * 2];
        v76 = 0;
        v83 = v60;
        loop {
          v4 = v83[0x40];
          v6 = v4 - 2;
          if v4 <= 1 {
            v6 = 1;
          }
          if 2 <= v6 { // branch-flip
            v67 = &mut v83[0x18] as *mut u64;
          }
          else {
            v67 = &mut v83[0x10] as *mut u64;
            if v6 == 0 {
              v67 = ((v83[0x10] as u8) as u64 * 8 + 0x107db1380) as *mut u64;
            }
          }
          v1 = *v67 + v76;
          if CARRY8(*v67,v76) {
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v33);
            v83 = _merge_payload_length_overflowedaccepted_marker_range_splits_a_UTF_8_charactermerge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idprompttitlemodelprofilefewer_elements_in_maplocal_turns::subagents::SubagentRuntime_;
            v57 = 0x1f;
            /* kuna: unstructured goto to label_101652bd4 */ panic!("kuna: unstructured goto to label_101652bd4");
          }
          if v50 {
            if v86 != core::ptr::null_mut__ {
              v64 = *v86;
              v67 = v79;
              /* kuna: unstructured goto to label_101652268 */ panic!("kuna: unstructured goto to label_101652268");
            }
          }
          else if v79 != v88 { // branch-flip
            v64 = *v79;
            v67 = &mut v79[2];
            v86 = v79;
// label_101652268:
            v79 = v67;
            if v64 < v1 {
              v85 = v76;
              if v76 <= v64 {
                v85 = v64;
              }
              v82 = v86[1];
              v68 = v1;
              if v82 <= v1 {
                v68 = v82;
              }
              v75 = v68 - v85;
              if v85 <= v68 && v75 != 0 {
                v85 -= v76;
                if v4 != 2 { // branch-flip
                  v5 = *v83;
                  if v5 != 0xff { // branch-flip
                    if !CARRY8(*(&mut v83[8] as *mut u64),v85) {
                      if v5 != b'\0' { // branch-flip
                        if v5 != 0x1 { // branch-flip
                          v78 = a5;
                        }
                        else {
                          v78 = a4;
                        }
                      }
                      else {
                        v78 = a3;
                      }
                      v78 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB11_ECsaMBZRxWanwt_11local_turns(v78,&mut v83[0x10],v85,v75,*(&mut v83[8] as *mut u64) + v85,v32,v31);
                      if v78 == 0 {
                        /* kuna: unstructured goto to label_101652390 */ panic!("kuna: unstructured goto to label_101652390");
                      }
                      /* kuna: unstructured goto to label_101652be4 */ panic!("kuna: unstructured goto to label_101652be4");
                    }
// label_101652bbc:
                    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v33);
                    v83 = _merge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idprompttitlemodelprofilefewer_elements_in_maplocal_turns::subagents::SubagentRuntime_;
                    v57 = 0x20;
                  }
                  else {
// label_101652ba0:
                    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v33);
                    v83 = _merge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idprompttitlemodelprofilefewer_elements_in_maplocal_turns::subagents::SubagentRuntime_;
                    v57 = 0x17;
                  }
                }
                else {
                  v68 -= v76;
                  if v85 <= v68 {
                    v71 = *(((v83[0x10] as u8) as u64 * 8 + 0x107db1380) as *mut u64);
                    if (v68 <= v71 && ((v81 = *(((v83[0x10] as u8) as u64 * 8 + 0x1095ab8d8) as *mut i64), v85 == v71 || (((v64 <= v76 || (0xc0 <= *((v81 + v85) as *mut u8))) && ((v68 == v71 || (0xc0 <= *((v81 + v68) as *mut u8))))))))) {
                      v78 = __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v32,v81 + v85,v75);
                      if v78 == 0 {
                        if v31._0_8_ != 0 {
                          v57 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3lenCsaMBZRxWanwt_11local_turns(v31);
                          __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCsaMBZRxWanwt_11local_turns(v31,v57,v57,v81 + v85,v75);
                        }
                        /* kuna: unstructured goto to label_101652390 */ panic!("kuna: unstructured goto to label_101652390");
                      }
                      /* kuna: unstructured goto to label_101652be4 */ panic!("kuna: unstructured goto to label_101652be4");
                    }
                  }
// label_101652aec:
                  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v33);
                  v83 = _accepted_marker_range_splits_a_UTF_8_charactermerge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idprompttitlemodelprofilefewer_elements_in_maplocal_turns::subagents::SubagentRuntime_;
                  v57 = 0x2e;
                }
// label_101652bd4:
                v78 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(v83,v57,v33);
                /* kuna: unstructured goto to label_101652be4 */ panic!("kuna: unstructured goto to label_101652be4");
              }
// label_101652390:
              if v82 <= v1 { // branch-flip
                if v4 != 2 { // branch-flip
                  loop {
                    v86 = v67;
                    if v86 == v88 {
                      v79 = v86;
                      v86 = core::ptr::null_mut__;
                      /* kuna: unstructured goto to label_1016521c8 */ panic!("kuna: unstructured goto to label_1016521c8");
                    }
                    v64 = *v86;
                    if v1 <= v64 {
                      break;
                    }
                    v85 = v76;
                    if v76 <= v64 {
                      v85 = v64;
                    }
                    v68 = v86[1];
                    v64 = v1;
                    if v68 <= v1 {
                      v64 = v68;
                    }
                    if v85 <= v64 && v64 - v85 != 0 {
                      v5 = *v83;
                      if v5 == 0xff {
                        /* kuna: unstructured goto to label_101652ba0 */ panic!("kuna: unstructured goto to label_101652ba0");
                      }
                      v82 = v85 - v76;
                      if CARRY8(*(&mut v83[8] as *mut u64),v82) {
                        /* kuna: unstructured goto to label_101652bbc */ panic!("kuna: unstructured goto to label_101652bbc");
                      }
                      if v5 != 0x2 { // branch-flip
                        if v5 != 0x1 { // branch-flip
                          v75 = a3;
                        }
                        else {
                          v75 = a4;
                        }
                      }
                      else {
                        v75 = a5;
                      }
                      v78 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB11_ECsaMBZRxWanwt_11local_turns(v75,&mut v83[0x10],v82,v64 - v85,*(&mut v83[8] as *mut u64) + v82,v32,v31);
                      if v78 != 0 {
                        /* kuna: unstructured goto to label_101652be4 */ panic!("kuna: unstructured goto to label_101652be4");
                      }
                    }
                    v67 = &mut v86[2];
                    if !(v68 <= v1) {
                      break;
                    }
                  }
                  v79 = &mut v86[2];
                }
                else {
                  loop {
                    v80 = v67;
                    if v80 == v88 {
                      v86 = core::ptr::null_mut__;
                      v79 = v80;
                      break;
                    }
                    v79 = &mut v80[2];
                    v64 = *v80;
                    v86 = v80;
                    if v1 <= v64 {
                      break;
                    }
                    v85 = v76;
                    if v76 <= v64 {
                      v85 = v64;
                    }
                    v82 = v80[1];
                    v68 = v1;
                    if v82 <= v1 {
                      v68 = v82;
                    }
                    v75 = v68 - v85;
                    if v85 <= v68 && v75 != 0 {
                      v85 -= v76;
                      v71 = *(((v83[0x10] as u8) as u64 * 8 + 0x107db1380) as *mut u64);
                      v68 -= v76;
                      if (v68 < v85 || v71 < v68 || ((v81 = *(((v83[0x10] as u8) as u64 * 8 + 0x1095ab8d8) as *mut i64), v85 != v71 && (((v76 < v64 && (*((v81 + v85) as *mut u8) < 0xc0)) || ((v68 != v71 && (*((v81 + v68) as *mut u8) <= 0xbf)))))))) {
                        /* kuna: unstructured goto to label_101652aec */ panic!("kuna: unstructured goto to label_101652aec");
                      }
                      v78 = __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v32,v81 + v85,v75);
                      if v78 != 0 {
                        /* kuna: unstructured goto to label_101652be4 */ panic!("kuna: unstructured goto to label_101652be4");
                      }
                      if v31._0_8_ != 0 {
                        v35 = 0;
                        v33._0_16_ = ZEXT816(0);
                        v127 = core::ptr::null_mut__;
                        v126 = 0;
                        v125 = 0;
                        v124 = 0;
                        v34 = 0;
                        v123 = 0;
                        v122 = 0;
                        if *((v31._0_8_ + 0x20) as *mut u32) != 0 { // branch-flip
                          v78 = *((v31._0_8_ + 0x20) as *mut u32) as u64 * 0x38;
                          v66 = v31._0_8_ + 0x28;
                          loop {
                            v62 = v66 + 0x38;
                            __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v33,v66,1);
                            v78 -= 0x38;
                            v66 = v62;
                            if !(v78 != 0) {
                              break;
                            }
                          }
                          v57 = v33._0_8_;
                        }
                        else {
                          v57 = 0;
                        }
                        __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCsaMBZRxWanwt_11local_turns(v31,v57,v57,v81 + v85,v75);
                      }
                    }
                    v67 = v79;
                    if !(v82 <= v1) {
                      break;
                    }
                  }
                }
              }
              else {
              }
            }
          }
          else {
            v86 = core::ptr::null_mut__;
            v79 = v88;
          }
// label_1016521c8:
          v83 = &mut v83[0x48];
          v50 = 1;
          v76 = v1;
          if !(v83 != &mut v60[v53 as i64 * 0x48]) {
            break;
          }
        }
        if v86 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1016527c8 */ panic!("kuna: unstructured goto to label_1016527c8");
        }
// label_1016525c8:
        v187 = CONCAT71(v167,v166);
        v188 = CONCAT71(v169,v168);
        v189 = CONCAT44(v171,v170);
        v190 = v172;
        v192._0_16_ = v31._0_16_;
        v191 = v173;
        v193 = v157._0_8_;
        v194 = v157._8_8_;
        v195 = v158;
        v78 = v32._8_8_;
        if v32._0_8_ == -1 {
          /* kuna: unstructured goto to label_101652c0c */ panic!("kuna: unstructured goto to label_101652c0c");
        }
        v41 = v32._0_8_;
        v112 = v32._8_8_;
        v116 = v172;
        v117 = v173;
        v192._0_8_ = SUB168(v31._0_16_,0);
        v192._8_8_ = SUB168(v31._0_16_,8);
        v42 = v192._0_8_;
        v118 = v192._8_8_;
        v119 = v157._0_8_;
        v120 = v157._8_8_;
        v121 = v158;
        v32._8_8_ = v89;
        v32._0_8_ = v46;
        v167 = ((v90 as u64) >> 8) as [u8; 7];
        v166 = v90 as u8;
        v169 = ((v91 as u64) >> 8) as [u8; 7];
        v168 = v91 as u8;
        v171 = ((v92 as u64) >> 0x20) as u32;
        v170 = v92 as u32;
        v46 = 0;
        v31._0_16_ = *a1;
        v157._0_16_ = a1[1];
        v113 = v187;
        v114 = v188;
        v115 = v189;
        __RNvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB2_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18from_captured_editCsaMBZRxWanwt_11local_turns(v33,v31,v27,&mut v41,v32,&mut v42);
        v96 = CONCAT71(v123,v122);
        v12._1_7_ = v124;
        v12[0] = v34;
        v12._8_4_ = v125;
        v12._12_4_ = v126;
        v47 = v33._8_8_;
        v16._8_4_ = v35;
        v16._0_8_ = v127 as u64;
        v16._12_4_ = v128;
        if v33._0_8_ != -1 { // branch-flip
          v103 = v133;
          v104 = v134;
          v105 = v135;
          v106 = v136;
          v107 = v137;
          v108 = v138;
          v109 = v139;
          v110 = v140;
          v99 = v129;
          v100 = v130;
          v101 = v131;
          v102 = v132;
          v43 = v33._0_8_;
          v7._8_8_ = v96;
          v7._0_8_ = v33._8_8_;
          v97._0_16_ = v12._0_16_;
          v98._0_16_ = v16._0_16_;
          v52 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planCsaMBZRxWanwt_11local_turns(v26,a1,&mut v43) as *mut u8;
          if v52 == core::ptr::null_mut__ {
            if v27._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27._8_8_,v27._0_8_ << 5,8);
            }
            if v142 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v142 << 4,8);
            }
            /* kuna: unstructured goto to label_101652748 */ panic!("kuna: unstructured goto to label_101652748");
          }
        }
        else {
          v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCsaMBZRxWanwt_11local_turns(&mut v47) as *mut u8;
        }
      }
      else {
        if v88 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1016525c8 */ panic!("kuna: unstructured goto to label_1016525c8");
        }
// label_1016527c8:
        v78 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsaMBZRxWanwt_11local_turns(_merge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idprompttitlemodelprofilefewer_elements_in_maplocal_turns::subagents::SubagentRuntime_,0x2a);
// label_101652be4:
        if v31._0_8_ != 0 { // branch-flip
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v31);
          if v32._0_8_ == 0 {
            /* kuna: unstructured goto to label_101652bf8 */ panic!("kuna: unstructured goto to label_101652bf8");
          }
// label_101652c94:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32._8_8_,v32._0_8_ * 0x38,8);
          v75 = CONCAT71(v169,v168);
        }
        else {
          if v32._0_8_ != 0 {
            /* kuna: unstructured goto to label_101652c94 */ panic!("kuna: unstructured goto to label_101652c94");
          }
// label_101652bf8:
          v75 = CONCAT71(v169,v168);
        }
        if v75 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v171,v170),v75,1);
        }
// label_101652c0c:
        v52 = __RNCINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB8_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17apply_merge_innerB19_B19_B19_Es_0CsaMBZRxWanwt_11local_turns(a1,v78) as *mut u8;
      }
      if v27._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27._8_8_,v27._0_8_ << 5,8);
      }
      if v142 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v142 << 4,8);
      }
    }
    else {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2P_5slice4iter4IterINtB6_13FragmentAliasB15_EEEECsaMBZRxWanwt_11local_turns(v26,v129,v129 + v130 as i64 * 0x78);
      v31._0_16_ = v21._0_16_;
      v157._0_8_ = v78;
      v32._0_16_ = *a1;
      v21._0_16_ = a1[1];
      v169 = SUB167(v21._0_16_,9);
      v168 = SUB161(v21._0_16_,8);
      v167 = SUB167(v21._0_16_,1);
      v166 = SUB161(v21._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE38apply_aliased_edit_with_payload_rangesB1q_INtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB3G_EEECsaMBZRxWanwt_11local_turns(v33,v26,v32,v31,a4);
      v8[1]._1_7_ = v123;
      v8[1]._0_1_ = v122;
      v10._1_7_ = v124;
      v10[0] = v34;
      v10._8_4_ = v125;
      v10._12_4_ = v126;
      v8[0] = v33._8_8_;
      v14._8_4_ = v35;
      v14._0_8_ = v127 as u64;
      v14._12_4_ = v128;
      if v33._0_4_ & 1 == 0 {
        v54 = v8 as *mut [u8; 16];
        /* kuna: unstructured goto to label_101651ed0 */ panic!("kuna: unstructured goto to label_101651ed0");
      }
      v58 = v8;
// label_101652ae0:
      v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCsaMBZRxWanwt_11local_turns(v58) as *mut u8;
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(v30);
    if v30._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30._8_8_,v30._0_8_ * 0x78,8);
    }
    if v59 == 0 {
      /* kuna: unstructured goto to label_101652910 */ panic!("kuna: unstructured goto to label_101652910");
    }
    v59 *= 0x48;
    v84 = v60;
  }
// label_101651a3c:
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v59,8);
// label_101652910:
  if v94 != core::ptr::null_mut__ {
    v77 = (v93 + 0x18) as *mut u64;
    v83 = v94;
    loop {
      v65 = *v77 as *mut i64;
      if v65 != core::ptr::null_mut__ {
        v75 = *v65;
        *v65 = v75 + -1;
        LORelease();
        if v75 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v77);
        }
      }
      v77 = &mut v77[0xf];
      v83 = &mut v83[-1];
      if !(v83 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v28 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v93,v28 * 0x78,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v26);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v45);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v39);
  if v46 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(&mut v46);
    return (v52 as u64) as *mut u8;
  }
  return (v52 as u64) as *mut u8;
// label_101651d54:
  v32._8_8_ = 0x29;
  v32._0_8_ = 0x107db02e3;
  v167 = ((v86 as u64) >> 8) as [u8; 7];
  v166 = SUB81(v86,0);
  v33._0_8_ = 0xffffffffffffffff;
  v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECsaMBZRxWanwt_11local_turns(v32,v33) as *mut u8;
  /* kuna: unstructured goto to label_101652910 */ panic!("kuna: unstructured goto to label_101652910");
}
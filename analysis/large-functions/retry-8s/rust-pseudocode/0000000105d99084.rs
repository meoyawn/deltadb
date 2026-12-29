// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105d99084; symbol: __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22apply_merge_at_versionNtNtB8_7storage16StorageAllocatorB2v_B2v_EB8_

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22apply_merge_at_versionNtNtB8_7storage16StorageAllocatorB2v_B2v_EB8_(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut (), mut a3: *mut (), mut a4: *mut (), mut a5: *mut (), mut a6: u32) -> *mut [u8; 16]
{
  let mut v1: *mut u32; // tmp
  let mut v2: u64; // stack - 0x1f7 | x15 | x16 | x23 | x8
  let mut v3: u64; // stack - 0x857 | x1 | x17
  let mut v4: u32; // stack - 0x1ef | w0 | w12
  let mut v5: u32; // stack - 0x84f | w1 | w13
  let mut v6: u8; // w20
  let mut v7: u8; // w10 | w12 | w13 | w9
  let mut v8: [u8; 16]; // q1 | stack - 0x448
  let mut v9: [u64; 2]; // q0 | stack - 0x85f | stack - 0x860 | stack - 0xa18 | stack - 0xa20
  let mut v10: [u64; 2]; // q0 | stack - 0x85f | stack - 0x860 | stack - 0x9e8 | stack - 0x9f0
  let mut v11: [u8; 16]; // q1 | stack - 0x849 | stack - 0x84b | stack - 0x84c | stack - 0x850 | stack - 0x854 | stack - 0x858 | stack - 0xa10
  let mut v12: [u8; 16]; // q1 | stack - 0x849 | stack - 0x84b | stack - 0x84c | stack - 0x850 | stack - 0x854 | stack - 0x858 | stack - 0x9e0
  let mut v13: [u8; 16]; // q1 | stack - 0x849 | stack - 0x84b | stack - 0x84c | stack - 0x850 | stack - 0x854 | stack - 0x858 | stack - 0x8c0
  let mut v14: u32; // stack - 0x957 | stack - 0xe28 | w11 | w19
  let mut v15: u32; // stack - 0xdf0 | w8
  let mut v16: [u8; 3]; // tmp
  let mut v17: [u8; 3]; // tmp
  let mut v18: [u8; 16]; // q0 | stack - 0x840 | stack - 0xa00
  let mut v19: [u8; 16]; // q0 | stack - 0x840 | stack - 0x9d0
  let mut v20: [u8; 16]; // q0 | stack - 0x840 | stack - 0x8b0
  let mut v21: [u8; 16]; // q1 | stack - 0x468 | stack - 0x470 | stack - 0x8e0
  let mut v22: [u8; 16]; // q0 | stack - 0x3d0 | stack - 0x3d8 | stack - 0x480
  let mut v23: [u8; 16]; // q1 | stack - 0x1ec | stack - 0x1f0 | stack - 0x398 | stack - 0x530
  let mut v24: [u8; 16]; // d1 | q1 | stack - 0x1ec | stack - 0x1f0 | stack - 0x1f4 | stack - 0x1f8 | stack - 0x500
  let mut v25: [u8; 16]; // q0 | stack - 0x1e7 | stack - 0x1e8 | stack - 0x1ec | stack - 0x1f0 | stack - 0x850
  let mut v26: [u8; 16]; // d1 | q0 | stack - 0x1e0 | stack - 0x1e7 | stack - 0x1e8 | stack - 0x388 | stack - 0x4f0 | stack - 0x520
  let mut v27: [u8; 16]; // q0 | stack - 0x1e0 | stack - 0x1e7 | stack - 0x1e8 | stack - 0x4f0
  let mut v28: [u8; 16]; // q0 | q1 | stack - 0x458 | stack - 0x4c8 | stack - 0x9c0 | x1:x0
  let mut v29: [u8; 16]; // q0 | q1 | stack - 0x1f8 | stack - 0x200 | stack - 0x210 | stack - 0x3a8 | stack - 0x860 | stack - 0x870
  let mut v30: [u8; 16]; // stack - 0x3a8
  let mut v31: [u8; 7]; // x19
  let mut v32: [u8; 7]; // stack - 0x1ff
  let mut v33: u32; // stack - 0x1f8
  let mut v34: u32; // stack - 0x1f4
  let mut v35: u32; // stack - 0x1f0
  let mut v36: u32; // stack - 0x1ec
  let mut v37: u8; // stack - 0x1e8
  let mut v38: [u8; 7]; // stack - 0x1e7
  let mut v39: u8; // stack - 0x850 | stack - 0x958 | stack - 0xe38 | w24 | w28 | w8
  let mut v40: u16; // stack - 0x84b | stack - 0xe30 | w13 | w27
  let mut v41: u8; // stack - 0x849 | stack - 0xe2c | w12 | w22
  let mut v42: u64; // stack - 0x4d0 | x26
  let mut v43: [u8; 8]; // stack - 0x210 | stack - 0x870 | x21
  let mut v44: u64; // stack - 0xdb0
  let mut v45: [u8; 16]; // q0 | stack - 0x200 | stack - 0x210 | stack - 0x3b0 | stack - 0x870 | stack - 0x9c0 | x1 | x23 | x24 | x25 | x27 | x8 | x9
  let mut v46: u64; // stack - 0x860 | stack - 0xa88 | x8 | x9
  let mut v47: *mut [u8; 16]; // stack - 0x460 | x19 | x20 | x8
  let mut v48: *mut [u8; 16]; // stack - 0x3e0 | stack - 0x430 | stack - 0x990 | stack - 0xdc8 | x19 | x20 | x22 | x23 | x25 | x8 | x9
  let mut v49: [u8; 16]; // d0 | q0 | stack - 0x1d0 | stack - 0x1d8 | stack - 0x4e0 | x20 | x24 | x8
  let mut v50: [u8; 8]; // q0 | stack - 0x210 | stack - 0x3b0 | stack - 0x870 | stack - 0x950 | stack - 0xe48 | x21 | x22 | x24 | x25 | x8 | x9
  let mut v51: [u8; 8]; // q0 | stack - 0x210 | stack - 0x3b0 | stack - 0x870 | stack - 0xa70 | stack - 0xe50 | w8 | x1 | x19 | x21 | x8 | x9
  let mut v52: u32; // stack - 0x1f8 | stack - 0x857 | stack - 0x858
  let mut v53: i64; // q0 | stack - 0x840 | x8
  let mut v54: [u8; 136]; // stack - 0x758
  let mut v55: [u8; 184]; // stack - 0x640
  let mut v56: [i64; 9]; // stack - 0x588 | x8
  let mut v57: [i64; 3]; // stack - 0xda8 | x9
  let mut v58: [u8; 184]; // stack - 0xb80
  let mut v59: [u8; 16]; // q0 | stack - 0xa50 | stack - 0xa70 | x0 | x8
  let mut v60: u8; // stack - 0x200 | stack - 0x940 | stack - 0xe38 | w24
  let mut v61: [u8; 280]; // stack - 0xc98
  let mut v62: [u8; 16]; // q0 | stack - 0x838 | stack - 0x840 | stack - 0xa50 | stack - 0xa68 | stack - 0xa70 | x1 | x8 | x9
  let mut v63: i64; // stack - 0x408 | stack - 0x458 | x20 | x8
  let mut v64: i64; // d0 | stack - 0x400 | stack - 0x9b8 | x9
  let mut v65: u64; // stack - 0x218 | stack - 0x6c0 | stack - 0x6d0 | x0 | x24
  let mut v66: *mut [u8; 16]; // d0 | stack - 0x208 | stack - 0x3a8 | stack - 0x540 | stack - 0xdc0 | w8 | x0 | x19 | x22 | x23 | x24 | x25 | x8
  let mut v67: i64; // d0 | stack - 0x3a8 | stack - 0x850 | stack - 0x861 | stack - 0x863 | stack - 0x867 | stack - 0x868 | stack - 0x870 | stack - 0x958 | stack - 0xa80 | stack - 0xde0 | stack - 0xe38 | stack - 0xe3c | w19 | w24 | w28 | w8 | x19 | x23 | x24 | x27 | x8 | x9
  let mut v68: [u8; 16]; // q0 | stack - 0x450 | stack - 0x458 | stack - 0x9c0 | x19 | x20 | x21 | x24 | x26 | x8
  let mut v69: i64; // d1 | q0 | stack - 0x1a0 | stack - 0x340 | stack - 0x4a8 | x8
  let mut v70: *mut [u8; 16]; // stack - 0x430 | stack - 0x990 | x8
  let mut v71: *mut [u8; 16]; // d0 | stack - 0x208 | stack - 0x3a8 | stack - 0x540
  let mut v72: *mut [u8; 16]; // d0 | stack - 0x990 | stack - 0xac8 | x8
  let mut v73: i64; // stack - 0x838 | stack - 0xa68 | x1 | x8
  let mut v74: u64; // stack - 0x1f4 | stack - 0x1f7 | stack - 0x1f8 | w8
  let mut v75: i64; // stack - 0x968 | stack - 0xe08 | x8
  let mut v76: u64; // stack - 0x8d0
  let mut v77: i64; // d0 | stack - 0x8a0 | stack - 0x9c0 | x8
  let mut v78: *mut [u8; 16]; // d0 | stack - 0x430 | stack - 0x990 | stack - 0xac8 | x8
  let mut v79: *mut [u8; 16]; // d0 | stack - 0x208 | stack - 0x3a8 | stack - 0x510
  let mut v80: bool; // tmpzr | w8 | zr
  let mut v81: u8; // stack - 0xdf0 | tmpzr | w21 | w27 | w8 | w9 | zr
  let mut v82: *mut [u8; 16]; // d1 | stack - 0x208 | stack - 0x3a8 | stack - 0x3e0 | stack - 0x460 | stack - 0x848 | stack - 0x858 | stack - 0x868 | stack - 0x938 | stack - 0xde0 | x0 | x19 | x20 | x23 | x24 | x25 | x27 | x28 | x8
  let mut v83: [u8; 8]; // stack - 0x210 | stack - 0x3a0 | stack - 0x3b0 | stack - 0x870 | stack - 0x950 | stack - 0xe48 | x0 | x19 | x22 | x24 | x25
  let mut v84: *mut (); // stack - 0x860 | stack - 0xdc0 | stack - 0xde8 | stack - 0xe08 | x0 | x1 | x10 | x11 | x23 | x25 | x26 | x3 | x4 | x5 | x8
  let mut v85: *mut u64; // stack - 0x1f0 | x0 | x19 | x20 | x21 | x26 | x8
  let mut v86: u64; // stack - 0x200 | stack - 0x218 | stack - 0x3a8 | stack - 0x450 | stack - 0x4d8 | stack - 0x6c0 | stack - 0x6d0 | x0 | x24 | x26 | x27
  let mut v87: *mut u64; // x0
  let mut v88: *mut u8; // x0 | x8
  let mut v89: u64; // q1 | stack - 0x3b0 | stack - 0x450 | stack - 0x458 | stack - 0x4e0 | stack - 0x850 | x0 | x1 | x19 | x2 | x20 | x21 | x23 | x24 | x8
  let mut v90: u64; // x10 | x2 | x21 | x22 | x27 | x28 | x8 | x9
  let mut v91: *mut [u8; 16]; // stack - 0xe00 | x8
  let mut v92: *mut u8; // x8
  let mut v93: *mut u8; // x8
  let mut v94: *mut u64; // q0 | stack - 0xa28 | stack - 0xdd0 | x19 | x21 | x8
  let mut v95: *mut u64; // x20 | x8
  let mut v96: *mut i64; // stack - 0x868 | x10 | x11 | x8
  let mut v97: i64; // stack - 0x1ff | stack - 0x968 | stack - 0xe08 | x14 | x8
  let mut v98: u64; // stack - 0xde0 | x21 | x23 | x24 | x25 | x26 | x27 | x28 | x9
  let mut v99: u64; // x20 | x25 | x27 | x28 | x9
  let mut v100: *mut [u8; 16]; // stack - 0xdd0 | x10 | x23
  let mut v101: u64; // x10
  let mut v102: *mut i32; // x11
  let mut v103: *mut [u8; 16]; // stack - 0x208 | stack - 0x398 | stack - 0x3a8 | stack - 0x3e0 | stack - 0x848 | stack - 0x858 | stack - 0x868 | stack - 0x8f8 | stack - 0xa80 | stack - 0xdc0 | stack - 0xdd0 | x0 | x10 | x19 | x20 | x22 | x23 | x24 | x25 | x8
  let mut v104: *mut [u8; 16]; // stack - 0x208 | stack - 0x3e0 | stack - 0x450 | stack - 0xa80 | stack - 0xdc0 | stack - 0xdc8 | x0 | x19 | x20 | x22 | x23 | x25 | x8 | x9
  let mut v105: *mut u64; // d0 | stack - 0x3a0 | stack - 0x858 | stack - 0xa30 | stack - 0xdd0 | x10 | x19 | x21 | x22 | x26 | x28 | x8
  let mut v106: *mut u64; // d0 | stack - 0xa30 | stack - 0xdd0 | x19 | x21 | x22 | x26
  let mut v107: i64; // stack - 0x870 | stack - 0xe18 | tmp_ldxn | x11 | x20 | x21 | x22 | x24 | x25 | x3 | x8
  let mut v108: *mut [u8; 16]; // stack - 0x3e0 | stack - 0x848 | stack - 0xdc8 | x19 | x20 | x23 | x25 | x8 | x9
  let mut v109: u64; // stack - 0x450 | x21 | x24 | x25 | x26 | x27 | x28
  let mut v110: *mut u64; // d0 | q0 | stack - 0x3a0 | stack - 0xa28 | stack - 0xa30 | stack - 0xdd0 | x19 | x21 | x22 | x26
  let mut v111: *mut [u8; 16]; // stack - 0x208 | stack - 0x210 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x3e0 | stack - 0x450 | stack - 0x868 | stack - 0x870 | stack - 0xdd0 | stack - 0xde0 | x0 | x10 | x19 | x20 | x23 | x24 | x25 | x27
  let mut v112: u8; // stack - 0x200 | stack - 0x850 | stack - 0x940 | stack - 0x958 | stack - 0xe38 | w24 | w28 | w8
  let mut v113: *mut [u8; 16]; // stack - 0x208 | stack - 0x210 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x868 | x0 | x24 | x25
  let mut v114: *mut [u8; 16]; // stack - 0x3e0 | stack - 0x848 | stack - 0xdc8 | x19 | x20 | x23 | x25 | x27 | x8 | x9
  let mut v115: u64; // x2 | x20 | x25
  let mut v116: [u8; 8]; // stack - 0x210 | stack - 0x3b0 | stack - 0x860 | stack - 0x870 | stack - 0x950 | stack - 0xdb8 | stack - 0xe48 | stack - 0xe50 | x24 | x25 | x8
  let mut v117: i64; // stack - 0x1e0 | stack - 0x210 | stack - 0x4d0 | stack - 0x830 | stack - 0x858 | stack - 0x868 | stack - 0xa60 | stack - 0xa78 | stack - 0xdf8 | x0 | x1 | x19 | x20 | x22 | x24 | x26 | x27 | x3 | x8 | x9
  let mut v118: u64; // stack - 0x450 | x20 | x21 | x26 | x27 | x28 | x8
  let mut v119: u64; // stack - 0x85f | x0 | x15 | x27
  let mut v120: u8; // stack - 0x850 | stack - 0x868 | stack - 0x958 | stack - 0xe38 | stack - 0xe3c | w24 | w28 | w8
  let mut v121: [u8; 16]; // d0 | q0
  let mut v122: u64; // stack - 0x860 | stack - 0xdd8 | x20 | x22 | x3 | x8 | x9
  let mut v123: u64; // stack - 0x870 | stack - 0x960 | stack - 0xdd0 | x10 | x8
  let mut v124: *mut i64; // stack - 0x868 | stack - 0xd90 | x8
  let mut v125: u64; // stack - 0xac0
  let mut v126: [u8; 16]; // q1 | stack - 0x980 | stack - 0xab8
  let mut v127: u64; // stack - 0xaa8
  let mut v128: u8; // stack - 0xaa0 | w9
  let mut v129: i64; // stack - 0xa9f | x10
  let mut v130: i64; // stack - 0xa97 | x11
  let mut v131: i32; // stack - 0xa8f | w14 | w8
  let mut v132: *mut [u8; 16]; // stack - 0x868 | stack - 0x870 | stack - 0xa80 | x19 | x8
  let mut v133: i64; // stack - 0x860 | stack - 0xa78 | x10 | x20 | x26 | x8
  let mut v134: i64; // stack - 0x830 | stack - 0x860 | stack - 0xa40 | stack - 0xa60 | x20 | x8
  let mut v135: [u8; 16]; // q1 | stack - 0x830 | stack - 0xa40 | stack - 0xa60 | x8
  let mut v136: *mut u64; // d0 | stack - 0xa30 | x19
  let mut v137: *mut u64; // q0 | stack - 0xa28 | x21
  let mut v138: [u8; 16]; // d0 | q0 | stack - 0x3b0 | stack - 0x458 | stack - 0x870 | stack - 0x9c0
  let mut v139: *mut u64; // d1 | q0 | stack - 0x3a0 | stack - 0x890 | stack - 0x9b0
  let mut v140: *mut [u8; 16]; // d1 | q1 | stack - 0x398 | stack - 0x888 | stack - 0x9a8
  let mut v141: *mut i64; // q1 | stack - 0x390 | stack - 0x880 | stack - 0x9a0 | x8 | x9
  let mut v142: u64; // d0 | q0 | stack - 0x428 | stack - 0x988 | stack - 0xac0
  let mut v143: u64; // q0 | stack - 0x420 | stack - 0x980
  let mut v144: u64; // stack - 0x418 | stack - 0x978
  let mut v145: u64; // stack - 0x410 | stack - 0x970 | stack - 0xaa8 | x8
  let mut v146: u64; // stack - 0x960 | stack - 0xdd0 | x8
  let mut v147: u8; // stack - 0x850 | stack - 0x958 | stack - 0xe38 | w24 | w28 | w8
  let mut v148: u32; // stack - 0x957 | stack - 0xe28 | w11 | w19
  let mut v149: u16; // stack - 0x84b | stack - 0x953 | stack - 0xe30 | w13 | w27
  let mut v150: u8; // stack - 0x849 | stack - 0x951 | stack - 0xe2c | w12 | w22
  let mut v151: i64; // stack - 0x210 | stack - 0x950 | stack - 0xe48 | x24 | x25
  let mut v152: *mut [u8; 16]; // stack - 0x208 | stack - 0x948 | stack - 0xdc0 | x19 | x22 | x8
  let mut v153: u8; // stack - 0x200 | stack - 0x940 | stack - 0xe38 | w24
  let mut v154: u32; // stack - 0x93f | w21
  let mut v155: u16; // stack - 0x93b
  let mut v156: u8; // stack - 0x939 | w8
  let mut v157: *mut [u8; 16]; // d1 | stack - 0x858 | stack - 0x938 | x20
  let mut v158: u64; // d0 | stack - 0x4e0 | stack - 0x930
  let mut v159: u64; // q0 | stack - 0x4d8 | stack - 0x928
  let mut v160: u64; // d1 | stack - 0x4d0 | stack - 0x920
  let mut v161: u64; // q1 | stack - 0x4c8 | stack - 0x918
  let mut v162: i64; // d0 | stack - 0x4c0 | stack - 0x830 | stack - 0x910
  let mut v163: u64; // q0 | stack - 0x4b8 | stack - 0x828 | stack - 0x908
  let mut v164: u64; // stack - 0x4b0 | stack - 0x820 | stack - 0x900 | x8 | x9
  let mut v165: *mut [u8; 16]; // stack - 0x3e0 | stack - 0x8f8 | x22
  let mut v166: [u8; 16]; // q0 | stack - 0x480 | stack - 0x8f0
  let mut v167: u64; // q0 | stack - 0x8c8
  let mut v168: u64; // q0 | stack - 0x898 | stack - 0x9b8
  let mut v169: *mut u64; // d1 | stack - 0x3a0 | stack - 0x890 | stack - 0x9b0
  let mut v170: *mut [u8; 16]; // q1 | stack - 0x398 | stack - 0x888 | stack - 0x9a8
  let mut v171: *mut i64; // stack - 0x390 | stack - 0x880 | stack - 0x9a0 | x8 | x9
  let mut v172: u8; // stack - 0x200 | stack - 0x860
  let mut v173: [u8; 7]; // stack - 0x1ff | stack - 0x85f
  let mut v174: u32; // stack - 0x1f4 | stack - 0x854
  let mut v175: u32; // stack - 0x1f0 | stack - 0x84f | stack - 0x850 | stack - 0x958 | stack - 0xe38 | w24 | w28 | w8
  let mut v176: u8; // stack - 0x84c
  let mut v177: u16; // stack - 0x84b | stack - 0xe30 | w13 | w27
  let mut v178: u8; // stack - 0x849 | stack - 0xe2c | w12 | w22
  let mut v179: *mut [u8; 16]; // d0 | d1 | stack - 0x848 | stack - 0x858 | stack - 0x938 | x20 | x27 | x8
  let mut v180: i64; // d0 | stack - 0x830 | stack - 0xa40 | stack - 0xa60 | x20 | x27 | x8
  let mut v181: u64; // q0 | stack - 0x828
  let mut v182: u64; // stack - 0x820 | x8
  let mut v183: u64; // stack - 0x218 | stack - 0x6c0 | stack - 0x6d0 | x0 | x24
  let mut v184: u64; // stack - 0x6c8 | x1 | x22
  let mut v185: u64; // stack - 0x218 | stack - 0x6c0 | stack - 0x6d0 | x0 | x24
  let mut v186: *mut u64; // q0 | stack - 0x3a0 | stack - 0x538
  let mut v187: *mut u64; // q0 | stack - 0x508
  let mut v188: [u8; 16]; // d1 | q0 | q1 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x4d0 | stack - 0x838 | stack - 0x840 | x19 | x20 | x26 | x8 | x9
  let mut v189: i64; // d0 | d1 | stack - 0x1b8 | stack - 0x4c0 | stack - 0x830
  let mut v190: u64; // q0 | q1 | stack - 0x1b0 | stack - 0x4b8 | stack - 0x828
  let mut v191: u64; // d0 | d1 | stack - 0x1a8 | stack - 0x4b0 | stack - 0x820 | x8 | x9
  let mut v192: i64; // q0 | q1 | stack - 0x1a0 | stack - 0x340 | stack - 0x4a8 | x8
  let mut v193: u64; // d0 | stack - 0x198 | stack - 0x4a0
  let mut v194: u64; // q0 | stack - 0x190 | stack - 0x498
  let mut v195: u64; // d1 | stack - 0x188 | stack - 0x490
  let mut v196: u64; // q1 | stack - 0x180 | stack - 0x488
  let mut v197: u64; // d1 | stack - 0x3c8 | stack - 0x470
  let mut v198: u64; // q1 | stack - 0x1f0 | stack - 0x3c0 | stack - 0x468 | x8
  let mut v199: *mut i64; // q1 | stack - 0x438 | stack - 0x9a0 | x9
  let mut v200: u64; // d0 | stack - 0x428 | stack - 0x988
  let mut v201: u64; // q0 | stack - 0x420 | stack - 0x980
  let mut v202: u64; // stack - 0x418 | stack - 0x978
  let mut v203: u64; // stack - 0x410 | stack - 0x970 | x8
  let mut v204: *mut u64; // q0 | stack - 0x3f8 | stack - 0x9b0
  let mut v205: *mut [u8; 16]; // d1 | stack - 0x3f0 | stack - 0x9a8
  let mut v206: *mut i64; // q1 | stack - 0x3e8 | stack - 0x9a0 | x8 | x9
  let mut v207: u64; // d0 | stack - 0x3d8 | stack - 0x428 | stack - 0x988
  let mut v208: u64; // q0 | stack - 0x3d0 | stack - 0x420 | stack - 0x980
  let mut v209: u64; // d1 | stack - 0x3c8 | stack - 0x418 | stack - 0x978
  let mut v210: u64; // q1 | stack - 0x1f0 | stack - 0x3c0 | stack - 0x410 | stack - 0x970 | x8
  let mut v211: *mut u64; // d1 | q0 | stack - 0x3a0 | stack - 0x508 | stack - 0x538 | stack - 0x890 | stack - 0x9b0 | x19 | x22 | x28
  let mut v212: *mut [u8; 16]; // q1 | stack - 0x398 | stack - 0x888 | stack - 0x9a8 | x8
  let mut v213: *mut i64; // d0 | stack - 0x1f0 | stack - 0x390 | stack - 0x880 | stack - 0x9a0 | x8 | x9
  let mut v214: [u8; 16]; // d0 | q0 | q1 | stack - 0x1d0 | stack - 0x1d8 | stack - 0x370 | stack - 0x378 | stack - 0x4e0
  let mut v215: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x360 | stack - 0x368 | stack - 0x4d0 | x8
  let mut v216: i64; // d0 | d1 | q1 | stack - 0x1b8 | stack - 0x358 | stack - 0x4c0
  let mut v217: u64; // d0 | q0 | q1 | stack - 0x1b0 | stack - 0x350 | stack - 0x4b8
  let mut v218: u64; // d0 | q0 | stack - 0x1a8 | stack - 0x348 | stack - 0x4b0
  let mut v219: u64; // d0 | q1 | stack - 0x198 | stack - 0x338 | stack - 0x4a0
  let mut v220: u64; // d0 | q0 | stack - 0x190 | stack - 0x330 | stack - 0x498
  let mut v221: [u8; 16]; // d0 | q0 | q2 | stack - 0x180 | stack - 0x188 | stack - 0x320 | stack - 0x328 | stack - 0x488 | stack - 0x490 | x8
  let mut v222: [u8; 7]; // stack - 0x1ff
  let mut v223: u32; // stack - 0x1f0
  let mut v224: u32; // stack - 0x1ec
  let mut v225: u8; // stack - 0x1e8
  let mut v226: [u8; 7]; // stack - 0x1e7
  let mut v227: i64; // d1 | stack - 0x1e0 | stack - 0x380 | stack - 0xdf8 | x22 | x27 | x8
  let mut v228: u64; // d0 | q1 | stack - 0x1d8 | stack - 0x378
  let mut v229: u64; // d0 | q0 | stack - 0x1d0 | stack - 0x370
  let mut v230: u64; // d0 | q0 | stack - 0x1c8 | stack - 0x368
  let mut v231: u64; // d1 | q0 | stack - 0x1c0 | stack - 0x360
  let mut v232: i64; // d0 | q1 | stack - 0x1b8 | stack - 0x358
  let mut v233: u64; // d0 | q0 | stack - 0x1b0 | stack - 0x350
  let mut v234: u64; // d0 | d1 | q0 | stack - 0x1a8 | stack - 0x348
  let mut v235: i64; // d1 | q0 | q1 | stack - 0x1a0 | stack - 0x340
  let mut v236: u64; // d0 | q1 | stack - 0x198 | stack - 0x338
  let mut v237: u64; // d0 | q0 | stack - 0x190 | stack - 0x330
  let mut v238: u64; // d0 | d1 | q0 | stack - 0x188 | stack - 0x328
  let mut v239: u64; // q0 | q1 | stack - 0x180 | stack - 0x320 | x8
  
  v81 = a6 == 0x18;
  if 0x19 <= a6 {
    v81 = 0x2;
  }
  __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(&mut v44,a0);
  v103 = 0x8 as *mut [u8; 16];
  v46 = 0;
  v132 = 0x8 as *mut [u8; 16];
  v133 = 0;
  if *((a2 as i64 + 0x28) as *mut i64) != 0 { // branch-flip
    v117 = 0;
    v107 = *((a2 as i64 + 0x28) as *mut i64) << 5;
    v85 = (*((a2 as i64 + 0x20) as *mut i64) + 0x10) as *mut u64;
    v103 = 0x8 as *mut [u8; 16];
    loop {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE36aliases_between_equal_visible_rangesB1q_B1q_EB8_(v45,a5,*v85,v85[1],a4,v85[-2],v85[-1]);
      v105 = v211;
      v89 = v45._0_8_;
      v86 = v45._8_8_;
      if v45._0_8_ == -1 {
        v66 = 0x29 as *mut [u8; 16];
        v50._0_8_ = 0x1091dcca1;
        v222 = SUB167(v45._0_16_,9);
        v60 = SUB161(v45._0_16_,8);
        v51._0_8_ = 0xffffffffffffffff;
        v103 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(v50,v51) as *mut [u8; 16];
        /* kuna: unstructured goto to label_105d9ad88 */ panic!("kuna: unstructured goto to label_105d9ad88");
      }
      if v211 <= ((v46 - v117) as *mut u64) { // branch-flip
        if v211 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105d99164 */ panic!("kuna: unstructured goto to label_105d99164");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v46,v117,v211,8,0x78);
        v103 = v132;
        v117 = v133;
// label_105d99164:
        memcpy((v103 as i64 + v117 * 0x78) as *mut u64,v86 as *mut (),v105 as i64 * 0x78);
      }
      v117 += v105 as i64;
      v133 = v117;
      if v89 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v89 * 0x78,8);
      }
      v85 = &mut v85[4];
      v107 -= 0x20;
      if !(v107 != 0) {
        break;
      }
    }
  }
  else {
    v117 = 0;
  }
  if *((a2 as i64 + 0x58) as *mut u8) == b'\0' {
    v107 = *((a2 as i64 + 0x10) as *mut i64);
    /* kuna: unstructured goto to label_105d99270 */ panic!("kuna: unstructured goto to label_105d99270");
  }
  if *((a2 as i64 + 0x58) as *mut u8) != 0x2 {
    v111 = *((a2 as i64 + 8) as *mut *mut [u8; 16]);
    v107 = *((a2 as i64 + 0x10) as *mut i64);
    /* kuna: unstructured goto to label_105d99b00 */ panic!("kuna: unstructured goto to label_105d99b00");
  }
  v107 = *((a2 as i64 + 0x10) as *mut i64);
  if v107 == 0 {
    /* kuna: unstructured goto to label_105d9a608 */ panic!("kuna: unstructured goto to label_105d9a608");
  }
  v105 = &mut v46;
  v111 = *((a2 as i64 + 8) as *mut *mut [u8; 16]);
  if v128 == 0x1 {
    if (((*((a4 as i64 + 0x310) as *mut u8) & 1 != 0 && ((v129 == *((a4 as i64 + 0x311) as *mut i64) && v130 == *((a4 as i64 + 0x319) as *mut i64)) && v131 == *((a4 as i64 + 0x321) as *mut i32))) && (*((a5 as i64 + 0x310) as *mut u8) & 1 != 0)) && ((v129 == *((a5 as i64 + 0x311) as *mut i64) && v130 == *((a5 as i64 + 0x319) as *mut i64)) && v131 == *((a5 as i64 + 0x321) as *mut i32))) {
      /* kuna: unstructured goto to label_105d99dcc */ panic!("kuna: unstructured goto to label_105d99dcc");
    }
    /* kuna: unstructured goto to label_105d9927c */ panic!("kuna: unstructured goto to label_105d9927c");
  }
  if (*((a4 as i64 + 0x310) as *mut u8) & 1 != 0 || (*((a5 as i64 + 0x310) as *mut u8) & 1 != 0)) {
    /* kuna: unstructured goto to label_105d9927c */ panic!("kuna: unstructured goto to label_105d9927c");
  }
// label_105d99dcc:
  if v57[0] == 0 {
    v51._0_8_ = 1;
    if v124 == core::ptr::null_mut__ {
      v51._0_8_ = 2;
    }
// label_105d99f48:
    v52 = 0;
    v173 = ((&mut v44 as u64) >> 8) as [u8; 7];
    v172 = &mut v44 as u8;
    v67 = v124 as *mut [u8; 16];
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(v51);
    memcpy(v50,v51,0x120);
    loop {
      if ((v74 as u32 == 0 || (v96 = *(&mut (&mut v60)[(v74 as u32) as u64 * 0x10] as *mut *mut i64), *v96 != 1)) || (v98 = (&mut v74)[(v74 as u32) as u64 * 2], *(&mut v96[0x43] as *mut u32) <= v98)) {
        v96 = *((a4 as i64 + 0x20) as *mut *mut i64);
        if *((a4 as i64 + 8) as *mut i64) != 0 { // branch-flip
          if v96 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105d9b648 */ panic!("kuna: unstructured goto to label_105d9b648");
          }
          v51._0_8_ = 0;
          v96 = (a4 as i64 + 8) as *mut i64;
        }
        else {
          v51._0_8_ = 1;
          if v96 == core::ptr::null_mut__ {
            v51._0_8_ = 2;
          }
        }
        v52 = 0;
        v173 = ((a4 as u64) >> 8) as [u8; 7];
        v172 = a4 as u8;
        v67 = v96 as *mut [u8; 16];
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(v51);
        memcpy(v50,v51,0x120);
        /* kuna: unstructured goto to label_105d9a558 */ panic!("kuna: unstructured goto to label_105d9a558");
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextB18_(v50);
      if !(v96[v98 * 0xd + 0x44] == 0) {
        break;
      }
    }
    /* kuna: unstructured goto to label_105d9927c */ panic!("kuna: unstructured goto to label_105d9927c");
  }
  if v124 == core::ptr::null_mut__ {
    v51._0_8_ = 0;
    v124 = v57;
    /* kuna: unstructured goto to label_105d99f48 */ panic!("kuna: unstructured goto to label_105d99f48");
  }
// label_105d9b648:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
  v104 = v103;
// label_105d9b660:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v105);
// label_105d9b66c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  /* kuna: unstructured goto to label_105d9b678 */ panic!("kuna: unstructured goto to label_105d9b678");
  while  {
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE4nextB18_(v50);
    v96[v98 * 0xd + 0x44] == 0
  } {
// label_105d9a558:
    if ((v74 as u32 == 0 || (v96 = *(&mut (&mut v60)[(v74 as u32) as u64 * 0x10] as *mut *mut i64), *v96 != 1)) || (v98 = (&mut v74)[(v74 as u32) as u64 * 2], *(&mut v96[0x43] as *mut u32) <= v98)) {
      if ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22has_unbounded_fragmentB7_(a5) & 1 == 0 && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22has_unbounded_fragmentB7_(v61) & 1 == 0)) && ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22has_unbounded_fragmentB7_(a4 as i64 + 0x118) & 1 == 0 && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22has_unbounded_fragmentB7_(a5 as i64 + 0x118) & 1 == 0)))) {
        v97 = 0;
        /* kuna: unstructured goto to label_105d9a5e8 */ panic!("kuna: unstructured goto to label_105d9a5e8");
      }
      break;
    }
  }
  /* kuna: unstructured goto to label_105d9927c */ panic!("kuna: unstructured goto to label_105d9927c");
// label_105d9a464:
  v110 = core::ptr::null_mut__;
  v105 = v106;
  /* kuna: unstructured goto to label_105d9a0d4 */ panic!("kuna: unstructured goto to label_105d9a0d4");
  while  {
    v88 = &mut (*v111)[v97];
    v97 += 0x38;
    *v88 == b'\0'
  } {
// label_105d9a5e8:
    if v107 * 0x38 == v97 {
      if v117 == 0 {
        /* kuna: unstructured goto to label_105d99b00 */ panic!("kuna: unstructured goto to label_105d99b00");
      }
      v117 *= 0x78;
      v102 = (v103[3] as i64 + 9) as *mut i32;
      /* kuna: unstructured goto to label_105d9b2a4 */ panic!("kuna: unstructured goto to label_105d9b2a4");
    }
  }
// label_105d99270:
  if v107 == 0 {
// label_105d9a608:
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesNtNtB8_7storage16StorageAllocatorEB8_(&mut v44,a5);
    v67 = v132;
    v51._0_8_ = v46 as [u8; 8];
// label_105d9a618:
    v173 = ((v133 as u64) >> 8) as [u8; 7];
    v172 = v133 as u8;
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEEB8_(&mut v44,v51);
    /* kuna: unstructured goto to label_105d9a634 */ panic!("kuna: unstructured goto to label_105d9a634");
  }
  v111 = *((a2 as i64 + 8) as *mut *mut [u8; 16]);
// label_105d9927c:
  __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30join_distinct_merge_insertionsNtNtB8_7storage16StorageAllocatorEB8_(&mut v44,a5);
  v104 = (v107 << 5) as *mut [u8; 16];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v117 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v104,8);
  if v117 == 0 {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v104); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v67 = v117 as *mut [u8; 16];
  v51._0_8_ = v107 as [u8; 8];
  v174 = 0;
  v52 = 0;
  v173 = 0;
  v172 = b'\0';
  v91 = (v111 as i64 + v107 * 0x38) as *mut [u8; 16];
  v178 = 0;
  v177 = 0;
  v176 = 0;
  v175 = 8;
  v179 = core::ptr::null_mut__;
  v110 = 0x48 as *mut u64;
  v53 = 0;
  v73 = 8;
  v180 = 0;
  v48 = core::ptr::null_mut__;
  v103 = v111;
  v114 = core::ptr::null_mut__;
// label_105d99314:
  loop {
    v47 = core::ptr::null_mut__;
    v68._0_16_ = ZEXT816(8);
    v100 = &mut v111[3][8] as *mut [u8; 16];
    v49._0_16_ = ZEXT816(8) << 0x40;
    v28._8_8_ = 0;
    v28._0_8_ = v188._8_8_;
    v188._0_16_ = v28._0_16_ << 0x40;
    if (*v111)[0] == 0x1 {
      v48 = &mut v114[1];
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v47);
      *(v68._0_8_ as *mut u8) = 0xff;
      *((v68._0_8_ + 8) as *mut u64) = 0;
      *((v68._0_8_ + 0x10) as *mut u8) = 0;
      *((v68._0_8_ + 0x40) as *mut u8) = 2;
      v68._8_8_ = 1;
      v98 = *(&mut (*v103)[8] as *mut u64);
      v122 = *(v103[1] as *mut u64);
      v82 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a4,1,v98,v122,a1,&mut v48,&mut v47,v49) as *mut [u8; 16];
      if v82 == core::ptr::null_mut__ {
        v82 = v48;
        v89 = v68._8_8_;
        v111 = v68._8_8_ as *mut [u8; 16];
        if (*v103)[1] & 1 != 0 {
          if v68._8_8_ as *mut [u8; 16] == v47 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v47);
          }
          v92 = (v68._0_8_ + v89 * 0x48) as *mut u8;
          *v92 = 0xff;
          v48 = (*v82 as i64 + 1) as *mut [u8; 16];
          *(&mut v92[8] as *mut u64) = 0;
          v92[0x10] = 4;
          v92[0x40] = 2;
          v111 = ((v89 as *mut u64) as i64 + 1) as *mut [u8; 16];
          v68._8_8_ = v111 as u64;
        }
        v48 = (*v48 as i64 + 0xd) as *mut [u8; 16];
        if v111 == v47 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v47);
        }
        v92 = (v68._0_8_ + v111 as i64 * 0x48) as *mut u8;
        *v92 = 0xff;
        *(&mut v92[8] as *mut u64) = 0;
        v92[0x10] = 1;
        v92[0x40] = 2;
        v68._8_8_ = *v111 as i64 + 1;
        v82 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a3,0,*(&mut v103[1][8] as *mut u64),*(v103[2] as *mut u64),a1,&mut v48,&mut v47,v49) as *mut [u8; 16];
        if v82 == core::ptr::null_mut__ {
          v82 = v48;
          v89 = v68._8_8_;
          v111 = v68._8_8_ as *mut [u8; 16];
          if (*v103)[2] & 1 != 0 {
            if v68._8_8_ as *mut [u8; 16] == v47 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v47);
            }
            v92 = (v68._0_8_ + v89 * 0x48) as *mut u8;
            *v92 = 0xff;
            v48 = (*v82 as i64 + 1) as *mut [u8; 16];
            *(&mut v92[8] as *mut u64) = 0;
            v92[0x10] = 4;
            v92[0x40] = 2;
            v111 = ((v89 as *mut u64) as i64 + 1) as *mut [u8; 16];
            v68._8_8_ = v111 as u64;
          }
          v48 = (*v48 as i64 + 8) as *mut [u8; 16];
          if v111 == v47 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v47);
          }
          v92 = (v68._0_8_ + v111 as i64 * 0x48) as *mut u8;
          *v92 = 0xff;
          *(&mut v92[8] as *mut u64) = 0;
          v92[0x10] = 2;
          v92[0x40] = 2;
          v68._8_8_ = *v111 as i64 + 1;
          v82 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a5,2,*(&mut v103[2][8] as *mut u64),*(v103[3] as *mut u64),a1,&mut v48,&mut v47,v49) as *mut [u8; 16];
          if v82 == core::ptr::null_mut__ {
            v111 = v48;
            v89 = v68._8_8_;
            v104 = v68._8_8_ as *mut [u8; 16];
            if (*v103)[3] & 1 != 0 {
              if v68._8_8_ as *mut [u8; 16] == v47 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v47);
              }
              v92 = (v68._0_8_ + v89 * 0x48) as *mut u8;
              *v92 = 0xff;
              v48 = (*v111 as i64 + 1) as *mut [u8; 16];
              *(&mut v92[8] as *mut u64) = 0;
              v92[0x10] = 4;
              v92[0x40] = 2;
              v104 = ((v89 as *mut u64) as i64 + 1) as *mut [u8; 16];
              v68._8_8_ = v104 as u64;
            }
            v48 = (v48[1] as i64 + 1) as *mut [u8; 16];
            if v104 == v47 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v47);
            }
            v92 = (v68._0_8_ + v104 as i64 * 0x48) as *mut u8;
            *v92 = 0xff;
            *(&mut v92[8] as *mut u64) = 0;
            v92[0x10] = 3;
            v92[0x40] = 2;
            v68._8_8_ = *v104 as i64 + 1;
            v117 = CONCAT71(v173,v172);
            /* kuna: unstructured goto to label_105d995a0 */ panic!("kuna: unstructured goto to label_105d995a0");
          }
        }
      }
// label_105d9ac68:
      if v188._0_8_ != 0 {
        v85 = (v49._8_8_ + 0x18) as *mut u64;
        v117 = v188._0_8_;
        loop {
          v96 = *v85 as *mut i64;
          if v96 != core::ptr::null_mut__ {
            v107 = *v96;
            *v96 = v107 + -1;
            LORelease();
            if v107 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v85);
            }
          }
          v85 = &mut v85[0xf];
          v117 -= 1;
          if !(v117 != 0) {
            break;
          }
        }
      }
      if v49._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49._8_8_,v49._0_8_ * 0x78,8);
      }
      if v47 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68._0_8_,v47 as i64 * 0x48,8);
      }
      if v51._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,(v51._0_8_ as i64) << 5,8);
      }
      if CONCAT44(v174,v52) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v178,CONCAT25(v177,CONCAT14(v176,v175))),CONCAT44(v174,v52) * 0x48,8);
      }
      if v180 != 0 {
        v85 = (v73 + 0x18) as *mut u64;
        v117 = v180;
        loop {
          v96 = *v85 as *mut i64;
          if v96 != core::ptr::null_mut__ {
            v107 = *v96;
            *v96 = v107 + -1;
            LORelease();
            if v107 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v85);
            }
          }
          v85 = &mut v85[0xf];
          v117 -= 1;
          if !(v117 != 0) {
            break;
          }
        }
      }
      if v53 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v53 * 0x78,8);
      }
      /* kuna: unstructured goto to label_105d9ad84 */ panic!("kuna: unstructured goto to label_105d9ad84");
    }
    v82 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a5,2,*(&mut v103[1][8] as *mut u64),*(v103[2] as *mut u64),a1,&mut v48,&mut v47,v49) as *mut [u8; 16];
    if v82 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105d9ac68 */ panic!("kuna: unstructured goto to label_105d9ac68");
    }
    v98 = *(&mut (*v103)[8] as *mut u64);
    v122 = *(v103[1] as *mut u64);
    v117 = CONCAT71(v173,v172);
// label_105d995a0:
    if (v117 != 0 && (v98 < *((v67 as i64 + v117 * 0x20 + -0x18) as *mut u64))) {
      v82 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InvalidWorktreeMergeE4fromB1n_(a1) as *mut [u8; 16];
      /* kuna: unstructured goto to label_105d9ac68 */ panic!("kuna: unstructured goto to label_105d9ac68");
    }
    if a6 == 0x18 {
      v108 = v114;
      v109 = v68._8_8_;
      v113 = v68._0_8_ as *mut [u8; 16];
      loop {
        v82 = 0x1091ddd20 as *mut [u8; 16];
        v118 = v109;
        if v109 != 1 { // branch-flip
          if v109 == 0 {
            break;
          }
          v118 = 1;
          v88 = &mut v113[8][8];
          loop {
            v93 = &mut v88[0x48];
            if v88[-0x48] != 0x2 || *v88 != 0x2 {
              /* kuna: unstructured goto to label_105d99658 */ panic!("kuna: unstructured goto to label_105d99658");
            }
            v118 += 1;
            v88 = v93;
            if !(v109 != v118) {
              break;
            }
          }
          v118 = v109;
        }
        else {
// label_105d99658:
          if v109 < v118 {
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_mid___lencalled__Result::unwrap____on_an__Err__valueretained_insertion_range_splits_a_UTF_8_characterretained_insertion_ranges_must_be_ordered__disjoint__and_within_the_payloadcaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagea_complete_insertion_payload_must_be_retainablesparse_overlay_patch_addresses_past_its_base_overlay_s_visible_extentunbounded_sparse_overlay_base_run_is_not_the_final_runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position_,0x13,0x10993beb0);
            /* kuna: unstructured goto to label_105d99ce0 */ panic!("kuna: unstructured goto to label_105d99ce0");
          }
        }
        v82 = (v113 as i64 + v118 * 0x48) as *mut [u8; 16];
        if v113[4][0] == 0x2 {
          v66 = v82;
          v50._0_8_ = v113 as [u8; 8];
          v222 = 0;
          v60 = b'\0';
          v224 = 0;
          v223 = 0;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VechEINtB2_12SpecFromIterhINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtB1q_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb13worktree_text17PlannedMergeChunkENtNtNtB1q_3str4iter5BytesNCINvMsk_B2G_NtB2G_21WorktreeTextMergePlan10from_hunksNtNtB2I_7storage16StorageAllocatorB4U_B4U_B4U_Es0_0EE9from_iterB2I_(v45,v50);
          v105 = v211;
          v111 = v45._8_8_ as *mut [u8; 16];
          if v211 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v105,1) as *mut u64;
            if v83 == 0 {
              /* kuna: unstructured goto to label_105d9b660 */ panic!("kuna: unstructured goto to label_105d9b660");
            }
            memcpy(v83 as *mut (),v111,v105 as u64);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v103 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
          }
          else {
            v83 = 1;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v103 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
          }
          if v103 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
            /* kuna: unstructured goto to label_105d99ea8 */ panic!("kuna: unstructured goto to label_105d99ea8");
          }
          v121._8_8_ = 1;
          v121._0_8_ = 1;
          *v103 = v121._0_16_;
          *(v103[1] as *mut *mut u64) = v105;
          *(&mut v103[1][8] as *mut [u8; 8]) = v83;
          *(v103[2] as *mut *mut u64) = v105;
          *(&mut v103[2][8] as *mut u64) = 0;
          v104 = v188._0_8_ as *mut [u8; 16];
          if v188._0_8_ == v49._0_8_ {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v49);
          }
          v94 = (v49._8_8_ + v104 as i64 * 0x78) as *mut u64;
          *v94 = v108 as u64;
          v94[1] = v108 as u64;
          v94[2] = v105 as u64;
          v94[3] = v103 as u64;
          v29._0_16_ = *a1;
          v28._0_16_ = a1[1];
          *(&mut v94[4] as *mut [u8; 16]) = v29._0_16_;
          *(&mut v94[6] as *mut [u8; 16]) = v28._0_16_;
          *(&mut v94[8] as *mut u8) = 0;
          *(&mut v94[9] as *mut [u8; 16]) = v29._0_16_;
          *(&mut v94[0xb] as *mut [u8; 16]) = v28._0_16_;
          *(&mut v94[0xd] as *mut u8) = 0;
          *(&mut v94[0xe] as *mut u16) = 1;
          v188._0_8_ = (v104 as *mut u64) as i64 + 1;
          if v45._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v45._0_8_,1);
          }
        }
        v117 = 0;
        v107 = 0;
        v109 -= v118;
        v111 = &mut v113[4];
        loop {
          v7 = (*v111)[0] - 2;
          if ((*v111)[0] as u8) <= 1 {
            v7 = 1;
          }
          if 2 <= v7 { // branch-flip
            v96 = (v113 as i64 + v117 * 0x48 + 0x18) as *mut i64;
            if v7 != 2 {
              v96 = &mut v111[-3][8] as *mut i64;
            }
          }
          else if v7 != 0 { // branch-flip
            v96 = (v113 as i64 + v117 * 0x48 + 0x10) as *mut i64;
          }
          else {
            v96 = ((v111[-3][0] as u8) as u64 * 8 + 0x1091ddd20) as *mut i64;
          }
          v107 = *v96 + v107;
          v117 += 1;
          v111 = &mut v111[4][8] as *mut [u8; 16];
          v118 -= 1;
          if !(v118 != 0) {
            break;
          }
        }
        v108 = (*v108 as i64 + v107) as *mut [u8; 16];
        v113 = v82;
      }
    }
    v111 = v100;
    v103 = v100;
    if v81 != b'\0' {
// label_105d997f8:
      v104 = v48;
      v117 = CONCAT71(v173,v172);
      if v117 as [u8; 8] == v51._0_8_ {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v51);
      }
      v82 = v47;
      v105 = (v67 as i64 + v117 * 0x20) as *mut u64;
      *v105 = v98;
      v105[1] = v122;
      v105[2] = v114 as u64;
      v105[3] = v104 as u64;
      v173 = (((v117 + 1) as u64) >> 8) as [u8; 7];
      v172 = (v117 + 1) as u8;
      v89 = v68._0_8_;
      v86 = v68._8_8_;
      if (v68._8_8_ as u64) <= ((CONCAT44(v174,v52) - v179 as i64) as u64) { // branch-flip
        v114 = v179;
        if v68._8_8_ != 0 {
          /* kuna: unstructured goto to label_105d9985c */ panic!("kuna: unstructured goto to label_105d9985c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v52,v179,v68._8_8_,8,0x48);
// label_105d9985c:
        v114 = v179;
        memcpy((CONCAT17(v178,CONCAT25(v177,CONCAT14(v176,v175))) + v179 as i64 * 0x48) as *mut (),v89 as *mut (),v86 * 0x48);
      }
      v179 = (*v114 as i64 + v86) as *mut [u8; 16];
      if v82 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v82 as i64 * 0x48,8);
      }
      v86 = v49._8_8_;
      v89 = v49._0_8_;
      v42 = v188._0_8_;
      if (v188._0_8_ as u64) <= ((v53 - v180) as u64) { // branch-flip
        v117 = v180;
        if v188._0_8_ != 0 {
          /* kuna: unstructured goto to label_105d998b8 */ panic!("kuna: unstructured goto to label_105d998b8");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v53,v180,v188._0_8_,8,0x78);
// label_105d998b8:
        v117 = v180;
        memcpy((v73 + v180 * 0x78) as *mut (),v86 as *mut (),v42 * 0x78);
      }
      v180 = v117 + v42;
      if v89 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v89 * 0x78,8);
      }
      v114 = v104;
      if v100 == v91 {
        break;
      }
      /* kuna: unstructured goto to label_105d99314 */ panic!("kuna: unstructured goto to label_105d99314");
    }
    v117 = v188._0_8_ * 0x78;
    v85 = v49._8_8_ as *mut u64;
    loop {
      v95 = v85;
      if v117 == 0 {
        /* kuna: unstructured goto to label_105d997f8 */ panic!("kuna: unstructured goto to label_105d997f8");
      }
      v117 -= 0x78;
      v85 = &mut v95[0xf];
      if !(*(&mut v95[0xe] as *mut u8) & 1 == 0) {
        break;
      }
    }
    v222 = ((v95[5] as u64) >> 8) as [u8; 7];
    v60 = v95[5] as u8;
    v29._0_16_ = *(&mut v95[6] as *mut [u8; 16]);
    v224 = SUB164(v29._0_16_,0xc);
    v223 = SUB164(v29._0_16_,8);
    v74._4_4_ = SUB164(v29._0_16_,4);
    v74._0_4_ = SUB164(v29._0_16_,0);
    v226 = ((v95[8] as u64) >> 8) as [u8; 7];
    v225 = v95[8] as u8;
    v66 = v95[4] as *mut [u8; 16];
    v50._0_8_ = *v95 as [u8; 8];
    v89 = v95[2];
    if __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30has_concurrent_alias_for_rangeNtNtB8_7storage16StorageAllocatorEB8_(&mut v44,v50,v89,a4) & 1 == 0 {
      /* kuna: unstructured goto to label_105d997f8 */ panic!("kuna: unstructured goto to label_105d997f8");
    }
    if v117 != 0 {
      v107 = 0;
      loop {
        v85 = (&mut v95[0xf] as i64 + v107) as *mut u64;
        if *(&mut v85[0xe] as *mut u8) == 0x1 {
          v222 = ((v85[5] as u64) >> 8) as [u8; 7];
          v60 = v85[5] as u8;
          v29._0_16_ = *(&mut v85[6] as *mut [u8; 16]);
          v224 = SUB164(v29._0_16_,0xc);
          v223 = SUB164(v29._0_16_,8);
          v74._4_4_ = SUB164(v29._0_16_,4);
          v74._0_4_ = SUB164(v29._0_16_,0);
          v226 = ((v85[8] as u64) >> 8) as [u8; 7];
          v225 = v85[8] as u8;
          v66 = v85[4] as *mut [u8; 16];
          v50._0_8_ = *v85 as [u8; 8];
          v89 = v85[2];
          if __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30has_concurrent_alias_for_rangeNtNtB8_7storage16StorageAllocatorEB8_(&mut v44,v50,v89,a4) == 0 {
            /* kuna: unstructured goto to label_105d997f8 */ panic!("kuna: unstructured goto to label_105d997f8");
          }
        }
        v107 += 0x78;
        if !(v117 != v107) {
          break;
        }
      }
    }
    v117 = CONCAT71(v173,v172);
    if v117 as [u8; 8] == v51._0_8_ {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v51);
    }
    v105 = (v67 as i64 + v117 * 0x20) as *mut u64;
    *v105 = v98;
    v105[1] = v122;
    v105[2] = v114 as u64;
    v105[3] = v114 as u64;
    v173 = (((v117 + 1) as u64) >> 8) as [u8; 7];
    v172 = (v117 + 1) as u8;
    v48 = v114;
    if v188._0_8_ != 0 {
      v85 = (v49._8_8_ + 0x18) as *mut u64;
      v117 = v188._0_8_;
      loop {
        v96 = *v85 as *mut i64;
        if v96 != core::ptr::null_mut__ {
          v107 = *v96;
          *v96 = v107 + -1;
          LORelease();
          if v107 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v85);
          }
        }
        v85 = &mut v85[0xf];
        v117 -= 1;
        if !(v117 != 0) {
          break;
        }
      }
    }
    if v49._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49._8_8_,v49._0_8_ * 0x78,8);
    }
    if v47 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68._0_8_,v47 as i64 * 0x48,8);
    }
    v104 = v114;
    if !(v100 != v91) {
      break;
    }
  }
  v103 = v179;
  v29._0_16_ = v51._0_16_;
  v110 = CONCAT71(v173,v172) as *mut u64;
  v122 = CONCAT44(v174,v52);
  v111 = CONCAT17(v178,CONCAT25(v177,CONCAT14(v176,v175))) as *mut [u8; 16];
  v62._8_8_ = v73;
  v62._0_8_ = v53;
  v135._0_8_ = v180;
  v82 = v67;
  if v51._0_8_ == 0xffffffffffffffff {
// label_105d9ad84:
    v103 = v82;
    /* kuna: unstructured goto to label_105d9ad88 */ panic!("kuna: unstructured goto to label_105d9ad88");
  }
  v134 = v180;
  v83 = v51._0_8_; // branch-flip
  v108 = v179;
  v113 = v67;
  v59._0_16_ = v62._0_16_;
  if v81 != b'\0' {
    v211 = v110;
    if a6 != 0x18 { // branch-flip
      v45._0_16_ = v51._0_16_;
      v50._0_16_ = *a1;
      v29._0_16_ = a1[1];
      v74._4_4_ = SUB164(v29._0_16_,0xc);
      v74._0_4_ = SUB164(v29._0_16_,8);
      v222 = SUB167(v29._0_16_,1);
      v60 = SUB161(v29._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE39apply_replayed_edit_with_payload_rangesNtNtB8_7storage16StorageAllocatorINtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB4a_EEEB8_(v51,&mut v44,v50,v45,a4);
      v10[1]._1_7_ = v173;
      v10[1]._0_1_ = v172;
      v12._4_4_ = v174;
      v12._0_4_ = v52;
      v12._8_4_ = v175;
      v12[0xc] = v176;
      v12._13_2_ = v177;
      v12[0xf] = v178;
      v10[0] = v67 as u64;
      v19._8_8_ = v53;
      v19._0_8_ = v179 as u64;
      if v51._0_4_ & 1 != 0 {
        v87 = v10;
        /* kuna: unstructured goto to label_105d9b26c */ panic!("kuna: unstructured goto to label_105d9b26c");
      }
      v82 = v10 as *mut [u8; 16];
// label_105d9a040:
      v135._0_16_ = v82[1];
      v105 = *(v82[2] as *mut *mut u64);
      v94 = *((v82[2] as i64 + 8) as *mut *mut u64);
      v136 = v105;
      v137 = v94;
      v62._0_16_ = *v82;
      v50._0_16_ = ZEXT816(8) << 0x40;
      v74._4_4_ = 0;
      v74._0_4_ = 0;
      v222 = 0;
      v60 = b'\0';
      v227 = 0;
      v224 = 0;
      v223 = 1;
      v226 = 0;
      v225 = 0;
      if v72 != core::ptr::null_mut__ { // branch-flip
        __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3newB7_(v51);
        v211 = CONCAT71(v173,v172) as *mut u64;
        v212 = CONCAT44(v174,v52) as *mut [u8; 16];
        v213 = CONCAT17(v178,CONCAT25(v177,CONCAT14(v176,v175))) as *mut i64;
        v45._0_16_ = v51._0_16_;
      }
      else {
        v30._8_8_ = 0;
        v30._0_8_ = v45._8_8_;
        v45._0_16_ = v30._0_16_ << 0x40;
      }
      if v103 != core::ptr::null_mut__ {
        v80 = 0;
        v94 = &mut v105[v94 as i64 * 2];
        v82 = v111;
        v98 = 0;
// label_105d9a0f4:
        v6 = v82[4][0];
        v7 = v6 - 2;
        if v6 <= 1 {
          v7 = 1;
        }
        if 2 <= v7 { // branch-flip
          v104 = &mut v82[1][8] as *mut [u8; 16];
        }
        else {
          v104 = &mut v82[1];
          if v7 == 0 {
            v104 = ((v82[1][0] as u8) as u64 * 8 + 0x1091ddd20) as *mut [u8; 16];
          }
        }
        v109 = *(*v104 as *mut u64) + v98;
        if CARRY8(*(*v104 as *mut u64),v98) {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v51);
          v88 = _merge_payload_length_overflowedaccepted_marker_range_splits_a_UTF_8_charactermerge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
          v89 = 0x1f;
          /* kuna: unstructured goto to label_105d9b4d4 */ panic!("kuna: unstructured goto to label_105d9b4d4");
        }
        if v80 {
          if v110 != core::ptr::null_mut__ {
            v118 = *v110;
            v106 = v105;
            if v109 > v118 {
              /* kuna: unstructured goto to label_105d9a178 */ panic!("kuna: unstructured goto to label_105d9a178");
            }
// label_105d9a0d0:
            v105 = v106;
          }
          /* kuna: unstructured goto to label_105d9a0d4 */ panic!("kuna: unstructured goto to label_105d9a0d4");
        }
        if v105 != v94 { // branch-flip
          v106 = &mut v105[2];
          v118 = *v105;
          v110 = v105;
          v105 = v106;
          if v118 >= v109 {
            /* kuna: unstructured goto to label_105d9a0d0 */ panic!("kuna: unstructured goto to label_105d9a0d0");
          }
// label_105d9a178:
          v90 = v98;
          if v98 <= v118 {
            v90 = v118;
          }
          v115 = v110[1];
          v99 = v109;
          if v115 <= v109 {
            v99 = v115;
          }
          v117 = v99 - v90;
          if v90 <= v99 && v117 != 0 {
            v90 -= v98;
            if v6 != 2 { // branch-flip
              v112 = (*v82)[0];
              if v112 != 0xff { // branch-flip
                if !CARRY8(*(&mut (*v82)[8] as *mut u64),v90) {
                  if v112 != b'\0' { // branch-flip
                    v84 = a4;
                    if v112 != 0x1 {
                      v84 = a5;
                    }
                  }
                  else {
                    v84 = a3;
                  }
                  v104 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB4_7storage16StorageAllocatorEB4_(v84,&mut v82[1],v90,v117,*(&mut (*v82)[8] as *mut u64) + v90,v50,v45) as *mut [u8; 16];
                  if v104 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105d9a2b0 */ panic!("kuna: unstructured goto to label_105d9a2b0");
                  }
                  /* kuna: unstructured goto to label_105d9b4e0 */ panic!("kuna: unstructured goto to label_105d9b4e0");
                }
// label_105d9b4bc:
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v51);
                v88 = _merge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
                v89 = 0x20;
              }
              else {
// label_105d9b4a0:
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v51);
                v88 = _merge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
                v89 = 0x17;
              }
            }
            else {
              v99 -= v98;
              if v90 <= v99 {
                v101 = *(((v82[1][0] as u8) as u64 * 8 + 0x1091ddd20) as *mut u64);
                if (v99 <= v101 && ((v107 = *(((v82[1][0] as u8) as u64 * 8 + 0x10993c038) as *mut i64), v90 == v101 || (((v118 <= v98 || (0xc0 <= *((v107 + v90) as *mut u8))) && ((v99 == v101 || (0xc0 <= *((v107 + v99) as *mut u8))))))))) {
                  v104 = __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v50,v107 + v90,v117) as *mut [u8; 16];
                  if v104 == core::ptr::null_mut__ {
                    if v45._0_8_ != 0 {
                      __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v51,v45._0_8_ + 0x28,*((v45._0_8_ + 0x20) as *mut u32),1);
                      __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceB7_(v45,v51._0_8_,v51._0_8_,v107 + v90,v117);
                    }
                    /* kuna: unstructured goto to label_105d9a2b0 */ panic!("kuna: unstructured goto to label_105d9a2b0");
                  }
                  /* kuna: unstructured goto to label_105d9b4e0 */ panic!("kuna: unstructured goto to label_105d9b4e0");
                }
              }
// label_105d9b3ec:
              __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v51);
              v88 = _accepted_marker_range_splits_a_UTF_8_charactermerge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
              v89 = 0x2e;
            }
// label_105d9b4d4:
            v104 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(v88,v89,v51) as *mut [u8; 16];
            /* kuna: unstructured goto to label_105d9b4e0 */ panic!("kuna: unstructured goto to label_105d9b4e0");
          }
// label_105d9a2b0:
          if v115 <= v109 { // branch-flip
            if v6 != 2 { // branch-flip
              loop {
                v106 = v105;
                if v106 == v94 {
                  /* kuna: unstructured goto to label_105d9a464 */ panic!("kuna: unstructured goto to label_105d9a464");
                }
                v118 = *v106;
                if v109 <= v118 {
                  break;
                }
                v90 = v98;
                if v98 <= v118 {
                  v90 = v118;
                }
                v99 = v106[1];
                v118 = v109;
                if v99 <= v109 {
                  v118 = v99;
                }
                if v90 <= v118 && v118 - v90 != 0 {
                  v112 = (*v82)[0];
                  if v112 == 0xff {
                    /* kuna: unstructured goto to label_105d9b4a0 */ panic!("kuna: unstructured goto to label_105d9b4a0");
                  }
                  v115 = v90 - v98;
                  if CARRY8(*(&mut (*v82)[8] as *mut u64),v115) {
                    /* kuna: unstructured goto to label_105d9b4bc */ panic!("kuna: unstructured goto to label_105d9b4bc");
                  }
                  if v112 != 0x2 { // branch-flip
                    if v112 != 0x1 { // branch-flip
                      v84 = a3;
                    }
                    else {
                      v84 = a4;
                    }
                  }
                  else {
                    v84 = a5;
                  }
                  v104 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB4_7storage16StorageAllocatorEB4_(v84,&mut v82[1],v115,v118 - v90,*(&mut (*v82)[8] as *mut u64) + v115,v50,v45) as *mut [u8; 16];
                  if v104 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105d9b4e0 */ panic!("kuna: unstructured goto to label_105d9b4e0");
                  }
                }
                v105 = &mut v106[2];
                if !(v99 <= v109) {
                  break;
                }
              }
            }
            else {
              loop {
                v106 = v105;
                if v106 == v94 {
                  /* kuna: unstructured goto to label_105d9a464 */ panic!("kuna: unstructured goto to label_105d9a464");
                }
                v118 = *v106;
                if v109 <= v118 {
                  break;
                }
                v90 = v98;
                if v98 <= v118 {
                  v90 = v118;
                }
                v115 = v106[1];
                v99 = v109;
                if v115 <= v109 {
                  v99 = v115;
                }
                v117 = v99 - v90;
                if v90 <= v99 && v117 != 0 {
                  v90 -= v98;
                  v101 = *(((v82[1][0] as u8) as u64 * 8 + 0x1091ddd20) as *mut u64);
                  v99 -= v98;
                  if (v99 < v90 || v101 < v99 || ((v107 = *(((v82[1][0] as u8) as u64 * 8 + 0x10993c038) as *mut i64), v90 != v101 && (((v98 < v118 && (*((v107 + v90) as *mut u8) < 0xc0)) || ((v99 != v101 && (*((v107 + v99) as *mut u8) <= 0xbf)))))))) {
                    /* kuna: unstructured goto to label_105d9b3ec */ panic!("kuna: unstructured goto to label_105d9b3ec");
                  }
                  v104 = __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v50,v107 + v90,v117) as *mut [u8; 16];
                  if v104 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105d9b4e0 */ panic!("kuna: unstructured goto to label_105d9b4e0");
                  }
                  if v45._0_8_ != 0 {
                    __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v51,v45._0_8_ + 0x28,*((v45._0_8_ + 0x20) as *mut u32),1);
                    __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceB7_(v45,v51._0_8_,v51._0_8_,v107 + v90,v117);
                  }
                }
                v105 = &mut v106[2];
                if !(v115 <= v109) {
                  break;
                }
              }
            }
            v105 = &mut v106[2];
            v110 = v106;
          }
          else {
          }
        }
        else {
          v110 = core::ptr::null_mut__;
          v105 = v94;
        }
// label_105d9a0d4:
        v82 = &mut v82[4][8] as *mut [u8; 16];
        v80 = 1;
        v98 = v109;
        v78 = v72;
        v142 = v125;
        v145 = v127;
        v29._0_16_ = v50._0_16_;
        v112 = v60;
        v32 = v222;
        v33 = v74 as u32;
        v34 = v74._4_4_;
        v35 = v223;
        v36 = v224;
        v37 = v225;
        v38 = v226;
        v117 = v227;
        if v82 == (v111 as i64 + v103 as i64 * 0x48) as *mut [u8; 16] {
          /* kuna: unstructured goto to label_105d9a690 */ panic!("kuna: unstructured goto to label_105d9a690");
        }
        /* kuna: unstructured goto to label_105d9a0f4 */ panic!("kuna: unstructured goto to label_105d9a0f4");
      }
      v78 = v72;
      v142 = v125;
      v145 = v127;
      v29._0_16_ = v50._0_16_;
      v112 = v60;
      v32 = v222;
      v33 = v74 as u32;
      v34 = v74._4_4_;
      v35 = v223;
      v36 = v224;
      v37 = v225;
      v38 = v226;
      v117 = v227;
      v110 = v94;
// label_105d9a690:
      v72 = v78; // branch-flip
      v50._0_16_ = v29._0_16_;
      v60 = v112;
      v222 = v32;
      v74._0_4_ = v33;
      v74._4_4_ = v34;
      v223 = v35;
      v224 = v36;
      v225 = v37;
      v226 = v38;
      v227 = v117;
      if v110 != core::ptr::null_mut__ {
        v104 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_merge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_,0x2a) as *mut [u8; 16];
// label_105d9b4e0:
        if v45._0_8_ != 0 { // branch-flip
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v45);
          if v50._0_8_ != 0 {
            /* kuna: unstructured goto to label_105d9b5d4 */ panic!("kuna: unstructured goto to label_105d9b5d4");
          }
// label_105d9b4f4:
          v117 = CONCAT44(v74._4_4_,v74 as u32);
        }
        else {
          if v50._0_8_ == 0 {
            /* kuna: unstructured goto to label_105d9b4f4 */ panic!("kuna: unstructured goto to label_105d9b4f4");
          }
// label_105d9b5d4:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v50._0_8_ as i64 * 0x38,8);
          v117 = CONCAT44(v74._4_4_,v74 as u32);
        }
        v29._0_16_ = v50._0_16_;
        if v117 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v224,v223),v117,1);
          v29._0_16_ = v50._0_16_;
        }
// label_105d9b508:
        v50._0_16_ = v29._0_16_;
        v103 = __RNCINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB8_16WorktreeTextFileNtNtBa_7storage16StorageAllocatorE17apply_merge_innerB19_B19_B19_Es_0Ba_(a1,v104) as *mut [u8; 16];
      }
      else {
        v50._0_8_ = SUB168(v29._0_16_,0);
        v83 = v50._0_8_;
        v66 = SUB168(v29._0_16_,8);
        v104 = v66;
        v138._0_16_ = v45._0_16_;
        v139 = v211;
        v140 = v212;
        v141 = v213;
        if v50._0_8_ == 0xffffffffffffffff {
          /* kuna: unstructured goto to label_105d9b508 */ panic!("kuna: unstructured goto to label_105d9b508");
        }
        v138._0_8_ = SUB168(v45._0_16_,0);
        v138._8_8_ = SUB168(v45._0_16_,8);
        v77 = v138._0_8_;
        v168 = v138._8_8_;
        v144 = SUB168(v126._0_16_,8);
        v143 = SUB168(v126._0_16_,0);
        v72 = core::ptr::null_mut__;
        v169 = v211; // branch-flip
        v170 = v212;
        v171 = v213;
        if v117 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v85 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v85 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105d9b66c */ panic!("kuna: unstructured goto to label_105d9b66c");
          }
          *v85 = 0;
          v85[1] = v117;
          v107 = 1;
        }
        else {
          v107 = 0;
          v85 = 0x8 as *mut u64;
        }
        __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20edit_content_splices(v51,a1,v62,v85);
        v120 = v67 as u8;
        v39 = v175 as u8;
        if v67 as u8 != 0x2 { // branch-flip
          v82 = v179;
          v123 = v51._0_8_;
          v116 = CONCAT71(v173,v172) as i64;
          v103 = CONCAT44(v174,v52) as *mut [u8; 16];
          v17 = CONCAT12(v178,v177);
          v16 = CONCAT12(v178,v177);
          v15 = CONCAT13(v176,v175._1_3_);
          v31 = SUB167(v51._0_16_,9); // branch-flip
          if v117 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v107 << 4,8);
            if v77 != 0 {
              /* kuna: unstructured goto to label_105d9b388 */ panic!("kuna: unstructured goto to label_105d9b388");
            }
// label_105d9b0c8:
            v98 = v16 as u64;
            if v78 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d9b0d8 */ panic!("kuna: unstructured goto to label_105d9b0d8");
            }
// label_105d9b3a4:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v78);
            if v83 != 0 {
              /* kuna: unstructured goto to label_105d9b3bc */ panic!("kuna: unstructured goto to label_105d9b3bc");
            }
// label_105d9b0e4:
            v98 = v15 as u64 | v98 << 0x20;
          }
          else {
            if v77 == 0 {
              /* kuna: unstructured goto to label_105d9b0c8 */ panic!("kuna: unstructured goto to label_105d9b0c8");
            }
// label_105d9b388:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v77);
            v98 = v17 as u64;
            if v78 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d9b3a4 */ panic!("kuna: unstructured goto to label_105d9b3a4");
            }
// label_105d9b0d8:
            if v83 == 0 {
              /* kuna: unstructured goto to label_105d9b0e4 */ panic!("kuna: unstructured goto to label_105d9b0e4");
            }
// label_105d9b3bc:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v83 as i64 * 0x38,8);
            v98 = v15 as u64 | v98 << 0x20;
          }
          if CONCAT44(v34,v33) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v36,v35),CONCAT44(v34,v33),1);
          }
          v112 = v39;
// label_105d9b124:
          v176 = (v98 >> 0x18) as u8;
          v178 = (v98 >> 0x30) as u8;
          v177 = (v98 >> 0x20) as u16;
          v67._1_4_ = v31 as i32;
          v67._5_2_ = ((v31 as [u8; 7]) >> 0x20) as i16;
          v67._7_1_ = ((v31 as [u8; 7]) >> 0x30) as u8;
          v67._0_1_ = v120;
          v51._0_8_ = v123 as [u8; 8];
          v173 = ((v116 as u64) >> 8) as [u8; 7];
          v172 = v116 as u8;
          v174 = ((v103 as u64) >> 0x20) as u32;
          v52 = v103 as u32;
          v175 = CONCAT31(v98 as [u8; 3],v112);
          v179 = v82;
          v103 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(v51) as *mut [u8; 16];
        }
        else {
          v41 = v178;
          v40 = v177;
          v97 = CONCAT71(v173,v172);
          v123 = CONCAT44(v174,v52);
          v14 = CONCAT13(v176,v175._1_3_);
          v8._8_8_ = v140 as u64;
          v8._0_8_ = v139 as u64;
          v68._0_16_ = v138._0_16_;
          v28._0_16_ = v68._0_16_;
          v199 = v141;
          v68._0_8_ = SUB168(v138._0_16_,0); // branch-flip
          v89 = v68._0_8_;
          v47 = &mut v62;
          v68._0_16_ = v28._0_16_;
          if v78 != core::ptr::null_mut__ {
            v200 = v142;
            v201 = v143;
            v203 = v145;
            v202 = v144;
            v70 = v78;
            if v68._0_8_ != 0 { // branch-flip
              v64 = v138._8_8_;
              v204 = v139;
              v205 = v140;
              v206 = v141;
              v63 = v68._0_8_;
              v207 = v142;
              v48 = v78;
              v209 = v144;
              v208 = v143;
              v210 = v145;
              v1 = (v68._0_8_ + 0x20) as *mut u32;
              v119 = v68._0_8_ + 0x28;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v51,v119,*v1,1);
              v116 = v51._0_8_;
              if v135._0_8_ != 0 { // branch-flip
                v119 = v135._0_8_ << 5;
                v103 = (v62._8_8_ + 0x10) as *mut [u8; 16];
                v109 = 0;
                loop {
                  v105 = *(*v103 as *mut *mut u64);
                  v118 = 0;
                  if v105 <= *((*v103 as i64 + 8) as *mut *mut u64) {
                    v118 = *((*v103 as i64 + 8) as *mut *mut u64) as i64 - v105 as i64;
                  }
                  v98 = v118 + v109;
                  if CARRY8(v118,v109) {
// label_105d9abe4:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v48);
                    v103 = core::ptr::null_mut__;
                    /* kuna: unstructured goto to label_105d9ae60 */ panic!("kuna: unstructured goto to label_105d9ae60");
                  }
                  v2 = 0;
                  if *(v103[-1] as *mut u64) <= *((v103[-1] as i64 + 8) as *mut u64) {
                    v2 = *((v103[-1] as i64 + 8) as *mut u64) - *(v103[-1] as *mut u64);
                  }
                  __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v50,v89 + 0x28,*((v89 + 0x20) as *mut u32),1);
                  if (((v50._0_8_ as u64) < v98 || (__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE16is_char_boundaryB7_(&mut v63,v109) == 0)) || (__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE16is_char_boundaryB7_(&mut v63,v98) == 0)) {
                    /* kuna: unstructured goto to label_105d9abe4 */ panic!("kuna: unstructured goto to label_105d9abe4");
                  }
                  v28._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27checked_char_boundary_rangeB7_(&mut v63,v109,v98,0x10993aac8);
                  v86 = SUB168(v28._0_16_,0);
                  v65 = v86; // branch-flip
                  if v64 != 0 {
                    if v206 != core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105d9b648 */ panic!("kuna: unstructured goto to label_105d9b648");
                    }
                    v50._0_8_ = 0;
                    v66 = &mut v64 as *mut [u8; 16];
                  }
                  else {
                    v50._0_8_ = 1;
                    if v206 == core::ptr::null_mut__ {
                      v50._0_8_ = 2;
                    }
                    v66 = v206 as *mut [u8; 16];
                  }
                  v74._0_4_ = 0;
                  v222 = ((&mut v63 as u64) >> 8) as [u8; 7];
                  v60 = &mut v63 as u8;
                  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjEB18_(v50,&mut v65,1);
                  v43 = v50._0_8_;
                  memcpy(v45,&mut v66,0x198);
                  if v43 == 0xffffffffffffffff {
                    /* kuna: unstructured goto to label_105d9abe4 */ panic!("kuna: unstructured goto to label_105d9abe4");
                  }
                  v51._0_8_ = v43;
                  memcpy(&mut v67,v45,0x198);
                  v183 = v86;
                  v184 = SUB168(v28._0_16_,8);
                  v185 = v86;
                  if __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20replace_cached_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorINtNtB6_4rope15RopeSliceChunksB1n_EEB6_(&mut v48,v105,v2,v51) & 1 == 0 {
                    /* kuna: unstructured goto to label_105d9abe4 */ panic!("kuna: unstructured goto to label_105d9abe4");
                  }
                  v103 = &mut v103[2];
                  v119 -= 0x20;
                  v109 = v98;
                  if !(v119 != 0) {
                    break;
                  }
                }
              }
              else {
                v98 = 0;
              }
              v66 = v207 as *mut [u8; 16];
              v50._0_8_ = v48 as [u8; 8];
              v74._4_4_ = ((v209 as u64) >> 0x20) as u32;
              v74._0_4_ = v209 as u32;
              v222 = ((v208 as u64) >> 8) as [u8; 7];
              v60 = v208 as u8;
              v224 = ((v210 as u64) >> 0x20) as u32;
              v223 = v210 as u32;
              if v98 as [u8; 8] != v116 { // branch-flip
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v50);
                v103 = core::ptr::null_mut__;
              }
              else {
                v22._8_8_ = v208;
                v22._0_8_ = v207;
                v197 = v209;
                v198 = v210;
                v103 = v48;
              }
// label_105d9ae60:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v63);
            }
            else {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v70);
              v103 = core::ptr::null_mut__;
            }
          }
          else {
            v80 = v68._0_8_ != 0;
            if v80 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v68);
            }
            v103 = core::ptr::null_mut__;
          }
          v31 = CONCAT34(CONCAT12(v41,v40),v14);
          v50._0_16_ = v29._0_16_;
          v60 = v112;
          v222 = v32;
          v74._0_4_ = v33;
          v74._4_4_ = v34;
          v223 = v35;
          v224 = v36;
          v225 = v37;
          v226 = v38;
          v227 = v117;
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v73,&mut v74);
          v82 = *(*a1 as *mut *mut [u8; 16]);
          v114 = (*a1 as i64 + 8) as *mut [u8; 16];
          v89 = *(*v114 as *mut u64);
          v179 = *(a1[1] as *mut *mut [u8; 16]);
          v49._0_16_ = *v114;
          v53 = *(&mut a1[1][8] as *mut i64);
          v174 = ((v82 as u64) >> 0x20) as u32;
          v52 = v82 as u32;
          v178 = ((v89 as u64) >> 0x38) as u8;
          v177 = ((v89 as u64) >> 0x28) as u16;
          v176 = ((v89 as u64) >> 0x20) as u8;
          v175 = v89 as u32;
          v189 = v180;
          v190 = v181;
          v191 = v182;
          v188._8_8_ = v73;
          v188._0_8_ = v53;
          if v117 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v107 << 4,8);
          }
          v98 = v32 as u64;
          if v97 == -1 {
            v103 = v104;
            v116 = v83;
            v120 = v39;
            /* kuna: unstructured goto to label_105d9b124 */ panic!("kuna: unstructured goto to label_105d9b124");
          }
          v158 = v49._0_8_;
          v159 = v49._8_8_;
          v160 = v188._0_8_;
          v161 = v188._8_8_;
          v162 = v189;
          v163 = v190;
          v21._8_8_ = v198;
          v21._0_8_ = v197;
          v166._0_16_ = v22._0_16_;
          v150 = v41;
          v149 = v40;
          v152 = v104;
          v156 = (v32 >> 0x30) as u8;
          v155 = (v32 >> 0x20) as u16;
          v154 = v32 as u32;
          v164 = v191;
          v75 = v97;
          v146 = v123;
          v147 = v39;
          v148 = v14;
          v151 = v83;
          v153 = v112;
          v157 = v82;
          v165 = v103;
          v103 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planB7_(&mut v44,a1,&mut v75) as *mut [u8; 16];
          if v103 == core::ptr::null_mut__ {
            if v62._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62._8_8_,v62._0_8_ << 5,8);
            }
            if v135._8_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v135._8_8_ << 4,8);
            }
            /* kuna: unstructured goto to label_105d9afe0 */ panic!("kuna: unstructured goto to label_105d9afe0");
          }
        }
      }
      if v62._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62._8_8_,v62._0_8_ << 5,8);
      }
      if v135._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v135._8_8_ << 4,8);
      }
    }
    else {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2P_5slice4iter4IterINtB6_13FragmentAliasB15_EEEEB8_(&mut v44,v73,v73 + v180 * 0x78);
      v45._0_16_ = v29._0_16_;
      v50._0_16_ = *a1;
      v29._0_16_ = a1[1];
      v74._4_4_ = SUB164(v29._0_16_,0xc);
      v74._0_4_ = SUB164(v29._0_16_,8);
      v222 = SUB167(v29._0_16_,1);
      v60 = SUB161(v29._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE38apply_aliased_edit_with_payload_rangesNtNtB8_7storage16StorageAllocatorINtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB49_EEEB8_(v51,&mut v44,v50,v45,a4);
      v9[1]._1_7_ = v173;
      v9[1]._0_1_ = v172;
      v11._4_4_ = v174;
      v11._0_4_ = v52;
      v11._8_4_ = v175;
      v11[0xc] = v176;
      v11._13_2_ = v177;
      v11[0xf] = v178;
      v9[0] = v67 as u64;
      v18._8_8_ = v53;
      v18._0_8_ = v179 as u64;
      if v51._0_4_ & 1 == 0 {
        v82 = v9 as *mut [u8; 16];
        /* kuna: unstructured goto to label_105d9a040 */ panic!("kuna: unstructured goto to label_105d9a040");
      }
      v87 = v9;
// label_105d9b26c:
      v103 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(v87) as *mut [u8; 16];
    }
    if v134 != 0 {
      v85 = (v59._8_8_ + 0x18) as *mut u64;
      v117 = v134;
      loop {
        v96 = *v85 as *mut i64;
        if v96 != core::ptr::null_mut__ {
          v107 = *v96;
          *v96 = v107 + -1;
          LORelease();
          if v107 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v85);
          }
        }
        v85 = &mut v85[0xf];
        v117 -= 1;
        if !(v117 != 0) {
          break;
        }
      }
    }
    if v59._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59._8_8_,v59._0_8_ * 0x78,8);
    }
    if v122 == 0 {
      /* kuna: unstructured goto to label_105d9ad88 */ panic!("kuna: unstructured goto to label_105d9ad88");
    }
    v117 = v122 * 0x48;
  }
  else {
// label_105d99ea8:
    v103 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromNtNtB8_7storage16StorageAllocatorEB8_(v58,a3 as i64 + 0x230) as *mut [u8; 16];
    if ((v103 == core::ptr::null_mut__ && (v103 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromNtNtB8_7storage16StorageAllocatorEB8_(v58,a4 as i64 + 0x230) as *mut [u8; 16], v103 == core::ptr::null_mut__)) && (v103 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromNtNtB8_7storage16StorageAllocatorEB8_(v58,a5 as i64 + 0x230) as *mut [u8; 16], v103 == core::ptr::null_mut__)) {
      v212 = &mut v113[v110 as i64 * 2];
      v45._8_8_ = v113 as u64;
      v45._0_8_ = v113 as u64;
      v50._0_16_ = *a1;
      v29._0_16_ = a1[1];
      v74._4_4_ = SUB164(v29._0_16_,0xc);
      v74._0_4_ = SUB164(v29._0_16_,8);
      v222 = SUB167(v29._0_16_,1);
      v60 = SUB161(v29._0_16_,0);
      v211 = v83 as *mut u64;
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_editNtNtB8_7storage16StorageAllocatorINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTINtNtNtB3i_3ops5range5RangejEB4M_EENCINvMsf_NtB8_13worktree_textINtB5u_16WorktreeTextFileB1q_E17apply_merge_innerB2C_B2C_B2C_Es0_0EEB8_(v51,&mut v44,v50,v45,a4);
      v167 = CONCAT71(v173,v172);
      v13._4_4_ = v174;
      v13._0_4_ = v52;
      v13._8_4_ = v175;
      v13[0xc] = v176;
      v13._13_2_ = v177;
      v13[0xf] = v178;
      v76 = v67 as u64;
      v20._8_8_ = v53;
      v20._0_8_ = v179 as u64;
      if v51._0_8_ == 1 {
        v87 = &mut v76;
        /* kuna: unstructured goto to label_105d9b26c */ panic!("kuna: unstructured goto to label_105d9b26c");
      }
      v67 = v111;
      v51._0_8_ = v111 as [u8; 8];
      v117 = v111 as i64 + v108 as i64 * 0x48;
      v173 = (v122 >> 8) as [u8; 7];
      v172 = v122 as u8;
      v174 = ((v117 as u64) >> 0x20) as u32;
      v52 = v117 as u32;
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionChunkEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterNtB10_17PlannedMergeChunkENCINvMsf_B10_INtB10_16WorktreeTextFileNtNtB12_7storage16StorageAllocatorE17apply_merge_innerB4V_B4V_B4V_Es1_0EE9from_iterB12_(v50,v51);
      __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12insert_mergeB7_(v58,a1,v50);
      v51._0_16_ = *a1;
      v29._0_16_ = a1[1];
      v174 = SUB164(v29._0_16_,0xc);
      v52 = SUB164(v29._0_16_,8);
      v173 = SUB167(v29._0_16_,1);
      v172 = SUB161(v29._0_16_,0);
      __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_editB7_(v50,&mut v44,v51,&mut v76);
      if v66 as u8 != 0x2 {
        v51._0_16_ = v50._0_16_;
        v174 = v74._4_4_;
        v52 = v74 as u32;
        v173 = v222;
        v172 = v60;
        v25._4_4_ = v224;
        v25._0_4_ = v223;
        v25[8] = v225;
        v25._9_7_ = v226;
        v179 = SUB168(v25._0_16_,8);
        v178 = ((v224 as u32) >> 0x18) as u8;
        v177 = ((v224 as u32) >> 8) as u16;
        v176 = v224 as u8;
        v175 = v223;
        v103 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(v51) as *mut [u8; 16];
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditEBF_(&mut v76);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBK_(v59);
        if v59._0_8_ == 0 {
          /* kuna: unstructured goto to label_105d9ad88 */ panic!("kuna: unstructured goto to label_105d9ad88");
        }
        v117 = v59._0_8_ * 0x78;
        v111 = v59._8_8_ as *mut [u8; 16];
        /* kuna: unstructured goto to label_105d99b40 */ panic!("kuna: unstructured goto to label_105d99b40");
      }
      if v72 != core::ptr::null_mut__ {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v72);
      }
      v72 = core::ptr::null_mut__;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditEBF_(&mut v76);
// label_105d9afe0:
      v105 = (v132 as i64 + v133 * 0x78) as *mut u64;
      v67 = v132;
      v51._0_8_ = v132 as [u8; 8];
      v173 = (v46 >> 8) as [u8; 7];
      v172 = v46 as u8;
      v174 = ((v105 as u64) >> 0x20) as u32;
      v52 = v105 as u32;
      __RNvXs0_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB7_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBZ_5delta7DeltaIdEEINtB5_10SpecExtendBU_INtNtB7_9into_iter8IntoIterBU_EE11spec_extendBZ_(v59,v51);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesNtNtB8_7storage16StorageAllocatorEB8_(&mut v44,a5);
      v51._0_16_ = v59._0_16_;
      v173 = ((v134 as u64) >> 8) as [u8; 7];
      v172 = v134 as u8;
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEEB8_(&mut v44,v51);
      if (v81 != b'\0' && (v122 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v122 * 0x48,8);
      }
// label_105d9a634:
      memcpy(v51,&mut v44,0x328);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0 as i64 + 0x118);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0 as i64 + 0x230);
      if *((a0 as i64 + 0x2e8) as *mut i64) != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0 as i64 + 0x2e8);
      }
      memcpy(a0,v51,0x328);
      return core::ptr::null_mut__;
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBK_(v59);
    if v59._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59._8_8_,v59._0_8_ * 0x78,8);
    }
    if v122 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v122 * 0x48,8);
    }
    if v83 == 0 {
      /* kuna: unstructured goto to label_105d9ad88 */ panic!("kuna: unstructured goto to label_105d9ad88");
    }
    v117 = (v83 as i64) << 5;
    v111 = v113;
  }
// label_105d99b40:
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v117,8);
// label_105d9ad88:
  if v133 != 0 {
    v105 = (v132[1] as i64 + 8) as *mut u64;
    v117 = v133;
    loop {
      v96 = *v105 as *mut i64;
      if v96 != core::ptr::null_mut__ {
        v107 = *v96;
        *v96 = v107 + -1;
        LORelease();
        if v107 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v105);
        }
      }
      v105 = &mut v105[0xf];
      v117 -= 1;
      if !(v117 != 0) {
        break;
      }
    }
  }
  if v46 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132,v46 * 0x78,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v44);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v61);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v58);
  if v72 != core::ptr::null_mut__ {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v72);
  }
  return v103;
// label_105d9b2a4:
  loop {
    if *((v102 as i64 + 0x37) as *mut u8) == 0x1 {
      v97 = *(&mut v102[-4] as *mut i64);
      v2 = *(&mut v102[-2] as *mut i64);
      v4 = *v102;
      v224._1_3_ = ((*((v102 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
      v224._0_1_ = (v4 >> 0x18) as u8;
      v223._0_1_ = (v2 >> 0x38) as u8;
      v223 = CONCAT31(v4 as [u8; 3],v223 as u8);
      v74._4_4_ = (v2 >> 0x18) as u32;
      v74._1_3_ = v2 as [u8; 3];
      v74._0_1_ = ((v97 as u64) >> 0x38) as u8;
      v222 = v97 as [u8; 7];
      v119 = *(&mut v102[6] as *mut i64);
      v3 = *(&mut v102[8] as *mut i64);
      v5 = v102[10];
      v178 = ((*((v102 as i64 + 0x2b) as *mut u32) as u32) >> 0x18) as u8;
      v177 = ((*((v102 as i64 + 0x2b) as *mut u32) as u32) >> 8) as u16;
      v176 = (v5 >> 0x18) as u8;
      v175._0_1_ = (v3 >> 0x38) as u8;
      v175 = CONCAT31(v5 as [u8; 3],v175 as u8);
      v174 = (v3 >> 0x18) as u32;
      v52._1_3_ = v3 as [u8; 3];
      v52._0_1_ = (v119 >> 0x38) as u8;
      v173 = v119 as [u8; 7];
      if ((*((v102 as i64 + 7) as *mut u8) != *((v102 as i64 + 0x2f) as *mut u8) || (*((v102 as i64 + -0x19) as *mut i64) != *((v102 as i64 + 0xf) as *mut i64))) || ((*((v102 as i64 + 0x17) as *mut u8) ^ *((v102 as i64 + -0x11) as *mut u8)) & 1 != 0)) {
        /* kuna: unstructured goto to label_105d99270 */ panic!("kuna: unstructured goto to label_105d99270");
      }
      if *((v102 as i64 + -0x11) as *mut u8) & 1 != 0 { // branch-flip
        v80 = v97 == v119 && v2 == v3;
      }
      else {
        v80 = 0;
        if v97 == v119 && v2 == v3 {
          v80 = v4 == v5;
        }
      }
      if (*((v102 as i64 + -0x39) as *mut i64) != *((v102 as i64 + -0x31) as *mut i64) || (!v80)) {
        /* kuna: unstructured goto to label_105d99270 */ panic!("kuna: unstructured goto to label_105d99270");
      }
    }
    v102 = &mut v102[0x1e];
    v117 -= 0x78;
    if !(v117 != 0) {
      break;
    }
  }
// label_105d99b00:
  v82 = &mut v46 as *mut [u8; 16];
  v29._8_8_ = 0;
  v29._0_8_ = v45._8_8_;
  v45._0_16_ = v29._0_16_ << 0x40;
  v67 = (v111 as i64 + v107 * 0x38) as *mut [u8; 16];
  v51._0_8_ = v111 as [u8; 8];
  v173 = ((v45 as u64) >> 8) as [u8; 7];
  v172 = v45 as u8;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBV_EEINtB2_12SpecFromIterBU_INtNtNtB12_4iter8adapters12GenericShuntINtNtB28_3map3MapINtNtNtB12_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history21WorktreeTextMergeHunkENCINvMsf_NtB3u_13worktree_textINtB4v_16WorktreeTextFileNtNtB3u_7storage16StorageAllocatorE20apply_incoming_hunksB5f_B5f_E0EINtNtB12_6result6ResultNtNtB12_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterB3u_(v50,v51);
  v83 = v50._0_8_;
  v111 = v66;
  if v45._0_8_ as *mut [u8; 16] != core::ptr::null_mut__ {
    v103 = v45._0_8_ as *mut [u8; 16];
    if v50._0_8_ == 0 {
      /* kuna: unstructured goto to label_105d9ad88 */ panic!("kuna: unstructured goto to label_105d9ad88");
    }
    v117 = (v50._0_8_ as i64) << 5;
    /* kuna: unstructured goto to label_105d99b40 */ panic!("kuna: unstructured goto to label_105d99b40");
  }
  v103 = v66;
  if v50._0_8_ == 0xffffffffffffffff {
// label_105d99ce0:
    if v103 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105d9ad88 */ panic!("kuna: unstructured goto to label_105d9ad88");
    }
    v51._0_16_ = *v82;
    /* kuna: unstructured goto to label_105d9a618 */ panic!("kuna: unstructured goto to label_105d9a618");
  }
  v89 = CONCAT71(v222,v60);
  __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(v51,&mut v44);
  v50._0_16_ = *a1;
  v29._0_16_ = a1[1];
  v74._4_4_ = SUB164(v29._0_16_,0xc);
  v74._0_4_ = SUB164(v29._0_16_,8);
  v222 = SUB167(v29._0_16_,1);
  v60 = SUB161(v29._0_16_,0);
  __RINvMs7_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24join_incoming_selectionsNtNtB8_7storage16StorageAllocatorB2Q_EB8_(&mut v44,a4,a5,v50,v111,v89);
  __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB6_7storage16StorageAllocatorEB6_(v50,a1,v51._0_8_,&mut v44,v51,a5,v81 == b'\0');
  v186 = CONCAT71(v222,v60) as *mut u64;
  v103 = CONCAT44(v74._4_4_,v74 as u32) as *mut [u8; 16];
  v23._8_4_ = v223;
  v23._0_8_ = v103 as u64;
  v23._12_4_ = v224;
  v71 = v66;
  v26._1_7_ = v226;
  v26[0] = v225;
  v26._8_8_ = v227;
  if v50._0_8_ == 0xffffffffffffffff {
    v103 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(&mut v71) as *mut [u8; 16];
// label_105d99ca0:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v51);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v54);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v55);
    if v56[0] != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v56);
    }
    if v83 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,(v83 as i64) << 5,8);
    }
    /* kuna: unstructured goto to label_105d99ce0 */ panic!("kuna: unstructured goto to label_105d99ce0");
  }
  v216 = v232;
  v217 = v233;
  v218 = v234;
  v69 = v235;
  v219 = v236;
  v220 = v237;
  v221._8_8_ = v239;
  v221._0_8_ = v238;
  v214._8_8_ = v229;
  v214._0_8_ = v228;
  v215._8_8_ = v231;
  v215._0_8_ = v230;
  v213 = SUB168(v23._0_16_,8);
  v45._0_16_ = v50._0_16_;
  v211 = v186;
  v212 = v103;
  if v81 != b'\0' {
// label_105d99c3c:
    v233 = v217;
    v234 = v218;
    v235 = v69;
    v236 = v219;
    v237 = v220;
    v238 = v221._0_8_;
    v239 = v221._8_8_;
    v224 = ((v213 as u64) >> 0x20) as u32;
    v223 = SUB84(v213,0);
    v226 = SUB167(v26._0_16_,1);
    v225 = SUB161(v26._0_16_,0);
    v227 = v26._8_8_;
    v228 = v214._0_8_;
    v229 = v214._8_8_;
    v230 = v215._0_8_;
    v231 = v215._8_8_;
    v232 = v216;
    v50._0_16_ = v45._0_16_;
    v74._4_4_ = ((v212 as u64) >> 0x20) as u32;
    v74._0_4_ = v212 as u32;
    v222 = ((v211 as u64) >> 8) as [u8; 7];
    v60 = v211 as u8;
    v103 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planB7_(&mut v44,a1,v50) as *mut [u8; 16];
    /* kuna: unstructured goto to label_105d99ca0 */ panic!("kuna: unstructured goto to label_105d99ca0");
  }
  v104 = &mut v44 as *mut [u8; 16];
  v103 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromNtNtB8_7storage16StorageAllocatorEB8_(v58,a5 as i64 + 0x230) as *mut [u8; 16];
  v105 = v211;
  if v103 != core::ptr::null_mut__ {
// label_105d99e64:
    v211 = v105;
    if v105 != core::ptr::null_mut__ {
      v85 = (v45._8_8_ + 0x28) as *mut u64;
      loop {
        if v85[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v85,v85[-1] << 6,8);
        }
        v85 = &mut v85[7];
        v105 = (v105 as i64 + -1) as *mut u64;
        if !(v105 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    if v45._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45._8_8_,v45._0_8_ * 0x38,8);
    }
    if v212 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v213,v212 as i64 * 0x38,8);
    }
    (**((v215._8_8_ + 0x20) as *mut *mut *const ()))(v218,v216,v217);
    if v69 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v69);
    }
    /* kuna: unstructured goto to label_105d99ca0 */ panic!("kuna: unstructured goto to label_105d99ca0");
  }
  if v69 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v69);
  }
  v69 = 0;
  v117 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23validate_splice_backingB7_(v58,v45._8_8_,v211);
  v50._0_8_ = v117 as [u8; 8];
  if v117 == 0 {
    /* kuna: unstructured goto to label_105d99c3c */ panic!("kuna: unstructured goto to label_105d99c3c");
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v50);
  __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB6_7storage16StorageAllocatorEB6_(v50,a1,v51._0_8_,&mut v44,v51,a5,0);
  v116 = v50._0_8_;
  v187 = CONCAT71(v222,v60) as *mut u64;
  v24._4_4_ = v74._4_4_;
  v24._0_4_ = v74 as u32;
  v24._8_4_ = v223;
  v24._12_4_ = v224;
  v79 = v66;
  v27._1_7_ = v226;
  v27[0] = v225;
  v27._8_8_ = v227;
  if v50._0_8_ == 0xffffffffffffffff {
    v103 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(&mut v79) as *mut [u8; 16];
    v105 = v211;
    /* kuna: unstructured goto to label_105d99e64 */ panic!("kuna: unstructured goto to label_105d99e64");
  }
  v189 = v232;
  v190 = v233;
  v191 = v234;
  v192 = v235;
  v193 = v236;
  v194 = v237;
  v195 = v238;
  v196 = v239;
  v49._8_8_ = v229;
  v49._0_8_ = v228;
  v188._8_8_ = v231;
  v188._0_8_ = v230;
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(v45);
  if v45._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45._8_8_,v45._0_8_ * 0x38,8);
  }
  if v212 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v213,v212 as i64 * 0x38,8);
  }
  (**((v215._8_8_ + 0x20) as *mut *mut *const ()))(v218,v216,v217);
  if v69 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v69);
  }
  v211 = v187;
  v212 = v24._0_8_ as *mut [u8; 16];
  v213 = v24._8_8_ as *mut i64;
  v26._0_16_ = v27._0_16_;
  v218 = v191;
  v69 = v192;
  v221._8_8_ = v196;
  v221._0_8_ = v195;
  v219 = v193;
  v220 = v194;
  v216 = v189;
  v217 = v190;
  v214._0_16_ = v49._0_16_;
  v45._8_8_ = v79 as u64;
  v45._0_8_ = v116;
  v215._0_16_ = v188._0_16_;
  if v192 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v69);
  }
  v69 = 0;
  __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBM_(&mut v47,v45);
  v233 = v217;
  v234 = v218;
  v235 = v69;
  v236 = v219;
  v237 = v220;
  v238 = v221._0_8_;
  v239 = v221._8_8_;
  v224 = ((v213 as u64) >> 0x20) as u32;
  v223 = SUB84(v213,0);
  v226 = SUB167(v26._0_16_,1);
  v225 = SUB161(v26._0_16_,0);
  v227 = v26._8_8_;
  v228 = v214._0_8_;
  v229 = v214._8_8_;
  v230 = v215._0_8_;
  v231 = v215._8_8_;
  v232 = v216;
  v50._0_16_ = v45._0_16_;
  v74._4_4_ = ((v212 as u64) >> 0x20) as u32;
  v74._0_4_ = v212 as u32;
  v222 = ((v211 as u64) >> 8) as [u8; 7];
  v60 = v211 as u8;
  v103 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planB7_(&mut v44,a1,v50) as *mut [u8; 16];
  if v103 != core::ptr::null_mut__ {
// label_105d9aba4:
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(&mut v47);
    if v47 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68._0_8_,v47 as i64 * 0x38,8);
    }
    /* kuna: unstructured goto to label_105d99ca0 */ panic!("kuna: unstructured goto to label_105d99ca0");
  }
  v89 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23validate_splice_backingB7_(v58,v68._0_8_,v68._8_8_);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v85 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
  if v85 != core::ptr::null_mut__ {
    *v85 = 0;
    v85[2] = 0;
    v85[5] = 0;
    v85[0xb] = 0;
    v85[0xc] = 8;
    v85[0xd] = 0;
    *(&mut v85[0xf] as *mut u8) = 2;
    *(&mut v85[0x18] as *mut u8) = 2;
    *(&mut v85[0x1e] as *mut u8) = 2;
    v85[0x1f] = 0;
    v85[0x20] = 0;
    *(&mut v85[0x21] as *mut u8) = 0;
    v50._0_16_ = *a1;
    v29._0_16_ = a1[1];
    v74._4_4_ = SUB164(v29._0_16_,0xc);
    v74._0_4_ = SUB164(v29._0_16_,8);
    v222 = SUB167(v29._0_16_,1);
    v60 = SUB161(v29._0_16_,0);
    v225 = 4;
    v224 = ((v85 as u64) >> 0x20) as u32;
    v223 = SUB84(v85,0);
    v103 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtB5_5ErrorEINtB5_7ContextuB1b_E7contextNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageEB1T_(v89,v50) as *mut [u8; 16];
    /* kuna: unstructured goto to label_105d9aba4 */ panic!("kuna: unstructured goto to label_105d9aba4");
  }
// label_105d9b678:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v104);
}
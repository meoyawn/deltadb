// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105d959ac; symbol: __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtB8_7storage16StorageAllocatorE22apply_merge_at_versionB17_B17_B17_EB8_

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtB8_7storage16StorageAllocatorE22apply_merge_at_versionB17_B17_B17_EB8_(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut (), mut a3: *mut (), mut a4: *mut (), mut a5: *mut (), mut a6: u32) -> *mut u64
{
  let mut v1: u64; // stack - 0x2250 | x19 | x23 | x28 | x3 | x8 | x9
  let mut v2: u64; // stack - 0x1f7 | x15 | x16 | x25 | x8
  let mut v3: u32; // stack - 0x1ef | w0 | w12
  let mut v4: u32; // stack - 0x199f | w1 | w13
  let mut v5: u8; // w20
  let mut v6: u8; // w10 | w12 | w13 | w9
  let mut v7: [u8; 16]; // q1 | stack - 0x1be8
  let mut v8: [u8; 16]; // q1 | stack - 0x1c08 | stack - 0x1c10 | stack - 0x1d50
  let mut v9: [u8; 16]; // d1 | q0 | stack - 0x1b70 | stack - 0x1b78 | stack - 0x1c20 | stack - 0x200
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x1bf8 | stack - 0x1e30
  let mut v11: [u64; 2]; // q0 | stack - 0x19ac | stack - 0x19b0 | stack - 0x1e88 | stack - 0x1e90
  let mut v12: [u64; 2]; // q0 | stack - 0x19ac | stack - 0x19b0 | stack - 0x1e58 | stack - 0x1e60
  let mut v13: [u8; 16]; // q1 | stack - 0x1999 | stack - 0x199b | stack - 0x199c | stack - 0x19a0 | stack - 0x19a4 | stack - 0x19a8 | stack - 0x1e80
  let mut v14: [u8; 16]; // q1 | stack - 0x1999 | stack - 0x199b | stack - 0x199c | stack - 0x19a0 | stack - 0x19a4 | stack - 0x19a8 | stack - 0x1e50
  let mut v15: [u8; 16]; // q1 | stack - 0x1999 | stack - 0x199b | stack - 0x199c | stack - 0x19a0 | stack - 0x19a4 | stack - 0x19a8 | stack - 0x1d30
  let mut v16: u32; // stack - 0x1dc7 | stack - 0x2290 | w12 | w19 | w22
  let mut v17: u32; // stack - 0x2260 | w8
  let mut v18: [u8; 3]; // tmp
  let mut v19: [u8; 3]; // tmp
  let mut v20: [u8; 16]; // q0 | stack - 0x1990 | stack - 0x1e70
  let mut v21: [u8; 16]; // q0 | stack - 0x1990 | stack - 0x1e40
  let mut v22: [u8; 16]; // q0 | stack - 0x1990 | stack - 0x1d20
  let mut v23: [u8; 16]; // q1 | stack - 0x1b40 | stack - 0x1cd0 | stack - 0x1ec | stack - 0x1f0
  let mut v24: [u8; 16]; // d1 | q1 | stack - 0x1ca0 | stack - 0x1ec | stack - 0x1f0 | stack - 0x1f4 | stack - 0x1f8
  let mut v25: [u8; 16]; // q0 | stack - 0x19a0 | stack - 0x1e7 | stack - 0x1e8 | stack - 0x1ec | stack - 0x1f0
  let mut v26: [u8; 16]; // d1 | q0 | stack - 0x1b30 | stack - 0x1c90 | stack - 0x1cc0 | stack - 0x1e0 | stack - 0x1e7 | stack - 0x1e8
  let mut v27: [u8; 16]; // q0 | stack - 0x1c90 | stack - 0x1e0 | stack - 0x1e7 | stack - 0x1e8
  let mut v28: [u8; 16]; // q0 | q1 | stack - 0x19b0 | stack - 0x1c68 | stack - 0x1f8 | stack - 0x200 | stack - 0x210
  let mut v29: [u8; 7]; // x22
  let mut v30: [u8; 7]; // stack - 0x1ff
  let mut v31: u32; // stack - 0x1f8
  let mut v32: u32; // stack - 0x1f4
  let mut v33: u32; // stack - 0x1f0
  let mut v34: u32; // stack - 0x1ec
  let mut v35: u8; // stack - 0x1e8
  let mut v36: [u8; 7]; // stack - 0x1e7
  let mut v37: u64; // stack - 0x1bf0 | stack - 0x1c78 | x24 | x26
  let mut v38: u64; // stack - 0x1c70 | x26
  let mut v39: u8; // stack - 0x19a0 | stack - 0x1dc8 | stack - 0x22a0 | w24 | w28 | w8
  let mut v40: u16; // stack - 0x199b | stack - 0x2298 | w14 | w22
  let mut v41: u8; // stack - 0x1999 | stack - 0x2294 | w13 | w20
  let mut v42: [u8; 8]; // stack - 0x210 | stack - 0x22b0 | x22 | x25
  let mut v43: [u8; 8]; // stack - 0x210 | x21
  let mut v44: u64; // stack - 0x2220
  let mut v45: *mut u64; // d0 | stack - 0x19b8 | stack - 0x1b50 | stack - 0x1b58 | stack - 0x1d10 | stack - 0x1e30 | stack - 0x208 | stack - 0x210 | x0 | x1 | x23 | x24 | x25 | x8
  let mut v46: u64; // stack - 0x19b0 | stack - 0x1ef8 | x8 | x9
  let mut v47: [u8; 8]; // q0 | stack - 0x19c0 | stack - 0x210 | stack - 0x22b0 | x19 | x21 | x22 | x25 | x8 | x9
  let mut v48: [u8; 8]; // q0 | ram 0x106fe71f0 | stack - 0x19c0 | stack - 0x1ee0 | stack - 0x210 | w8 | x1 | x19 | x8 | x9
  let mut v49: [i64; 3]; // stack - 0x2218 | x9
  let mut v50: [u8; 184]; // stack - 0x1ff0
  let mut v51: u8; // stack - 0x1db0 | stack - 0x200 | stack - 0x22a0 | w24
  let mut v52: [u8; 168]; // stack - 0x2108
  let mut v53: *mut u64; // stack - 0x1c00 | x20 | x8
  let mut v54: *mut u64; // stack - 0x1b80 | stack - 0x1bd0 | stack - 0x1e00 | stack - 0x2240 | x19 | x20 | x23 | x25 | x8 | x9
  let mut v55: [u8; 16]; // d0 | q0 | stack - 0x1c80 | stack - 0x1d0 | stack - 0x1d8 | x20 | x24 | x8
  let mut v56: u32; // stack - 0x19a7 | stack - 0x19a8 | stack - 0x1f8
  let mut v57: i64; // q0 | stack - 0x1990 | x8
  let mut v58: [u8; 16]; // q0 | stack - 0x1ec0 | stack - 0x1ee0 | x0 | x8
  let mut v59: [u8; 16]; // q0 | stack - 0x1988 | stack - 0x1990 | stack - 0x1ec0 | stack - 0x1ed8 | stack - 0x1ee0 | x1 | x8
  let mut v60: i64; // stack - 0x1ba8 | stack - 0x1bf8 | x8 | x9
  let mut v61: i64; // d0 | stack - 0x1ba0 | stack - 0x1e28 | x9
  let mut v62: u64; // stack - 0x1810 | stack - 0x1820 | stack - 0x218 | x0 | x24
  let mut v63: *mut u64; // d0 | stack - 0x1b50 | stack - 0x1ce0 | stack - 0x208 | stack - 0x2230 | w8 | x0 | x19 | x23 | x24 | x25 | x8
  let mut v64: *mut u8; // d0 | stack - 0x1980 | stack - 0x19a0 | stack - 0x19b1 | stack - 0x19b3 | stack - 0x19b7 | stack - 0x19b8 | stack - 0x19c0 | stack - 0x1b50 | stack - 0x1dc8 | stack - 0x1ef0 | stack - 0x200 | stack - 0x2258 | stack - 0x22a0 | stack - 0x22a4 | w22 | w24 | w28 | w8 | x19 | x24 | x27 | x8 | x9
  let mut v65: [u8; 16]; // q0 | stack - 0x1bf0 | stack - 0x1bf8 | stack - 0x1e30 | x19 | x21 | x24 | x26 | x8 | x9
  let mut v66: i64; // d1 | q0 | stack - 0x1a0 | stack - 0x1ae8 | stack - 0x1c48 | x8
  let mut v67: *mut u64; // stack - 0x1bd0 | stack - 0x1e00 | x8
  let mut v68: *mut u64; // d0 | stack - 0x1ce0 | stack - 0x208
  let mut v69: i64; // stack - 0x1988 | stack - 0x1ed8 | x1 | x8
  let mut v70: u64; // stack - 0x1f4 | stack - 0x1f7 | stack - 0x1f8 | w8
  let mut v71: i64; // stack - 0x1dd8 | stack - 0x2278 | x8
  let mut v72: u64; // stack - 0x1d40
  let mut v73: *mut u64; // d0 | stack - 0x1e00 | stack - 0x1f38 | x8
  let mut v74: *mut u64; // d0 | stack - 0x1b58 | stack - 0x1d10 | stack - 0x1e30 | x0 | x8
  let mut v75: *mut u64; // d0 | stack - 0x1bd0 | stack - 0x1e00 | stack - 0x1f38 | x8
  let mut v76: *mut u64; // d0 | stack - 0x1cb0 | stack - 0x208
  let mut v77: bool; // tmpzr | w8 | zr
  let mut v78: u8; // stack - 0x2260 | tmpzr | w20 | w25 | w8 | w9 | zr
  let mut v79: i64; // stack - 0x19b8 | stack - 0x1c70 | stack - 0x2288 | tmp_ldxn | x0 | x11 | x19 | x20 | x24 | x25 | x3 | x8 | x9
  let mut v80: *mut u64; // d0 | stack - 0x19a8 | stack - 0x19b0 | stack - 0x19b8 | stack - 0x1b48 | stack - 0x1b58 | stack - 0x1b80 | stack - 0x1bf0 | stack - 0x1d68 | stack - 0x1ea0 | stack - 0x208 | stack - 0x2230 | stack - 0x2248 | x0 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x8
  let mut v81: *mut u64; // d0 | stack - 0x1ea0 | stack - 0x208 | stack - 0x2230 | stack - 0x2248 | x0 | x10 | x19 | x21 | x22 | x23 | x26 | x8 | x9
  let mut v82: *mut [u8; 16]; // x0 | x23 | x8
  let mut v83: *mut (); // stack - 0x19b0 | stack - 0x2230 | stack - 0x2238 | stack - 0x2278 | x0 | x1 | x10 | x11 | x20 | x3 | x4 | x5 | x8 | x9
  let mut v84: i64; // stack - 0x19a7 | x0 | x1 | x17
  let mut v85: *mut *mut u64; // x0
  let mut v86: *mut u64; // x0
  let mut v87: u64; // q1 | stack - 0x1810 | stack - 0x1820 | stack - 0x19a0 | stack - 0x1bf0 | stack - 0x1bf8 | stack - 0x1c80 | stack - 0x218 | x0 | x1 | x19 | x2 | x20 | x21 | x24
  let mut v88: u64; // x10 | x19 | x2 | x21 | x22 | x28 | x8 | x9
  let mut v89: *mut i64; // stack - 0x19b8 | x10 | x8
  let mut v90: *mut u8; // x8
  let mut v91: *mut u64; // stack - 0x1f0 | x0 | x19 | x20 | x21 | x26 | x8
  let mut v92: i64; // stack - 0x1dd8 | stack - 0x1ff | stack - 0x2278 | tmp_ldxn | x0 | x14 | x21 | x8
  let mut v93: *mut u64; // x20 | x8
  let mut v94: u64; // stack - 0x2258 | x19 | x21 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v95: u64; // x19 | x20 | x25 | x28 | x9
  let mut v96: *mut u8; // stack - 0x2248 | x10 | x23
  let mut v97: u64; // x10
  let mut v98: *mut u64; // d0 | stack - 0x1ea0 | stack - 0x2248 | x11 | x13 | x21 | x22 | x23 | x26
  let mut v99: *mut i32; // x11
  let mut v100: [u8; 8]; // stack - 0x19b0 | stack - 0x19c0 | stack - 0x1b48 | stack - 0x1bf0 | stack - 0x210 | stack - 0x2228 | stack - 0x22b0 | x19 | x25 | x8
  let mut v101: *mut u64; // d1 | q0 | stack - 0x1998 | stack - 0x19a8 | stack - 0x19b8 | stack - 0x1b80 | stack - 0x1da8 | stack - 0x1e98 | stack - 0x208 | stack - 0x2240 | stack - 0x2258 | x0 | x19 | x20 | x21 | x23 | x24 | x25 | x27 | x28 | x9
  let mut v102: i64; // stack - 0x19c0 | stack - 0x1c70 | stack - 0x1e0 | stack - 0x210 | tmp_ldxn | x0 | x1 | x20 | x21 | x24 | x26 | x3 | x8
  let mut v103: *mut u64; // stack - 0x1998 | stack - 0x1b80 | stack - 0x1c00 | stack - 0x2240 | x19 | x20 | x23 | x25 | x8 | x9
  let mut v104: u64; // stack - 0x19af | x0 | x15 | x20
  let mut v105: u64; // stack - 0x1bf0 | x19 | x20 | x21 | x26 | x28 | x8
  let mut v106: *mut u64; // d0 | q0 | stack - 0x1980 | stack - 0x19b0 | stack - 0x1b40 | stack - 0x1b48 | stack - 0x1b58 | stack - 0x1e98 | stack - 0x1ea0 | stack - 0x1ed0 | stack - 0x208 | stack - 0x2230 | stack - 0x2248 | x19 | x20 | x21 | x22 | x23 | x26 | x8
  let mut v107: *mut u8; // stack - 0x19c0 | x10 | x23
  let mut v108: *mut u8; // stack - 0x2248 | x10 | x23
  let mut v109: u8; // stack - 0x19a0 | stack - 0x1db0 | stack - 0x1dc8 | stack - 0x200 | stack - 0x22a0 | w24 | w28 | w8
  let mut v110: *mut u64; // stack - 0x19b8 | stack - 0x1b50 | stack - 0x1b58 | stack - 0x208 | stack - 0x210 | stack - 0x2248 | x0 | x21 | x24 | x25 | x26
  let mut v111: u64; // x2 | x20 | x25
  let mut v112: *mut u8; // stack - 0x1ee8 | stack - 0x2248 | x0 | x10 | x20 | x23 | x26
  let mut v113: u64; // stack - 0x19b0 | stack - 0x1bf0 | stack - 0x2250 | x21 | x26
  let mut v114: *mut u64; // stack - 0x1980 | stack - 0x19b8 | stack - 0x19c0 | stack - 0x1b50 | stack - 0x1b58 | stack - 0x200 | stack - 0x208 | stack - 0x210 | stack - 0x2258 | x0 | x19 | x23 | x24 | x25 | x27
  let mut v115: u8; // stack - 0x19a0 | stack - 0x19b8 | stack - 0x1dc8 | stack - 0x22a0 | stack - 0x22a4 | w24 | w28 | w8
  let mut v116: *mut u64; // stack - 0x1b48 | x24 | x28
  let mut v117: [u8; 16]; // d0 | q0 | q1 | stack - 0x1bf8 | stack - 0x1e30 | x1:x0
  let mut v118: *mut u64; // stack - 0x22b8 | x0 | x8
  let mut v119: u64; // stack - 0x19c0 | stack - 0x1dd0 | stack - 0x2248 | x11 | x8
  let mut v120: *mut i64; // stack - 0x19b8 | stack - 0x2200 | x8
  let mut v121: u64; // stack - 0x2060
  let mut v122: u64; // stack - 0x1f30
  let mut v123: [u8; 16]; // q1 | stack - 0x1df0 | stack - 0x1f28
  let mut v124: u64; // stack - 0x1f18
  let mut v125: u8; // stack - 0x1f10 | w9
  let mut v126: i64; // stack - 0x1f0f | x10
  let mut v127: i64; // stack - 0x1f07 | x11
  let mut v128: i32; // stack - 0x1eff | w14 | w8
  let mut v129: *mut u64; // stack - 0x19b8 | stack - 0x19c0 | stack - 0x1ef0 | x19 | x8
  let mut v130: *mut u8; // stack - 0x19b0 | stack - 0x1ee8 | x10 | x20 | x26 | x8
  let mut v131: *mut u64; // stack - 0x1980 | stack - 0x19b0 | stack - 0x1eb0 | stack - 0x1ed0 | x20 | x8
  let mut v132: [u8; 16]; // q1 | stack - 0x1eb0 | x8
  let mut v133: *mut u64; // d0 | stack - 0x1ea0 | x26
  let mut v134: *mut u64; // q0 | stack - 0x1e98 | x21
  let mut v135: *mut u64; // d1 | q0 | stack - 0x1b48 | stack - 0x1d00 | stack - 0x1e20
  let mut v136: *mut u64; // d1 | q1 | stack - 0x1b40 | stack - 0x1cf8 | stack - 0x1e18
  let mut v137: *mut i64; // q1 | stack - 0x1b38 | stack - 0x1cf0 | stack - 0x1e10 | x9
  let mut v138: u64; // d0 | q0 | stack - 0x1bc8 | stack - 0x1df8 | stack - 0x1f30
  let mut v139: u64; // q0 | stack - 0x1bc0 | stack - 0x1df0
  let mut v140: u64; // stack - 0x1bb8 | stack - 0x1de8
  let mut v141: u64; // stack - 0x1bb0 | stack - 0x1de0 | stack - 0x1f18 | x8
  let mut v142: u64; // stack - 0x1dd0 | stack - 0x2248 | x11 | x8
  let mut v143: u8; // stack - 0x19a0 | stack - 0x1dc8 | stack - 0x22a0 | w24 | w28 | w8
  let mut v144: u32; // stack - 0x1dc7 | stack - 0x2290 | w12 | w19 | w22
  let mut v145: u16; // stack - 0x199b | stack - 0x1dc3 | stack - 0x2298 | w14 | w22
  let mut v146: u8; // stack - 0x1999 | stack - 0x1dc1 | stack - 0x2294 | w13 | w20
  let mut v147: *mut u64; // stack - 0x1dc0
  let mut v148: *mut u64; // stack - 0x1db8 | stack - 0x208 | stack - 0x2230 | x19 | x23 | x8
  let mut v149: u8; // stack - 0x1db0 | stack - 0x200 | stack - 0x22a0 | w24
  let mut v150: u32; // stack - 0x1daf | w21
  let mut v151: u16; // stack - 0x1dab
  let mut v152: u8; // stack - 0x1da9 | w8
  let mut v153: *mut u64; // d1 | stack - 0x19a8 | stack - 0x1da8 | x20
  let mut v154: u64; // d0 | stack - 0x1c80 | stack - 0x1da0
  let mut v155: u64; // q0 | stack - 0x1c78 | stack - 0x1d98
  let mut v156: u64; // d1 | stack - 0x1c70 | stack - 0x1d90
  let mut v157: u64; // q1 | stack - 0x1c68 | stack - 0x1d88
  let mut v158: *mut u64; // d0 | stack - 0x1980 | stack - 0x1c60 | stack - 0x1d80
  let mut v159: u64; // q0 | stack - 0x1978 | stack - 0x1c58 | stack - 0x1d78
  let mut v160: u64; // stack - 0x1970 | stack - 0x1c50 | stack - 0x1d70 | x8 | x9
  let mut v161: *mut u64; // stack - 0x1b80 | stack - 0x1d68 | x23
  let mut v162: [u8; 16]; // q0 | stack - 0x1c20 | stack - 0x1d60
  let mut v163: u64; // q0 | stack - 0x1d38
  let mut v164: *mut u64; // q0 | stack - 0x1b50 | stack - 0x1d08 | stack - 0x1e28
  let mut v165: *mut u64; // d1 | stack - 0x1b48 | stack - 0x1d00 | stack - 0x1e20
  let mut v166: *mut i64; // stack - 0x1b38 | stack - 0x1cf0 | stack - 0x1e10 | x9
  let mut v167: *mut u64; // q0 | stack - 0x1b48 | stack - 0x1cd8
  let mut v168: *mut u64; // q0 | stack - 0x1ca8
  let mut v169: [u8; 16]; // d1 | q0 | q1 | stack - 0x1988 | stack - 0x1990 | stack - 0x1c0 | stack - 0x1c70 | stack - 0x1c8 | x19 | x20 | x26 | x8 | x9
  let mut v170: *mut u64; // d0 | d1 | stack - 0x1980 | stack - 0x1b8 | stack - 0x1c60
  let mut v171: u64; // q0 | q1 | stack - 0x1978 | stack - 0x1b0 | stack - 0x1c58
  let mut v172: u64; // d0 | d1 | stack - 0x1970 | stack - 0x1a8 | stack - 0x1c50 | x8 | x9
  let mut v173: i64; // q0 | q1 | stack - 0x1a0 | stack - 0x1ae8 | stack - 0x1c48 | x8
  let mut v174: u64; // d0 | stack - 0x198 | stack - 0x1c40
  let mut v175: u64; // q0 | stack - 0x190 | stack - 0x1c38
  let mut v176: u64; // d1 | stack - 0x188 | stack - 0x1c30
  let mut v177: u64; // q1 | stack - 0x180 | stack - 0x1c28
  let mut v178: u64; // d1 | q1 | stack - 0x1b68 | stack - 0x1c10 | stack - 0x1f8
  let mut v179: u64; // q1 | stack - 0x1b60 | stack - 0x1c08 | stack - 0x1f0 | x8
  let mut v180: *mut i64; // q1 | stack - 0x1bd8 | stack - 0x1e10 | x9
  let mut v181: u64; // d0 | stack - 0x1bc8 | stack - 0x1df8
  let mut v182: u64; // q0 | stack - 0x1bc0 | stack - 0x1df0
  let mut v183: u64; // stack - 0x1bb8 | stack - 0x1de8
  let mut v184: u64; // stack - 0x1bb0 | stack - 0x1de0 | x8
  let mut v185: *mut u64; // q0 | stack - 0x1b98 | stack - 0x1e20
  let mut v186: *mut u64; // d1 | stack - 0x1b90 | stack - 0x1e18
  let mut v187: *mut i64; // q1 | stack - 0x1b88 | stack - 0x1e10 | x8 | x9
  let mut v188: u64; // d0 | stack - 0x1b78 | stack - 0x1bc8 | stack - 0x1df8
  let mut v189: u64; // d1 | q0 | stack - 0x1b70 | stack - 0x1bc0 | stack - 0x1df0 | stack - 0x200
  let mut v190: u64; // d1 | q1 | stack - 0x1b68 | stack - 0x1bb8 | stack - 0x1de8 | stack - 0x1f8
  let mut v191: u64; // q1 | stack - 0x1b60 | stack - 0x1bb0 | stack - 0x1de0 | stack - 0x1f0 | x8
  let mut v192: *mut u64; // d0 | q0 | stack - 0x19b8 | stack - 0x1b50 | stack - 0x1b58 | stack - 0x1cb0 | stack - 0x1ce0 | stack - 0x1d08 | stack - 0x1e28 | stack - 0x200 | stack - 0x208 | stack - 0x210 | x0 | x24 | x25 | x27 | x8
  let mut v193: *mut u64; // d1 | q0 | stack - 0x19b0 | stack - 0x1b48 | stack - 0x1ca8 | stack - 0x1cd8 | stack - 0x1d00 | stack - 0x1e20 | x19 | x22 | x28 | x8
  let mut v194: *mut u64; // q1 | stack - 0x1b40 | stack - 0x1cf8 | stack - 0x1e18 | x8
  let mut v195: *mut i64; // d0 | stack - 0x1b38 | stack - 0x1cf0 | stack - 0x1e10 | stack - 0x1f0 | x9
  let mut v196: [u8; 16]; // d0 | q0 | q1 | stack - 0x1b18 | stack - 0x1b20 | stack - 0x1c80 | stack - 0x1d0 | stack - 0x1d8
  let mut v197: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1b08 | stack - 0x1b10 | stack - 0x1c0 | stack - 0x1c70 | stack - 0x1c8 | x8
  let mut v198: *mut u64; // d0 | d1 | q1 | stack - 0x1b00 | stack - 0x1b8 | stack - 0x1c60
  let mut v199: u64; // d0 | q0 | q1 | stack - 0x1af8 | stack - 0x1b0 | stack - 0x1c58
  let mut v200: u64; // d0 | q0 | stack - 0x1a8 | stack - 0x1af0 | stack - 0x1c50
  let mut v201: u64; // d0 | q1 | stack - 0x198 | stack - 0x1ae0 | stack - 0x1c40
  let mut v202: u64; // d0 | q0 | stack - 0x190 | stack - 0x1ad8 | stack - 0x1c38
  let mut v203: [u8; 16]; // d0 | q0 | q2 | stack - 0x180 | stack - 0x188 | stack - 0x1ac8 | stack - 0x1ad0 | stack - 0x1c28 | stack - 0x1c30 | x8
  let mut v204: u32; // stack - 0x19af | stack - 0x19b0
  let mut v205: u32; // stack - 0x19ac
  let mut v206: u32; // stack - 0x19a4 | stack - 0x1f4
  let mut v207: u32; // stack - 0x199f | stack - 0x19a0 | stack - 0x1dc8 | stack - 0x1f0 | stack - 0x22a0 | w24 | w28 | w8
  let mut v208: u8; // stack - 0x199c
  let mut v209: u16; // stack - 0x199b | stack - 0x2298 | w14 | w22
  let mut v210: u8; // stack - 0x1999 | stack - 0x2294 | w13 | w20
  let mut v211: *mut u64; // d0 | d1 | stack - 0x1998 | stack - 0x19a8 | stack - 0x1da8 | x20 | x27 | x8
  let mut v212: *mut u64; // d0 | stack - 0x1980 | stack - 0x1eb0 | stack - 0x1ed0 | x20 | x27 | x8
  let mut v213: u64; // q0 | stack - 0x1978
  let mut v214: u64; // stack - 0x1970 | x8
  let mut v215: u64; // stack - 0x1810 | stack - 0x1820 | stack - 0x218 | x0 | x24
  let mut v216: u64; // stack - 0x1818 | x1 | x22
  let mut v217: u64; // stack - 0x1810 | stack - 0x1820 | stack - 0x218 | x0 | x24
  let mut v218: u32; // stack - 0x12a8
  let mut v219: u64; // stack - 0x1060
  let mut v220: [u8; 7]; // stack - 0x1ff
  let mut v221: u32; // stack - 0x1f0
  let mut v222: u32; // stack - 0x1ec
  let mut v223: u8; // stack - 0x1e8
  let mut v224: [u8; 7]; // stack - 0x1e7
  let mut v225: i64; // d1 | stack - 0x1b28 | stack - 0x1e0 | x21
  let mut v226: u64; // d0 | q1 | stack - 0x1b20 | stack - 0x1d8
  let mut v227: u64; // d0 | q0 | stack - 0x1b18 | stack - 0x1d0
  let mut v228: u64; // d0 | q0 | stack - 0x1b10 | stack - 0x1c8
  let mut v229: u64; // d1 | q0 | stack - 0x1b08 | stack - 0x1c0
  let mut v230: *mut u64; // d0 | q1 | stack - 0x1b00 | stack - 0x1b8
  let mut v231: u64; // d0 | q0 | stack - 0x1af8 | stack - 0x1b0
  let mut v232: u64; // d0 | d1 | q0 | stack - 0x1a8 | stack - 0x1af0
  let mut v233: i64; // d1 | q0 | q1 | stack - 0x1a0 | stack - 0x1ae8
  let mut v234: u64; // d0 | q1 | stack - 0x198 | stack - 0x1ae0
  let mut v235: u64; // d0 | q0 | stack - 0x190 | stack - 0x1ad8
  let mut v236: u64; // d0 | d1 | q0 | stack - 0x188 | stack - 0x1ad0
  let mut v237: u64; // q0 | q1 | stack - 0x180 | stack - 0x1ac8 | x8
  
  v219 = 0;
  v121 = 0;
  v78 = a6 == 0x18;
  if 0x19 <= a6 {
    v78 = 0x2;
  }
  __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(&mut v44,a0);
  v100 = 8;
  v46 = 0;
  v129 = 0x8 as *mut u64;
  v130 = core::ptr::null_mut__;
  if *((a2 as i64 + 0x28) as *mut i64) != 0 { // branch-flip
    v112 = core::ptr::null_mut__;
    v102 = *((a2 as i64 + 0x28) as *mut i64) << 5;
    v91 = (*((a2 as i64 + 0x20) as *mut i64) + 0x10) as *mut u64;
    v100 = 8;
    loop {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE36aliases_between_equal_visible_rangesB1q_B1q_EB8_(&mut v45,a5,*v91,v91[1],a4,v91[-2],v91[-1]);
      v116 = v193;
      v114 = v192;
      v106 = v45;
      if v45 == 0xffffffffffffffff as *mut u64 {
        v63 = 0x29 as *mut u64;
        v47._0_8_ = 0x1091dcca1;
        v220 = ((v192 as u64) >> 8) as [u8; 7];
        v51 = v192 as u8;
        v48._0_8_ = 0xffffffffffffffff;
        v80 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(v47,v48) as *mut u64;
        v106 = CONCAT44(v205,v204) as *mut u64;
        /* kuna: unstructured goto to label_105d9769c */ panic!("kuna: unstructured goto to label_105d9769c");
      }
      if v193 <= ((v46 - v112 as i64) as *mut u64) { // branch-flip
        if v193 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105d95a8c */ panic!("kuna: unstructured goto to label_105d95a8c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v46,v112,v193,8,0x78);
        v100 = v129 as [u8; 8];
        v112 = v130;
// label_105d95a8c:
        memcpy((v100 as i64 + v112 as i64 * 0xf * 8) as *mut u64,v114,v116 as i64 * 0x78);
      }
      v112 = &mut v112[v116 as i64];
      v130 = v112;
      if v106 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v106 as i64 * 0x78,8);
      }
      v91 = &mut v91[4];
      v102 -= 0x20;
      if !(v102 != 0) {
        break;
      }
    }
  }
  else {
    v112 = core::ptr::null_mut__;
  }
  if *((a2 as i64 + 0x58) as *mut u8) == b'\0' {
    v102 = *((a2 as i64 + 0x10) as *mut i64);
    /* kuna: unstructured goto to label_105d95b90 */ panic!("kuna: unstructured goto to label_105d95b90");
  }
  if *((a2 as i64 + 0x58) as *mut u8) != 0x2 {
    v107 = *((a2 as i64 + 8) as *mut *mut u8);
    v102 = *((a2 as i64 + 0x10) as *mut i64);
    /* kuna: unstructured goto to label_105d95ba4 */ panic!("kuna: unstructured goto to label_105d95ba4");
  }
  v102 = *((a2 as i64 + 0x10) as *mut i64);
  if v102 == 0 {
    /* kuna: unstructured goto to label_105d95bf4 */ panic!("kuna: unstructured goto to label_105d95bf4");
  }
  v107 = *((a2 as i64 + 8) as *mut *mut u8);
  if v125 == 0x1 {
    if (((*((a4 as i64 + 0x310) as *mut u8) & 1 != 0 && ((v126 == *((a4 as i64 + 0x311) as *mut i64) && v127 == *((a4 as i64 + 0x319) as *mut i64)) && v128 == *((a4 as i64 + 0x321) as *mut i32))) && (*((a5 as i64 + 0x310) as *mut u8) & 1 != 0)) && ((v126 == *((a5 as i64 + 0x311) as *mut i64) && v127 == *((a5 as i64 + 0x319) as *mut i64)) && v128 == *((a5 as i64 + 0x321) as *mut i32))) {
      /* kuna: unstructured goto to label_105d95dd0 */ panic!("kuna: unstructured goto to label_105d95dd0");
    }
    /* kuna: unstructured goto to label_105d9601c */ panic!("kuna: unstructured goto to label_105d9601c");
  }
  if (*((a4 as i64 + 0x310) as *mut u8) & 1 != 0 || (*((a5 as i64 + 0x310) as *mut u8) & 1 != 0)) {
    /* kuna: unstructured goto to label_105d9601c */ panic!("kuna: unstructured goto to label_105d9601c");
  }
// label_105d95dd0:
  if v49[0] == 0 {
    v48._0_8_ = 1;
    if v120 == core::ptr::null_mut__ {
      v48._0_8_ = 2;
    }
// label_105d95e9c:
    v56 = 0;
    v205 = ((&mut v44 as u64) >> 0x20) as u32;
    v204 = SUB84(&mut v44,0);
    v64 = v120 as *mut u64;
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(v48);
    memcpy(v47,v48,0x120);
    loop {
      if ((v70 as u32 == 0 || (v89 = *(&mut (&mut v51)[(v70 as u32) as u64 * 0x10] as *mut *mut i64), *v89 != 1)) || (v94 = (&mut v70)[(v70 as u32) as u64 * 2], *(&mut v89[0x43] as *mut u32) <= v94)) {
        v89 = *((a4 as i64 + 0x20) as *mut *mut i64);
        if *((a4 as i64 + 8) as *mut i64) != 0 { // branch-flip
          if v89 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105d97f90 */ panic!("kuna: unstructured goto to label_105d97f90");
          }
          v48._0_8_ = 0;
          v89 = (a4 as i64 + 8) as *mut i64;
        }
        else {
          v48._0_8_ = 1;
          if v89 == core::ptr::null_mut__ {
            v48._0_8_ = 2;
          }
        }
        v56 = 0;
        v205 = ((a4 as u64) >> 0x20) as u32;
        v204 = SUB84(a4,0);
        v64 = v89 as *mut u64;
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(v48);
        memcpy(v47,v48,0x120);
        /* kuna: unstructured goto to label_105d95f90 */ panic!("kuna: unstructured goto to label_105d95f90");
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE4nextB18_(v47);
      if !(v89[v94 * 0xd + 0x44] == 0) {
        break;
      }
    }
    /* kuna: unstructured goto to label_105d9601c */ panic!("kuna: unstructured goto to label_105d9601c");
  }
  if v120 == core::ptr::null_mut__ {
    v48._0_8_ = 0;
    v120 = v49;
    /* kuna: unstructured goto to label_105d95e9c */ panic!("kuna: unstructured goto to label_105d95e9c");
  }
// label_105d97f90:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105d97fa8:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v116);
// label_105d97fb4:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  /* kuna: unstructured goto to label_105d97fc0 */ panic!("kuna: unstructured goto to label_105d97fc0");
  while  {
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE4nextB18_(v47);
    v89[v94 * 0xd + 0x44] == 0
  } {
// label_105d95f90:
    if ((v70 as u32 == 0 || (v89 = *(&mut (&mut v51)[(v70 as u32) as u64 * 0x10] as *mut *mut i64), *v89 != 1)) || (v94 = (&mut v70)[(v70 as u32) as u64 * 2], *(&mut v89[0x43] as *mut u32) <= v94)) {
      if ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22has_unbounded_fragmentB7_(a5) & 1 == 0 && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22has_unbounded_fragmentB7_(v52) & 1 == 0)) && ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22has_unbounded_fragmentB7_(a4 as i64 + 0x118) & 1 == 0 && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22has_unbounded_fragmentB7_(a5 as i64 + 0x118) & 1 == 0)))) {
        v79 = 0;
        /* kuna: unstructured goto to label_105d97970 */ panic!("kuna: unstructured goto to label_105d97970");
      }
      break;
    }
  }
  /* kuna: unstructured goto to label_105d9601c */ panic!("kuna: unstructured goto to label_105d9601c");
// label_105d96ee4:
  v106 = core::ptr::null_mut__;
  v80 = v98;
  /* kuna: unstructured goto to label_105d96b20 */ panic!("kuna: unstructured goto to label_105d96b20");
  while  {
    v108 = &mut v107[v79];
    v79 += 0x38;
    *v108 == b'\0'
  } {
// label_105d97970:
    if v102 * 0x38 == v79 {
      if v112 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105d95ba4 */ panic!("kuna: unstructured goto to label_105d95ba4");
      }
      v79 = v112 as i64 * 0x78;
      v99 = (v100 as i64 + 0x39) as *mut i32;
      /* kuna: unstructured goto to label_105d97bd8 */ panic!("kuna: unstructured goto to label_105d97bd8");
    }
  }
// label_105d95b90:
  if v102 == 0 {
// label_105d95bf4:
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE12join_aliasesB1q_EB8_(&mut v44,a5);
    v64 = v129;
    v48._0_8_ = v46 as [u8; 8];
// label_105d95c00:
    v205 = ((v130 as u64) >> 0x20) as u32;
    v204 = SUB84(v130,0);
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEEB8_(&mut v44,v48);
    /* kuna: unstructured goto to label_105d95c18 */ panic!("kuna: unstructured goto to label_105d95c18");
  }
  v107 = *((a2 as i64 + 8) as *mut *mut u8);
// label_105d9601c:
  __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE30join_distinct_merge_insertionsB1q_EB8_(&mut v44,a5);
  v100 = (v102 << 5) as *mut u64;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v100,8);
  if v79 == 0 {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v100); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v64 = v79 as *mut u64;
  v48._0_8_ = v102 as [u8; 8];
  v206 = 0;
  v56 = 0;
  v80 = core::ptr::null_mut__;
  v210 = 0;
  v209 = 0;
  v208 = 0;
  v207 = 8;
  v211 = core::ptr::null_mut__;
  v106 = 0x48 as *mut u64;
  v57 = 0;
  v69 = 8;
  v212 = core::ptr::null_mut__;
  v54 = core::ptr::null_mut__;
  v112 = v107;
  v108 = v107;
  v101 = core::ptr::null_mut__;
// label_105d960b0:
  loop {
    v205 = ((v80 as u64) >> 0x20) as u32;
    v204 = SUB84(v80,0);
    v53 = core::ptr::null_mut__;
    v65._0_16_ = ZEXT816(8);
    v96 = &mut v112[0x38];
    v55._0_16_ = ZEXT816(8) << 0x40;
    v28._8_8_ = 0;
    v28._0_8_ = v169._8_8_;
    v169._0_16_ = v28._0_16_ << 0x40;
    if *v112 == 0x1 {
      v54 = &mut v101[2];
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v53);
      *(v65._0_8_ as *mut u8) = 0xff;
      *((v65._0_8_ + 8) as *mut u64) = 0;
      *((v65._0_8_ + 0x10) as *mut u8) = 0;
      *((v65._0_8_ + 0x40) as *mut u8) = 2;
      v65._8_8_ = 1;
      v94 = *(&mut v108[8] as *mut u64);
      v1 = *(&mut v108[0x10] as *mut u64);
      v80 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a4,1,v94,v1,a1,&mut v54,&mut v53,v55) as *mut u64;
      if v80 == core::ptr::null_mut__ {
        v103 = v54;
        v87 = v65._8_8_;
        v80 = v65._8_8_ as *mut u64;
        if v108[1] & 1 != 0 {
          if v65._8_8_ as *mut u64 == v53 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v53);
          }
          v90 = (v65._0_8_ + v87 * 0x48) as *mut u8;
          *v90 = 0xff;
          v54 = (v103 as i64 + 1) as *mut u64;
          *(&mut v90[8] as *mut u64) = 0;
          v90[0x10] = 4;
          v90[0x40] = 2;
          v80 = (v87 + 1) as *mut u64;
          v65._8_8_ = v80 as u64;
        }
        v54 = (v54 as i64 + 0xd) as *mut u64;
        if v80 == v53 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v53);
        }
        v90 = (v65._0_8_ + v80 as i64 * 0x48) as *mut u8;
        *v90 = 0xff;
        *(&mut v90[8] as *mut u64) = 0;
        v90[0x10] = 1;
        v90[0x40] = 2;
        v65._8_8_ = (v80 as i64 + 1) as u64;
        v80 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a3,0,*(&mut v108[0x18] as *mut u64),*(&mut v108[0x20] as *mut u64),a1,&mut v54,&mut v53,v55) as *mut u64;
        if v80 == core::ptr::null_mut__ {
          v103 = v54;
          v87 = v65._8_8_;
          v80 = v65._8_8_ as *mut u64;
          if v108[2] & 1 != 0 {
            if v65._8_8_ as *mut u64 == v53 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v53);
            }
            v90 = (v65._0_8_ + v87 * 0x48) as *mut u8;
            *v90 = 0xff;
            v54 = (v103 as i64 + 1) as *mut u64;
            *(&mut v90[8] as *mut u64) = 0;
            v90[0x10] = 4;
            v90[0x40] = 2;
            v80 = (v87 + 1) as *mut u64;
            v65._8_8_ = v80 as u64;
          }
          v54 = &mut v54[1];
          if v80 == v53 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v53);
          }
          v90 = (v65._0_8_ + v80 as i64 * 0x48) as *mut u8;
          *v90 = 0xff;
          *(&mut v90[8] as *mut u64) = 0;
          v90[0x10] = 2;
          v90[0x40] = 2;
          v65._8_8_ = (v80 as i64 + 1) as u64;
          v80 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a5,2,*(&mut v108[0x28] as *mut u64),*(&mut v108[0x30] as *mut u64),a1,&mut v54,&mut v53,v55) as *mut u64;
          if v80 == core::ptr::null_mut__ {
            v80 = v54;
            v87 = v65._8_8_;
            v100 = v65._8_8_ as [u8; 8];
            if v108[3] & 1 != 0 {
              if v65._8_8_ as *mut u64 == v53 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v53);
              }
              v90 = (v65._0_8_ + v87 * 0x48) as *mut u8;
              *v90 = 0xff;
              v54 = (v80 as i64 + 1) as *mut u64;
              *(&mut v90[8] as *mut u64) = 0;
              v90[0x10] = 4;
              v90[0x40] = 2;
              v100 = (v87 + 1) as *mut u64;
              v65._8_8_ = v100;
            }
            v54 = (v54 as i64 + 0x11) as *mut u64;
            if v100 == v53 as [u8; 8] {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v53);
            }
            v90 = (v65._0_8_ + v100 as i64 * 0x48) as *mut u8;
            *v90 = 0xff;
            *(&mut v90[8] as *mut u64) = 0;
            v90[0x10] = 3;
            v90[0x40] = 2;
            v65._8_8_ = (v100 as i64 + 1) as u64;
            v79 = CONCAT44(v205,v204);
            /* kuna: unstructured goto to label_105d9633c */ panic!("kuna: unstructured goto to label_105d9633c");
          }
        }
      }
// label_105d9757c:
      if v169._0_8_ != 0 {
        v91 = (v55._8_8_ + 0x18) as *mut u64;
        v102 = v169._0_8_;
        loop {
          v89 = *v91 as *mut i64;
          if v89 != core::ptr::null_mut__ {
            v79 = *v89;
            *v89 = v79 + -1;
            LORelease();
            if v79 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v91);
            }
          }
          v91 = &mut v91[0xf];
          v102 -= 1;
          if !(v102 != 0) {
            break;
          }
        }
      }
      if v55._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55._8_8_,v55._0_8_ * 0x78,8);
      }
      if v53 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65._0_8_,v53 as i64 * 0x48,8);
      }
      if v48._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,(v48._0_8_ as i64) << 5,8);
      }
      if CONCAT44(v206,v56) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v210,CONCAT25(v209,CONCAT14(v208,v207))),CONCAT44(v206,v56) * 0x48,8);
      }
      if v212 != core::ptr::null_mut__ {
        v91 = (v69 + 0x18) as *mut u64;
        v106 = v212;
        loop {
          v89 = *v91 as *mut i64;
          if v89 != core::ptr::null_mut__ {
            v102 = *v89;
            *v89 = v102 + -1;
            LORelease();
            if v102 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v91);
            }
          }
          v91 = &mut v91[0xf];
          v106 = (v106 as i64 + -1) as *mut u64;
          if !(v106 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      v106 = CONCAT44(v205,v204) as *mut u64;
      if v57 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v57 * 0x78,8);
        v106 = CONCAT44(v205,v204) as *mut u64;
      }
      /* kuna: unstructured goto to label_105d97698 */ panic!("kuna: unstructured goto to label_105d97698");
    }
    v80 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtB4_7storage16StorageAllocatorEB4_(a5,2,*(&mut v108[0x18] as *mut u64),*(&mut v108[0x20] as *mut u64),a1,&mut v54,&mut v53,v55) as *mut u64;
    if v80 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105d9757c */ panic!("kuna: unstructured goto to label_105d9757c");
    }
    v94 = *(&mut v108[8] as *mut u64);
    v1 = *(&mut v108[0x10] as *mut u64);
    v79 = CONCAT44(v205,v204);
// label_105d9633c:
    if v79 != 0 {
      if v94 < *((v64 as i64 + v79 * 0x20 + -0x18) as *mut u64) {
        v80 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InvalidWorktreeMergeE4fromB1n_(a1) as *mut u64;
        /* kuna: unstructured goto to label_105d9757c */ panic!("kuna: unstructured goto to label_105d9757c");
      }
    }
    if a6 == 0x18 {
      v103 = v101;
      v105 = v65._8_8_;
      v110 = v65._0_8_ as *mut u64;
      loop {
        v113 = v105;
        if v105 == 1 {
// label_105d963f4:
          if v113 <= v105 {
            /* kuna: unstructured goto to label_105d963fc */ panic!("kuna: unstructured goto to label_105d963fc");
          }
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_mid___lencalled__Result::unwrap____on_an__Err__valueretained_insertion_range_splits_a_UTF_8_characterretained_insertion_ranges_must_be_ordered__disjoint__and_within_the_payloadcaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagea_complete_insertion_payload_must_be_retainablesparse_overlay_patch_addresses_past_its_base_overlay_s_visible_extentunbounded_sparse_overlay_base_run_is_not_the_final_runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position_,0x13,0x10993beb0);
// label_105d96990:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
          v80 = CONCAT44(v205,v204) as *mut u64;
          /* kuna: unstructured goto to label_105d9699c */ panic!("kuna: unstructured goto to label_105d9699c");
        }
        if v105 == 0 {
          break;
        }
        v113 = 1;
        v80 = &mut v110[0x11];
        loop {
          v81 = &mut v80[9];
          if *(&mut v80[-9] as *mut u8) != 0x2 || *(v80 as *mut u8) != 0x2 {
            /* kuna: unstructured goto to label_105d963f4 */ panic!("kuna: unstructured goto to label_105d963f4");
          }
          v113 += 1;
          v80 = v81;
          if !(v105 != v113) {
            break;
          }
        }
        v113 = v105;
// label_105d963fc:
        v80 = &mut v110[v113 * 9];
        if *(&mut v110[8] as *mut u8) == 0x2 {
          v63 = v80;
          v47._0_8_ = v110 as [u8; 8];
          v220 = 0;
          v51 = b'\0';
          v222 = 0;
          v221 = 0;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VechEINtB2_12SpecFromIterhINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtB1q_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb13worktree_text17PlannedMergeChunkENtNtNtB1q_3str4iter5BytesNCINvMsk_B2G_NtB2G_21WorktreeTextMergePlan10from_hunksNtNtB2I_7storage16StorageAllocatorB4U_B4U_B4U_Es0_0EE9from_iterB2I_(&mut v45,v47);
          v116 = v193;
          v114 = v192;
          if v193 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v81 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v116,1) as *mut u64;
            if v81 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d97fa8 */ panic!("kuna: unstructured goto to label_105d97fa8");
            }
            memcpy(v81,v114,v116 as u64);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v82 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
            v100 = v81 as [u8; 8];
          }
          else {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v82 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
            v100 = (0x1 as *mut u64) as [u8; 8];
          }
          if v82 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105d96990 */ panic!("kuna: unstructured goto to label_105d96990");
          }
          v117._8_8_ = 1;
          v117._0_8_ = 1;
          *v82 = v117._0_16_;
          *(v82[1] as *mut *mut u64) = v116;
          *(&mut v82[1][8] as *mut [u8; 8]) = v100;
          *(v82[2] as *mut *mut u64) = v116;
          *(&mut v82[2][8] as *mut u64) = 0;
          v100 = v169._0_8_ as [u8; 8];
          if v169._0_8_ == v55._0_8_ {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v55);
          }
          v91 = (v55._8_8_ + v100 as i64 * 0x78) as *mut u64;
          *v91 = v103 as u64;
          v91[1] = v103 as u64;
          v91[2] = v116 as u64;
          v91[3] = v82 as u64;
          v28._0_16_ = *a1;
          v117._0_16_ = a1[1];
          *(&mut v91[4] as *mut [u8; 16]) = v28._0_16_;
          *(&mut v91[6] as *mut [u8; 16]) = v117._0_16_;
          *(&mut v91[8] as *mut u8) = 0;
          *(&mut v91[9] as *mut [u8; 16]) = v28._0_16_;
          *(&mut v91[0xb] as *mut [u8; 16]) = v117._0_16_;
          *(&mut v91[0xd] as *mut u8) = 0;
          *(&mut v91[0xe] as *mut u16) = 1;
          v169._0_8_ = (v100 as i64 + 1) as u64;
          if v45 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v45,1);
          }
        }
        v79 = 0;
        v92 = 0;
        v105 -= v113;
        v81 = &mut v110[8];
        loop {
          v6 = *(v81 as *mut u8) - 2;
          if *(v81 as *mut u8) <= 1 {
            v6 = 1;
          }
          if 2 <= v6 { // branch-flip
            v98 = &mut v110[v79 * 9 + 3];
            if v6 != 2 {
              v98 = &mut v81[-5];
            }
          }
          else if v6 != 0 { // branch-flip
            v98 = &mut v110[v79 * 9 + 2];
          }
          else {
            v98 = (*(&mut v81[-6] as *mut u8) as u64 * 8 + 0x1091ddd20) as *mut u64;
          }
          v92 = *v98 + v92;
          v79 += 1;
          v81 = &mut v81[9];
          v113 -= 1;
          if !(v113 != 0) {
            break;
          }
        }
        v103 = (v92 + v103 as i64) as *mut u64;
        v110 = v80;
      }
    }
    v112 = v96;
    v108 = v96;
    if v78 != b'\0' {
// label_105d96598:
      v100 = v54 as [u8; 8];
      v79 = CONCAT44(v205,v204);
      if v79 as [u8; 8] == v48._0_8_ {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v48);
      }
      v103 = v53;
      v80 = (v64 as i64 + v79 * 0x20) as *mut u64;
      *v80 = v94;
      v80[1] = v1;
      v80[2] = v101 as u64;
      v80[3] = v100 as u64;
      v80 = (v79 + 1) as *mut u64;
      v205 = ((v80 as u64) >> 0x20) as u32;
      v204 = SUB84(v80,0);
      v87 = v65._0_8_;
      v37 = v65._8_8_;
      if (v65._8_8_ as u64) <= ((CONCAT44(v206,v56) - v211 as i64) as u64) { // branch-flip
        v101 = v211;
        if v65._8_8_ != 0 {
          /* kuna: unstructured goto to label_105d965fc */ panic!("kuna: unstructured goto to label_105d965fc");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v56,v211,v65._8_8_,8,0x48);
        v80 = CONCAT44(v205,v204) as *mut u64;
// label_105d965fc:
        v101 = v211;
        v205 = ((v80 as u64) >> 0x20) as u32;
        v204 = SUB84(v80,0);
        memcpy((CONCAT17(v210,CONCAT25(v209,CONCAT14(v208,v207))) + v211 as i64 * 0x48) as *mut (),v87 as *mut (),v37 * 0x48);
        v80 = CONCAT44(v205,v204) as *mut u64;
      }
      v205 = ((v80 as u64) >> 0x20) as u32;
      v204 = SUB84(v80,0);
      v211 = (v101 as i64 + v37) as *mut u64;
      if v103 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v103 as i64 * 0x48,8);
        v80 = CONCAT44(v205,v204) as *mut u64;
      }
      v205 = ((v80 as u64) >> 0x20) as u32;
      v204 = SUB84(v80,0);
      v37 = v55._8_8_;
      v87 = v55._0_8_;
      v38 = v169._0_8_;
      if (v169._0_8_ as u64) <= ((v57 - v212 as i64) as u64) { // branch-flip
        v114 = v212;
        if v169._0_8_ != 0 {
          /* kuna: unstructured goto to label_105d96658 */ panic!("kuna: unstructured goto to label_105d96658");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v57,v212,v169._0_8_,8,0x78);
        v80 = CONCAT44(v205,v204) as *mut u64;
// label_105d96658:
        v114 = v212;
        v205 = ((v80 as u64) >> 0x20) as u32;
        v204 = SUB84(v80,0);
        memcpy((v69 + v212 as i64 * 0x78) as *mut (),v37 as *mut (),v38 * 0x78);
        v80 = CONCAT44(v205,v204) as *mut u64;
      }
      v205 = ((v80 as u64) >> 0x20) as u32;
      v204 = SUB84(v80,0);
      v212 = (v114 as i64 + v38) as *mut u64;
      if v87 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v87 * 0x78,8);
        v80 = CONCAT44(v205,v204) as *mut u64;
      }
      v101 = v100 as *mut u64;
      if v96 == &mut v107[v102 * 0x38] {
        break;
      }
      /* kuna: unstructured goto to label_105d960b0 */ panic!("kuna: unstructured goto to label_105d960b0");
    }
    v79 = v169._0_8_ * 0x78;
    v91 = v55._8_8_ as *mut u64;
    loop {
      v93 = v91;
      if v79 == 0 {
        /* kuna: unstructured goto to label_105d96598 */ panic!("kuna: unstructured goto to label_105d96598");
      }
      v79 -= 0x78;
      v91 = &mut v93[0xf];
      if !(*(&mut v93[0xe] as *mut u8) & 1 == 0) {
        break;
      }
    }
    v220 = ((v93[5] as u64) >> 8) as [u8; 7];
    v51 = v93[5] as u8;
    v28._0_16_ = *(&mut v93[6] as *mut [u8; 16]);
    v222 = SUB164(v28._0_16_,0xc);
    v221 = SUB164(v28._0_16_,8);
    v70._4_4_ = SUB164(v28._0_16_,4);
    v70._0_4_ = SUB164(v28._0_16_,0);
    v224 = ((v93[8] as u64) >> 8) as [u8; 7];
    v223 = v93[8] as u8;
    v63 = v93[4] as *mut u64;
    v47._0_8_ = *v93 as [u8; 8];
    v87 = v93[2];
    if __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE30has_concurrent_alias_for_rangeB1q_EB8_(&mut v44,v47,v87,a4) & 1 == 0 {
      /* kuna: unstructured goto to label_105d96598 */ panic!("kuna: unstructured goto to label_105d96598");
    }
    if v79 != 0 {
      v92 = 0;
      loop {
        v91 = (&mut v93[0xf] as i64 + v92) as *mut u64;
        if *(&mut v91[0xe] as *mut u8) == 0x1 {
          v220 = ((v91[5] as u64) >> 8) as [u8; 7];
          v51 = v91[5] as u8;
          v28._0_16_ = *(&mut v91[6] as *mut [u8; 16]);
          v222 = SUB164(v28._0_16_,0xc);
          v221 = SUB164(v28._0_16_,8);
          v70._4_4_ = SUB164(v28._0_16_,4);
          v70._0_4_ = SUB164(v28._0_16_,0);
          v224 = ((v91[8] as u64) >> 8) as [u8; 7];
          v223 = v91[8] as u8;
          v63 = v91[4] as *mut u64;
          v47._0_8_ = *v91 as [u8; 8];
          v87 = v91[2];
          if __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE30has_concurrent_alias_for_rangeB1q_EB8_(&mut v44,v47,v87,a4) == 0 {
            /* kuna: unstructured goto to label_105d96598 */ panic!("kuna: unstructured goto to label_105d96598");
          }
        }
        v92 += 0x78;
        if !(v79 != v92) {
          break;
        }
      }
    }
    v79 = CONCAT44(v205,v204);
    if v79 as [u8; 8] == v48._0_8_ {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v48);
    }
    v80 = (v64 as i64 + v79 * 0x20) as *mut u64;
    *v80 = v94;
    v80[1] = v1;
    v80[2] = v101 as u64;
    v80[3] = v101 as u64;
    v80 = (v79 + 1) as *mut u64;
    v54 = v101;
    if v169._0_8_ != 0 {
      v91 = (v55._8_8_ + 0x18) as *mut u64;
      v79 = v169._0_8_;
      loop {
        v205 = ((v80 as u64) >> 0x20) as u32;
        v204 = SUB84(v80,0);
        v89 = *v91 as *mut i64;
        if v89 != core::ptr::null_mut__ {
          v92 = *v89;
          *v89 = v92 + -1;
          LORelease();
          if v92 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v91);
            v80 = CONCAT44(v205,v204) as *mut u64;
          }
        }
        v91 = &mut v91[0xf];
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v205 = ((v80 as u64) >> 0x20) as u32;
    v204 = SUB84(v80,0);
    if v55._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55._8_8_,v55._0_8_ * 0x78,8);
      v80 = CONCAT44(v205,v204) as *mut u64;
    }
    v205 = ((v80 as u64) >> 0x20) as u32;
    v204 = SUB84(v80,0);
    if v53 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65._0_8_,v53 as i64 * 0x48,8);
      v80 = CONCAT44(v205,v204) as *mut u64;
    }
    v100 = v101 as [u8; 8];
    if !(v96 != &mut v107[v102 * 0x38]) {
      break;
    }
  }
  v106 = v80;
  v103 = v211;
  v205 = ((v106 as u64) >> 0x20) as u32;
  v204 = SUB84(v106,0);
  v100 = v48._0_8_;
  v101 = v64;
  v113 = CONCAT44(v206,v56);
  v114 = CONCAT17(v210,CONCAT25(v209,CONCAT14(v208,v207))) as *mut u64;
  v59._8_8_ = v69;
  v59._0_8_ = v57;
  v132._0_8_ = v212 as u64;
  v80 = v64;
  if v48._0_8_ == 0xffffffffffffffff {
// label_105d97698:
    /* kuna: unstructured goto to label_105d9769c */ panic!("kuna: unstructured goto to label_105d9769c");
  }
  v131 = v212;
  v110 = v64; // branch-flip
  v58._0_16_ = v59._0_16_;
  v80 = v106;
  if v78 != b'\0' {
    v193 = v106;
    if a6 != 0x18 { // branch-flip
      v45 = v48._0_8_ as *mut u64;
      v192 = v64;
      v47._0_16_ = *a1;
      v28._0_16_ = a1[1];
      v70._4_4_ = SUB164(v28._0_16_,0xc);
      v70._0_4_ = SUB164(v28._0_16_,8);
      v220 = SUB167(v28._0_16_,1);
      v51 = SUB161(v28._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE39apply_replayed_edit_with_payload_rangesB1q_INtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB3f_EEEB8_(v48,&mut v44,v47,&mut v45,a4);
      v12[1]._4_4_ = v205;
      v12[1]._0_4_ = v204;
      v14._4_4_ = v206;
      v14._0_4_ = v56;
      v14._8_4_ = v207;
      v14[0xc] = v208;
      v14._13_2_ = v209;
      v14[0xf] = v210;
      v12[0] = v64 as u64;
      v21._8_8_ = v57;
      v21._0_8_ = v211 as u64;
      if v48._0_4_ & 1 != 0 {
        v86 = v12;
        /* kuna: unstructured goto to label_105d97b9c */ panic!("kuna: unstructured goto to label_105d97b9c");
      }
      v82 = v12 as *mut [u8; 16];
// label_105d96a88:
      v132._0_16_ = v82[1];
      v80 = *(v82[2] as *mut *mut u64);
      v101 = *((v82[2] as i64 + 8) as *mut *mut u64);
      v59._0_16_ = *v82;
      v47._0_16_ = ZEXT816(8) << 0x40;
      v70._4_4_ = 0;
      v70._0_4_ = 0;
      v220 = 0;
      v51 = b'\0';
      v225 = 0;
      v222 = 0;
      v221 = 1;
      v224 = 0;
      v223 = 0;
      v133 = v80; // branch-flip
      v134 = v101;
      if v73 != core::ptr::null_mut__ {
        v204 = 0;
        v218 = 0;
        v48._0_16_ = dat_106fe71f0;
        v45 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_5chunk9RopeChunkNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v48) as *mut u64;
        v192 = core::ptr::null_mut__;
        v195 = core::ptr::null_mut__;
        v110 = v45;
      }
      else {
        v45 = core::ptr::null_mut__;
        v110 = v45;
      }
      if v103 != core::ptr::null_mut__ {
        v77 = 0;
        v110 = &mut v80[v101 as i64 * 2];
        v94 = 0;
        v101 = v114;
// label_105d96b40:
        v5 = *(&mut v101[8] as *mut u8);
        v6 = v5 - 2;
        if v5 <= 1 {
          v6 = 1;
        }
        if 2 <= v6 { // branch-flip
          v81 = &mut v101[3];
        }
        else {
          v81 = &mut v101[2];
          if v6 == 0 {
            v81 = (*(&mut v101[2] as *mut u8) as u64 * 8 + 0x1091ddd20) as *mut u64;
          }
        }
        v1 = *v81 + v94;
        if CARRY8(*v81,v94) {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v48);
          v112 = _merge_payload_length_overflowedaccepted_marker_range_splits_a_UTF_8_charactermerge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
          v87 = 0x1f;
          /* kuna: unstructured goto to label_105d97e1c */ panic!("kuna: unstructured goto to label_105d97e1c");
        }
        if v77 {
          if v106 != core::ptr::null_mut__ {
            v105 = *v106;
            v81 = v80;
            if v1 > v105 {
              /* kuna: unstructured goto to label_105d96bc4 */ panic!("kuna: unstructured goto to label_105d96bc4");
            }
// label_105d96b1c:
            v80 = v81;
          }
          /* kuna: unstructured goto to label_105d96b20 */ panic!("kuna: unstructured goto to label_105d96b20");
        }
        if v80 != v110 { // branch-flip
          v81 = &mut v80[2];
          v105 = *v80;
          v106 = v80;
          v80 = v81;
          if v105 >= v1 {
            /* kuna: unstructured goto to label_105d96b1c */ panic!("kuna: unstructured goto to label_105d96b1c");
          }
// label_105d96bc4:
          v88 = v94;
          if v94 <= v105 {
            v88 = v105;
          }
          v111 = v106[1];
          v95 = v1;
          if v111 <= v1 {
            v95 = v111;
          }
          v102 = v95 - v88;
          if v88 <= v95 && v102 != 0 {
            v88 -= v94;
            if v5 != 2 { // branch-flip
              v109 = *(v101 as *mut u8);
              if v109 != 0xff { // branch-flip
                if !CARRY8(v101[1],v88) {
                  if v109 != b'\0' { // branch-flip
                    if v109 != 0x1 { // branch-flip
                      v83 = a5;
                    }
                    else {
                      v83 = a4;
                    }
                  }
                  else {
                    v83 = a3;
                  }
                  v81 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtB4_7storage16StorageAllocatorB11_EB4_(v83,&mut v101[2],v88,v102,v101[1] + v88,v47,&mut v45) as *mut u64;
                  if v81 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105d96d18 */ panic!("kuna: unstructured goto to label_105d96d18");
                  }
                  /* kuna: unstructured goto to label_105d97e28 */ panic!("kuna: unstructured goto to label_105d97e28");
                }
// label_105d97e04:
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v48);
                v112 = _merge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
                v87 = 0x20;
              }
              else {
// label_105d97de8:
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v48);
                v112 = _merge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
                v87 = 0x17;
              }
            }
            else {
              v95 -= v94;
              if v88 <= v95 {
                v97 = *((*(&mut v101[2] as *mut u8) as u64 * 8 + 0x1091ddd20) as *mut u64);
                if (v95 <= v97 && ((v79 = *((*(&mut v101[2] as *mut u8) as u64 * 8 + 0x10993c038) as *mut i64), v88 == v97 || (((v105 <= v94 || (0xc0 <= *((v79 + v88) as *mut u8))) && ((v95 == v97 || (0xc0 <= *((v79 + v95) as *mut u8))))))))) {
                  v81 = __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v47,v79 + v88,v102) as *mut u64;
                  if v81 == core::ptr::null_mut__ {
                    if v45 != core::ptr::null_mut__ {
                      v92 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v45,0x10994f468);
                      __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v48,v92 + 0x18,*((v92 + 0x10) as *mut u32),1);
                      __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(&mut v45,v48._0_8_,v48._0_8_,v79 + v88,v102);
                    }
                    /* kuna: unstructured goto to label_105d96d18 */ panic!("kuna: unstructured goto to label_105d96d18");
                  }
                  /* kuna: unstructured goto to label_105d97e28 */ panic!("kuna: unstructured goto to label_105d97e28");
                }
              }
// label_105d97d34:
              __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v48);
              v112 = _accepted_marker_range_splits_a_UTF_8_charactermerge_source_is_missingmerge_source_position_overflowedmerge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_;
              v87 = 0x2e;
            }
// label_105d97e1c:
            v81 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(v112,v87,v48) as *mut u64;
            /* kuna: unstructured goto to label_105d97e28 */ panic!("kuna: unstructured goto to label_105d97e28");
          }
// label_105d96d18:
          if v111 <= v1 { // branch-flip
            if v5 != 2 { // branch-flip
              loop {
                v98 = v80;
                if v98 == v110 {
                  /* kuna: unstructured goto to label_105d96ee4 */ panic!("kuna: unstructured goto to label_105d96ee4");
                }
                v105 = *v98;
                v106 = v98;
                if v1 <= v105 {
                  break;
                }
                v88 = v94;
                if v94 <= v105 {
                  v88 = v105;
                }
                v95 = v98[1];
                v105 = v1;
                if v95 <= v1 {
                  v105 = v95;
                }
                if v88 <= v105 && v105 - v88 != 0 {
                  v109 = *(v101 as *mut u8);
                  if v109 == 0xff {
                    /* kuna: unstructured goto to label_105d97de8 */ panic!("kuna: unstructured goto to label_105d97de8");
                  }
                  v111 = v88 - v94;
                  if CARRY8(v101[1],v111) {
                    /* kuna: unstructured goto to label_105d97e04 */ panic!("kuna: unstructured goto to label_105d97e04");
                  }
                  if v109 != 0x2 { // branch-flip
                    if v109 != 0x1 { // branch-flip
                      v83 = a3;
                    }
                    else {
                      v83 = a4;
                    }
                  }
                  else {
                    v83 = a5;
                  }
                  v81 = __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtB4_7storage16StorageAllocatorB11_EB4_(v83,&mut v101[2],v111,v105 - v88,v101[1] + v111,v47,&mut v45) as *mut u64;
                  if v81 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105d97e28 */ panic!("kuna: unstructured goto to label_105d97e28");
                  }
                }
                v80 = &mut v98[2];
                if !(v95 <= v1) {
                  break;
                }
              }
            }
            else {
              loop {
                v98 = v80;
                if v98 == v110 {
                  /* kuna: unstructured goto to label_105d96ee4 */ panic!("kuna: unstructured goto to label_105d96ee4");
                }
                v105 = *v98;
                v106 = v98;
                if v1 <= v105 {
                  break;
                }
                v88 = v94;
                if v94 <= v105 {
                  v88 = v105;
                }
                v111 = v98[1];
                v95 = v1;
                if v111 <= v1 {
                  v95 = v111;
                }
                v102 = v95 - v88;
                if v88 <= v95 && v102 != 0 {
                  v88 -= v94;
                  v97 = *((*(&mut v101[2] as *mut u8) as u64 * 8 + 0x1091ddd20) as *mut u64);
                  v95 -= v94;
                  if (v95 < v88 || v97 < v95 || ((v79 = *((*(&mut v101[2] as *mut u8) as u64 * 8 + 0x10993c038) as *mut i64), v88 != v97 && (((v94 < v105 && (*((v79 + v88) as *mut u8) < 0xc0)) || ((v95 != v97 && (*((v79 + v95) as *mut u8) <= 0xbf)))))))) {
                    /* kuna: unstructured goto to label_105d97d34 */ panic!("kuna: unstructured goto to label_105d97d34");
                  }
                  v81 = __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v47,v79 + v88,v102) as *mut u64;
                  if v81 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105d97e28 */ panic!("kuna: unstructured goto to label_105d97e28");
                  }
                  if v45 != core::ptr::null_mut__ {
                    v92 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v45,0x10994f468);
                    __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v48,v92 + 0x18,*((v92 + 0x10) as *mut u32),1);
                    __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(&mut v45,v48._0_8_,v48._0_8_,v79 + v88,v102);
                  }
                }
                v80 = &mut v98[2];
                if !(v111 <= v1) {
                  break;
                }
              }
            }
            v80 = &mut v106[2];
          }
          else {
          }
        }
        else {
          v106 = core::ptr::null_mut__;
          v80 = v110;
        }
// label_105d96b20:
        v101 = &mut v101[9];
        v77 = 1;
        v94 = v1;
        v75 = v73;
        v138 = v122;
        v141 = v124;
        v136 = v194;
        v28._0_16_ = v47._0_16_;
        v109 = v51;
        v30 = v220;
        v31 = v70 as u32;
        v32 = v70._4_4_;
        v33 = v221;
        v34 = v222;
        v35 = v223;
        v36 = v224;
        v102 = v225;
        if v101 == &mut v114[v103 as i64 * 9] {
          /* kuna: unstructured goto to label_105d96fb0 */ panic!("kuna: unstructured goto to label_105d96fb0");
        }
        /* kuna: unstructured goto to label_105d96b40 */ panic!("kuna: unstructured goto to label_105d96b40");
      }
      v75 = v73;
      v138 = v122;
      v141 = v124;
      v45 = v110;
      v136 = v194;
      v28._0_16_ = v47._0_16_;
      v109 = v51;
      v30 = v220;
      v31 = v70 as u32;
      v32 = v70._4_4_;
      v33 = v221;
      v34 = v222;
      v35 = v223;
      v36 = v224;
      v102 = v225;
      v106 = v101;
// label_105d96fb0:
      v73 = v75; // branch-flip
      v194 = v136;
      v47._0_16_ = v28._0_16_;
      v51 = v109;
      v220 = v30;
      v70._0_4_ = v31;
      v70._4_4_ = v32;
      v221 = v33;
      v222 = v34;
      v223 = v35;
      v224 = v36;
      v225 = v102;
      if v106 != core::ptr::null_mut__ {
        v81 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_merge_payload_selection_exceeds_its_recipemerge_source_sparse_fragments_do_not_cover_the_selected_rangemerge_source_base_range_has_no_backing_blobinsertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_,0x2a) as *mut u64;
// label_105d97e28:
        if v45 != core::ptr::null_mut__ { // branch-flip
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v45);
          if v47._0_8_ != 0 {
            /* kuna: unstructured goto to label_105d97f1c */ panic!("kuna: unstructured goto to label_105d97f1c");
          }
// label_105d97e40:
          v102 = CONCAT44(v70._4_4_,v70 as u32);
        }
        else {
          if v47._0_8_ == 0 {
            /* kuna: unstructured goto to label_105d97e40 */ panic!("kuna: unstructured goto to label_105d97e40");
          }
// label_105d97f1c:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v47._0_8_ as i64 * 0x38,8);
          v102 = CONCAT44(v70._4_4_,v70 as u32);
        }
        v28._0_16_ = v47._0_16_;
        if v102 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v222,v221),v102,1);
          v28._0_16_ = v47._0_16_;
        }
// label_105d97e54:
        v47._0_16_ = v28._0_16_;
        v80 = __RNCINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB8_16WorktreeTextFileNtNtBa_7storage16StorageAllocatorE17apply_merge_innerB19_B19_B19_Es_0Ba_(a1,v81) as *mut u64;
      }
      else {
        v47._0_8_ = SUB168(v28._0_16_,0);
        v42 = v47._0_8_;
        v63 = SUB168(v28._0_16_,8);
        v106 = v63;
        v10._8_8_ = v192 as u64;
        v10._0_8_ = v45 as u64;
        v81 = v63;
        v135 = v193;
        v137 = v195;
        if v47._0_8_ == 0xffffffffffffffff {
          /* kuna: unstructured goto to label_105d97e54 */ panic!("kuna: unstructured goto to label_105d97e54");
        }
        v140 = SUB168(v123._0_16_,8);
        v139 = SUB168(v123._0_16_,0);
        v73 = core::ptr::null_mut__;
        v74 = v45; // branch-flip
        v164 = v192;
        v165 = v193;
        v166 = v195;
        if v102 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v91 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          v100 = &mut v46 as *mut u64;
          if v91 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105d97fb4 */ panic!("kuna: unstructured goto to label_105d97fb4");
          }
          *v91 = 0;
          v91[1] = v102;
          v79 = 1;
        }
        else {
          v79 = 0;
          v91 = 0x8 as *mut u64;
        }
        v100 = &mut v46 as *mut u64;
        __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20edit_content_splices(v48,a1,v59,v91);
        v115 = v64 as u8;
        v39 = v207 as u8;
        if v64 as u8 != 0x2 { // branch-flip
          v101 = v211;
          v119 = v48._0_8_;
          v100 = CONCAT44(v205,v204) as *mut u64;
          v80 = CONCAT44(v206,v56) as *mut u64;
          v19 = CONCAT12(v210,v209);
          v18 = CONCAT12(v210,v209);
          v17 = CONCAT13(v208,v207._1_3_);
          v29 = SUB167(v48._0_16_,9); // branch-flip
          if v102 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v79 << 4,8);
            if v74 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d97ccc */ panic!("kuna: unstructured goto to label_105d97ccc");
            }
// label_105d979e8:
            v94 = v18 as u64;
            if v75 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d979fc */ panic!("kuna: unstructured goto to label_105d979fc");
            }
// label_105d97cec:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v75);
            if v42 != 0 {
              /* kuna: unstructured goto to label_105d97d04 */ panic!("kuna: unstructured goto to label_105d97d04");
            }
// label_105d97a08:
            v94 = v17 as u64 | v94 << 0x20;
          }
          else {
            if v74 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d979e8 */ panic!("kuna: unstructured goto to label_105d979e8");
            }
// label_105d97ccc:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v74);
            v94 = v19 as u64;
            if v75 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d97cec */ panic!("kuna: unstructured goto to label_105d97cec");
            }
// label_105d979fc:
            if v42 == 0 {
              /* kuna: unstructured goto to label_105d97a08 */ panic!("kuna: unstructured goto to label_105d97a08");
            }
// label_105d97d04:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v106,v42 as i64 * 0x38,8);
            v94 = v17 as u64 | v94 << 0x20;
          }
          if CONCAT44(v32,v31) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v34,v33),CONCAT44(v32,v31),1);
          }
          v109 = v39;
// label_105d97a40:
          v208 = (v94 >> 0x18) as u8;
          v210 = (v94 >> 0x30) as u8;
          v209 = (v94 >> 0x20) as u16;
          v64._1_4_ = v29 as i32;
          v64._5_2_ = ((v29 as [u8; 7]) >> 0x20) as i16;
          v64._7_1_ = ((v29 as [u8; 7]) >> 0x30) as u8;
          v64._0_1_ = v115;
          v48._0_8_ = v119 as [u8; 8];
          v205 = ((v100 as u64) >> 0x20) as u32;
          v204 = SUB84(v100,0);
          v206 = ((v80 as u64) >> 0x20) as u32;
          v56 = v80 as u32;
          v207 = CONCAT31(v94 as [u8; 3],v109);
          v211 = v101;
          v80 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(v48) as *mut u64;
        }
        else {
          v41 = v210;
          v40 = v209;
          v92 = CONCAT44(v205,v204);
          v119 = CONCAT44(v206,v56);
          v16 = CONCAT13(v208,v207._1_3_);
          v7._8_8_ = v136 as u64;
          v7._0_8_ = v135 as u64;
          v65._0_16_ = v10._0_16_;
          v117._0_16_ = v65._0_16_;
          v180 = v137;
          v65._0_8_ = SUB168(v10._0_16_,0); // branch-flip
          v53 = v59 as *mut u64;
          v65._0_16_ = v117._0_16_;
          if v75 != core::ptr::null_mut__ {
            v181 = v138;
            v182 = v139;
            v184 = v141;
            v183 = v140;
            v67 = v75;
            if v65._0_8_ != 0 { // branch-flip
              v61 = v10._8_8_;
              v185 = v135;
              v186 = v136;
              v187 = v137;
              v60 = v65._0_8_;
              v188 = v138;
              v54 = v75;
              v190 = v140;
              v189 = v139;
              v191 = v141;
              v118 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE3lenB7_(&mut v60) as *mut u64;
              if v132._0_8_ != 0 { // branch-flip
                v104 = v132._0_8_ << 5;
                v80 = (v59._8_8_ + 0x10) as *mut u64;
                v101 = core::ptr::null_mut__;
                loop {
                  v1 = *v80;
                  v94 = 0;
                  if v1 <= v80[1] {
                    v94 = v80[1] - v1;
                  }
                  v116 = (v94 + v101 as i64) as *mut u64;
                  if CARRY8(v94,v101 as u64) {
// label_105d9751c:
                    v85 = &mut v54;
                    /* kuna: unstructured goto to label_105d97740 */ panic!("kuna: unstructured goto to label_105d97740");
                  }
                  v2 = 0;
                  if v80[-2] <= v80[-1] {
                    v2 = v80[-1] - v80[-2];
                  }
                  v84 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v60,0x10994f468);
                  __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v47,v84 + 0x18,*((v84 + 0x10) as *mut u32),1);
                  if (((v47._0_8_ as u64) < v116 || (__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE16is_char_boundaryB7_(&mut v60,v101) == 0)) || (__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE16is_char_boundaryB7_(&mut v60,v116) == 0)) {
                    /* kuna: unstructured goto to label_105d9751c */ panic!("kuna: unstructured goto to label_105d9751c");
                  }
                  v117._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE27checked_char_boundary_rangeB7_(&mut v60,v101,v116,0x10993aac8);
                  v87 = SUB168(v117._0_16_,0);
                  v62 = v87; // branch-flip
                  if v61 != 0 {
                    if v187 != core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105d97f90 */ panic!("kuna: unstructured goto to label_105d97f90");
                    }
                    v47._0_8_ = 0;
                    v63 = &mut v61 as *mut u64;
                  }
                  else {
                    v47._0_8_ = 1;
                    if v187 == core::ptr::null_mut__ {
                      v47._0_8_ = 2;
                    }
                    v63 = v187 as *mut u64;
                  }
                  v70._0_4_ = 0;
                  v220 = ((&mut v60 as u64) >> 8) as [u8; 7];
                  v51 = &mut v60 as u8;
                  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v47,&mut v62,1);
                  v100 = v47._0_8_;
                  memcpy(&mut v45,&mut v63,0x198);
                  if v100 == 0xffffffffffffffff {
                    /* kuna: unstructured goto to label_105d9751c */ panic!("kuna: unstructured goto to label_105d9751c");
                  }
                  v48._0_8_ = v100;
                  memcpy(&mut v64,&mut v45,0x198);
                  v215 = v87;
                  v216 = SUB168(v117._0_16_,8);
                  v217 = v87;
                  if __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20replace_cached_rangeNtNtB6_7storage16StorageAllocatorINtNtB6_4rope15RopeSliceChunksB1n_EEB6_(&mut v54,v1,v2,v48) & 1 == 0 {
                    /* kuna: unstructured goto to label_105d9751c */ panic!("kuna: unstructured goto to label_105d9751c");
                  }
                  v80 = &mut v80[4];
                  v104 -= 0x20;
                  v101 = v116;
                  if !(v104 != 0) {
                    break;
                  }
                }
              }
              else {
                v116 = core::ptr::null_mut__;
              }
              v63 = v188 as *mut u64;
              v47._0_8_ = v54 as [u8; 8];
              v220 = ((v189 as u64) >> 8) as [u8; 7];
              v51 = v189 as u8;
              v70._4_4_ = ((v190 as u64) >> 0x20) as u32;
              v70._0_4_ = v190 as u32;
              v222 = ((v191 as u64) >> 0x20) as u32;
              v221 = v191 as u32;
              if v116 != v118 { // branch-flip
                v85 = v47 as *mut *mut u64;
// label_105d97740:
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(v85);
                v80 = core::ptr::null_mut__;
              }
              else {
                v9._8_8_ = v189;
                v9._0_8_ = v188;
                v178 = v190;
                v179 = v191;
                v80 = v54;
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v60);
            }
            else {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v67);
              v80 = core::ptr::null_mut__;
            }
          }
          else {
            v77 = v65._0_8_ != 0;
            if v77 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(v65);
            }
            v80 = core::ptr::null_mut__;
          }
          v29 = CONCAT34(CONCAT12(v41,v40),v16);
          v47._0_16_ = v28._0_16_;
          v51 = v109;
          v220 = v30;
          v70._0_4_ = v31;
          v70._4_4_ = v32;
          v221 = v33;
          v222 = v34;
          v223 = v35;
          v224 = v36;
          v225 = v102;
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v69,&mut v70);
          v101 = *(*a1 as *mut *mut u64);
          v82 = (*a1 as i64 + 8) as *mut [u8; 16];
          v87 = *(*v82 as *mut u64);
          v211 = *(a1[1] as *mut *mut u64);
          v55._0_16_ = *v82;
          v57 = *(&mut a1[1][8] as *mut i64);
          v206 = ((v101 as u64) >> 0x20) as u32;
          v56 = v101 as u32;
          v210 = ((v87 as u64) >> 0x38) as u8;
          v209 = ((v87 as u64) >> 0x28) as u16;
          v208 = ((v87 as u64) >> 0x20) as u8;
          v207 = v87 as u32;
          v170 = v212;
          v171 = v213;
          v172 = v214;
          v169._8_8_ = v69;
          v169._0_8_ = v57;
          if v102 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v79 << 4,8);
          }
          v94 = v30 as u64;
          if v92 == -1 {
            v80 = v106;
            v100 = v42;
            v115 = v39;
            /* kuna: unstructured goto to label_105d97a40 */ panic!("kuna: unstructured goto to label_105d97a40");
          }
          v154 = v55._0_8_;
          v155 = v55._8_8_;
          v156 = v169._0_8_;
          v157 = v169._8_8_;
          v158 = v170;
          v159 = v171;
          v8._8_8_ = v179;
          v8._0_8_ = v178;
          v162._0_16_ = v9._0_16_;
          v146 = v41;
          v145 = v40;
          v147 = v42 as *mut u64;
          v148 = v106;
          v152 = (v30 >> 0x30) as u8;
          v151 = (v30 >> 0x20) as u16;
          v150 = v30 as u32;
          v160 = v172;
          v71 = v92;
          v142 = v119;
          v143 = v39;
          v144 = v16;
          v149 = v109;
          v153 = v101;
          v161 = v80;
          v80 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorE18apply_content_planB7_(&mut v44,a1,&mut v71) as *mut u64;
          if v80 == core::ptr::null_mut__ {
            if v59._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59._8_8_,v59._0_8_ << 5,8);
            }
            if v132._8_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133,v132._8_8_ << 4,8);
            }
            /* kuna: unstructured goto to label_105d978dc */ panic!("kuna: unstructured goto to label_105d978dc");
          }
        }
      }
      if v59._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59._8_8_,v59._0_8_ << 5,8);
      }
      if v132._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133,v132._8_8_ << 4,8);
      }
    }
    else {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE14insert_aliasesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2n_5slice4iter4IterINtB6_13FragmentAliasB15_EEEEB8_(&mut v44,v69,v69 + v212 as i64 * 0x78);
      v45 = v100 as *mut u64;
      v192 = v101;
      v47._0_16_ = *a1;
      v28._0_16_ = a1[1];
      v70._4_4_ = SUB164(v28._0_16_,0xc);
      v70._0_4_ = SUB164(v28._0_16_,8);
      v220 = SUB167(v28._0_16_,1);
      v51 = SUB161(v28._0_16_,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE38apply_aliased_edit_with_payload_rangesB1q_INtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB3e_EEEB8_(v48,&mut v44,v47,&mut v45,a4);
      v11[1]._4_4_ = v205;
      v11[1]._0_4_ = v204;
      v13._4_4_ = v206;
      v13._0_4_ = v56;
      v13._8_4_ = v207;
      v13[0xc] = v208;
      v13._13_2_ = v209;
      v13[0xf] = v210;
      v11[0] = v64 as u64;
      v20._8_8_ = v57;
      v20._0_8_ = v211 as u64;
      if v48._0_4_ & 1 == 0 {
        v82 = v11 as *mut [u8; 16];
        /* kuna: unstructured goto to label_105d96a88 */ panic!("kuna: unstructured goto to label_105d96a88");
      }
      v86 = v11;
// label_105d97b9c:
      v80 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(v86) as *mut u64;
    }
    if v131 != core::ptr::null_mut__ {
      v91 = (v58._8_8_ + 0x18) as *mut u64;
      v106 = v131;
      loop {
        v89 = *v91 as *mut i64;
        if v89 != core::ptr::null_mut__ {
          v102 = *v89;
          *v89 = v102 + -1;
          LORelease();
          if v102 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v91);
          }
        }
        v91 = &mut v91[0xf];
        v106 = (v106 as i64 + -1) as *mut u64;
        if !(v106 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    if v58._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58._8_8_,v58._0_8_ * 0x78,8);
    }
    v106 = CONCAT44(v205,v204) as *mut u64;
    if v113 == 0 {
      /* kuna: unstructured goto to label_105d9769c */ panic!("kuna: unstructured goto to label_105d9769c");
    }
    v102 = v113 * 0x48;
  }
  else {
// label_105d9699c:
    v205 = ((v80 as u64) >> 0x20) as u32;
    v204 = SUB84(v80,0);
    v80 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtB8_7storage16StorageAllocatorE19import_missing_fromB15_EB8_(v50,a3 as i64 + 0x230) as *mut u64;
    if ((v80 == core::ptr::null_mut__ && (v80 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtB8_7storage16StorageAllocatorE19import_missing_fromB15_EB8_(v50,a4 as i64 + 0x230) as *mut u64, v80 == core::ptr::null_mut__)) && (v80 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtB8_7storage16StorageAllocatorE19import_missing_fromB15_EB8_(v50,a5 as i64 + 0x230) as *mut u64, v80 == core::ptr::null_mut__)) {
      v194 = &mut v110[v106 as i64 * 4];
      v47._0_16_ = *a1;
      v28._0_16_ = a1[1];
      v70._4_4_ = SUB164(v28._0_16_,0xc);
      v70._0_4_ = SUB164(v28._0_16_,8);
      v220 = SUB167(v28._0_16_,1);
      v51 = SUB161(v28._0_16_,0);
      v45 = v110;
      v192 = v110;
      v193 = v100 as *mut u64;
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE10apply_editB1q_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTINtNtNtB2n_3ops5range5RangejEB3R_EENCINvMsf_NtB8_13worktree_textINtB4z_16WorktreeTextFileB1q_E17apply_merge_innerB1q_B1q_B1q_Es0_0EEB8_(v48,&mut v44,v47,&mut v45,a4);
      v163 = CONCAT44(v205,v204);
      v15._4_4_ = v206;
      v15._0_4_ = v56;
      v15._8_4_ = v207;
      v15[0xc] = v208;
      v15._13_2_ = v209;
      v15[0xf] = v210;
      v72 = v64 as u64;
      v22._8_8_ = v57;
      v22._0_8_ = v211 as u64;
      if v48._0_8_ == 1 {
        v86 = &mut v72;
        /* kuna: unstructured goto to label_105d97b9c */ panic!("kuna: unstructured goto to label_105d97b9c");
      }
      v64 = v114;
      v48._0_8_ = v114 as [u8; 8];
      v205 = (v113 >> 0x20) as u32;
      v204 = v113 as u32;
      v206 = ((&mut v114[v103 as i64 * 9] as u64) >> 0x20) as u32;
      v56 = &mut v114[v103 as i64 * 9] as u32;
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionChunkEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterNtB10_17PlannedMergeChunkENCINvMsf_B10_INtB10_16WorktreeTextFileNtNtB12_7storage16StorageAllocatorE17apply_merge_innerB4V_B4V_B4V_Es1_0EE9from_iterB12_(v47,v48);
      __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE12insert_mergeB7_(v50,a1,v47);
      v48._0_16_ = *a1;
      v28._0_16_ = a1[1];
      v206 = SUB164(v28._0_16_,0xc);
      v56 = SUB164(v28._0_16_,8);
      v205 = SUB164(v28._0_16_,4);
      v204 = SUB164(v28._0_16_,0);
      __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorE18apply_content_editB7_(v47,&mut v44,v48,&mut v72);
      if v63 as u8 != 0x2 {
        v48._0_16_ = v47._0_16_;
        v206 = v70._4_4_;
        v56 = v70 as u32;
        v205 = (v220 >> 0x18) as u32;
        v204 = CONCAT71(v220,v51) as u32;
        v25._4_4_ = v222;
        v25._0_4_ = v221;
        v25[8] = v223;
        v25._9_7_ = v224;
        v211 = SUB168(v25._0_16_,8);
        v210 = ((v222 as u32) >> 0x18) as u8;
        v209 = ((v222 as u32) >> 8) as u16;
        v208 = v222 as u8;
        v207 = v221;
        v80 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(v48) as *mut u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditEBF_(&mut v72);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBK_(v58);
        v106 = CONCAT44(v205,v204) as *mut u64;
        if v58._0_8_ == 0 {
          /* kuna: unstructured goto to label_105d9769c */ panic!("kuna: unstructured goto to label_105d9769c");
        }
        v102 = v58._0_8_ * 0x78;
        v114 = v58._8_8_ as *mut u64;
        /* kuna: unstructured goto to label_105d95be8 */ panic!("kuna: unstructured goto to label_105d95be8");
      }
      if v73 != core::ptr::null_mut__ {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v73);
      }
      v73 = core::ptr::null_mut__;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditEBF_(&mut v72);
// label_105d978dc:
      v64 = v129;
      v48._0_8_ = v129 as [u8; 8];
      v205 = (v46 >> 0x20) as u32;
      v204 = v46 as u32;
      v206 = ((&mut v129[v130 as i64 * 0xf] as u64) >> 0x20) as u32;
      v56 = &mut v129[v130 as i64 * 0xf] as u32;
      __RNvXs0_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB7_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBZ_5delta7DeltaIdEEINtB5_10SpecExtendBU_INtNtB7_9into_iter8IntoIterBU_EE11spec_extendBZ_(v58,v48);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE12join_aliasesB1q_EB8_(&mut v44,a5);
      v48._0_16_ = v58._0_16_;
      v205 = ((v131 as u64) >> 0x20) as u32;
      v204 = SUB84(v131,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEEB8_(&mut v44,v48);
      if (v78 != b'\0' && (v113 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v113 * 0x48,8);
      }
// label_105d95c18:
      memcpy(v48,&mut v44,0x328);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(a0);
      memcpy(a0,v48,0x328);
      return 0 as *mut u64;
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBK_(v58);
    if v58._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58._8_8_,v58._0_8_ * 0x78,8);
    }
    if v113 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v113 * 0x48,8);
    }
    v106 = CONCAT44(v205,v204) as *mut u64;
    if v100 == 0 {
      /* kuna: unstructured goto to label_105d9769c */ panic!("kuna: unstructured goto to label_105d9769c");
    }
    v102 = (v100 as i64) << 5;
    v114 = v110;
  }
// label_105d95be8:
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v102,8);
  v106 = CONCAT44(v205,v204) as *mut u64;
// label_105d9769c:
  if v130 != core::ptr::null_mut__ {
    v101 = &mut v129[3];
    v112 = v130;
    loop {
      v205 = ((v106 as u64) >> 0x20) as u32;
      v204 = SUB84(v106,0);
      v89 = *v101 as *mut i64;
      if v89 != core::ptr::null_mut__ {
        v102 = *v89;
        *v89 = v102 + -1;
        LORelease();
        if v102 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v101);
          v106 = CONCAT44(v205,v204) as *mut u64;
        }
      }
      v101 = &mut v101[0xf];
      v112 = &mut v112[-1];
      if !(v112 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v205 = ((v106 as u64) >> 0x20) as u32;
  v204 = SUB84(v106,0);
  if v46 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v129,v46 * 0x78,8);
    v106 = CONCAT44(v205,v204) as *mut u64;
  }
  v205 = ((v106 as u64) >> 0x20) as u32;
  v204 = SUB84(v106,0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&mut v44);
  return v80;
// label_105d97bd8:
  loop {
    v114 = &mut v46;
    if *((v99 as i64 + 0x37) as *mut u8) == 0x1 {
      v92 = *(&mut v99[-4] as *mut i64);
      v2 = *(&mut v99[-2] as *mut i64);
      v3 = *v99;
      v222._1_3_ = ((*((v99 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
      v222._0_1_ = (v3 >> 0x18) as u8;
      v221._0_1_ = (v2 >> 0x38) as u8;
      v221 = CONCAT31(v3 as [u8; 3],v221 as u8);
      v70._4_4_ = (v2 >> 0x18) as u32;
      v70._1_3_ = v2 as [u8; 3];
      v70._0_1_ = ((v92 as u64) >> 0x38) as u8;
      v220 = v92 as [u8; 7];
      v104 = *(&mut v99[6] as *mut i64);
      v84 = *(&mut v99[8] as *mut i64);
      v4 = v99[10];
      v210 = ((*((v99 as i64 + 0x2b) as *mut u32) as u32) >> 0x18) as u8;
      v209 = ((*((v99 as i64 + 0x2b) as *mut u32) as u32) >> 8) as u16;
      v208 = (v4 >> 0x18) as u8;
      v207._0_1_ = ((v84 as u64) >> 0x38) as u8;
      v207 = CONCAT31(v4 as [u8; 3],v207 as u8);
      v206 = ((v84 as u64) >> 0x18) as u32;
      v56._1_3_ = v84 as [u8; 3];
      v56._0_1_ = (v104 >> 0x38) as u8;
      v205 = (v104 >> 0x18) as u32;
      v204._1_3_ = v104 as [u8; 3];
      if ((*((v99 as i64 + 7) as *mut u8) == *((v99 as i64 + 0x2f) as *mut u8) && (*((v99 as i64 + -0x19) as *mut i64) == *((v99 as i64 + 0xf) as *mut i64))) && ((*((v99 as i64 + 0x17) as *mut u8) ^ *((v99 as i64 + -0x11) as *mut u8)) & 1 == 0)) {
        if *((v99 as i64 + -0x11) as *mut u8) & 1 != 0 { // branch-flip
          v77 = v92 == v104 && v2 == v84;
        }
        else {
          v77 = 0;
          if v92 == v104 && v2 == v84 {
            v77 = v3 == v4;
          }
        }
        if *((v99 as i64 + -0x39) as *mut i64) != *((v99 as i64 + -0x31) as *mut i64) {
          /* kuna: unstructured goto to label_105d95b90 */ panic!("kuna: unstructured goto to label_105d95b90");
        }
        if v77 {
          /* kuna: unstructured goto to label_105d97bcc */ panic!("kuna: unstructured goto to label_105d97bcc");
        }
      }
      v114 = &mut v46;
      /* kuna: unstructured goto to label_105d95b90 */ panic!("kuna: unstructured goto to label_105d95b90");
    }
// label_105d97bcc:
    v99 = &mut v99[0x1e];
    v79 -= 0x78;
    if !(v79 != 0) {
      break;
    }
  }
// label_105d95ba4:
  v45 = core::ptr::null_mut__;
  v64 = &mut v107[v102 * 0x38] as *mut u64;
  v48._0_8_ = v107 as [u8; 8];
  v205 = ((&mut v45 as u64) >> 0x20) as u32;
  v204 = SUB84(&mut v45,0);
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBV_EEINtB2_12SpecFromIterBU_INtNtNtB12_4iter8adapters12GenericShuntINtNtB28_3map3MapINtNtNtB12_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history21WorktreeTextMergeHunkENCINvMsf_NtB3u_13worktree_textINtB4v_16WorktreeTextFileNtNtB3u_7storage16StorageAllocatorE20apply_incoming_hunksB5f_B5f_E0EINtNtB12_6result6ResultNtNtB12_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterB3u_(v47,v48);
  v106 = CONCAT44(v205,v204) as *mut u64;
  v42 = v47._0_8_;
  v101 = v63;
  if v45 != core::ptr::null_mut__ {
    v80 = v45;
    if v47._0_8_ == 0 {
      /* kuna: unstructured goto to label_105d9769c */ panic!("kuna: unstructured goto to label_105d9769c");
    }
    v102 = (v47._0_8_ as i64) << 5;
    v114 = v63;
    /* kuna: unstructured goto to label_105d95be8 */ panic!("kuna: unstructured goto to label_105d95be8");
  }
  v80 = v63;
  v106 = CONCAT44(v205,v204) as *mut u64;
  if v47._0_8_ == 0xffffffffffffffff {
// label_105d95df4:
    if v80 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105d9769c */ panic!("kuna: unstructured goto to label_105d9769c");
    }
    v64 = v129;
    v48._0_8_ = v46 as [u8; 8];
    /* kuna: unstructured goto to label_105d95c00 */ panic!("kuna: unstructured goto to label_105d95c00");
  }
  v87 = CONCAT71(v220,v51);
  __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(v48,&mut v44);
  v47._0_16_ = *a1;
  v28._0_16_ = a1[1];
  v70._4_4_ = SUB164(v28._0_16_,0xc);
  v70._0_4_ = SUB164(v28._0_16_,8);
  v220 = SUB167(v28._0_16_,1);
  v51 = SUB161(v28._0_16_,0);
  __RINvMs7_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE24join_incoming_selectionsB1q_B1q_EB8_(&mut v44,a4,a5,v47,v101,v87);
  __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB6_7storage16StorageAllocatorB1n_EB6_(v47,a1,v48,&mut v44,v48,a5,v78 == b'\0');
  v167 = CONCAT71(v220,v51) as *mut u64;
  v106 = CONCAT44(v70._4_4_,v70 as u32) as *mut u64;
  v23._8_4_ = v221;
  v23._0_8_ = v106 as u64;
  v23._12_4_ = v222;
  v68 = v63;
  v26._1_7_ = v224;
  v26[0] = v223;
  v26._8_8_ = v225;
  if v47._0_8_ == 0xffffffffffffffff {
    v80 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(&mut v68) as *mut u64;
// label_105d95da0:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(v48);
    if v42 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,(v42 as i64) << 5,8);
    }
    v106 = CONCAT44(v205,v204) as *mut u64;
    /* kuna: unstructured goto to label_105d95df4 */ panic!("kuna: unstructured goto to label_105d95df4");
  }
  v198 = v230;
  v199 = v231;
  v200 = v232;
  v66 = v233;
  v201 = v234;
  v202 = v235;
  v203._8_8_ = v237;
  v203._0_8_ = v236;
  v196._8_8_ = v227;
  v196._0_8_ = v226;
  v197._8_8_ = v229;
  v197._0_8_ = v228;
  v192 = v63;
  v195 = SUB168(v23._0_16_,8);
  v45 = v47._0_8_ as *mut u64;
  v193 = v167;
  v194 = v106;
  if v78 != b'\0' {
// label_105d95d48:
    v231 = v199;
    v232 = v200;
    v233 = v66;
    v234 = v201;
    v235 = v202;
    v236 = v203._0_8_;
    v237 = v203._8_8_;
    v222 = ((v195 as u64) >> 0x20) as u32;
    v221 = SUB84(v195,0);
    v224 = SUB167(v26._0_16_,1);
    v223 = SUB161(v26._0_16_,0);
    v225 = v26._8_8_;
    v226 = v196._0_8_;
    v227 = v196._8_8_;
    v228 = v197._0_8_;
    v229 = v197._8_8_;
    v230 = v198;
    v63 = v192;
    v47._0_8_ = v45 as [u8; 8];
    v70._4_4_ = ((v194 as u64) >> 0x20) as u32;
    v70._0_4_ = v194 as u32;
    v220 = ((v193 as u64) >> 8) as [u8; 7];
    v51 = v193 as u8;
    v80 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorE18apply_content_planB7_(&mut v44,a1,v47) as *mut u64;
    /* kuna: unstructured goto to label_105d95da0 */ panic!("kuna: unstructured goto to label_105d95da0");
  }
  v100 = &mut v44 as *mut u64;
  v80 = __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtB8_7storage16StorageAllocatorE19import_missing_fromB15_EB8_(v50,a5 as i64 + 0x230) as *mut u64;
  v106 = v193;
  if v80 != core::ptr::null_mut__ {
// label_105d97d60:
    v193 = v106;
    if v106 != core::ptr::null_mut__ {
      v103 = &mut v192[5];
      loop {
        if v103[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v103,v103[-1] << 6,8);
        }
        v103 = &mut v103[7];
        v106 = (v106 as i64 + -1) as *mut u64;
        if !(v106 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    if v45 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v45 as i64 * 0x38,8);
    }
    if v194 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v195,v194 as i64 * 0x38,8);
    }
    (**((v197._8_8_ + 0x20) as *mut *mut *const ()))(v200,v198,v199);
    if v66 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v66);
    }
    /* kuna: unstructured goto to label_105d95da0 */ panic!("kuna: unstructured goto to label_105d95da0");
  }
  if v66 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v66);
  }
  v66 = 0;
  v102 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE23validate_splice_backingB7_(v50,v192,v193);
  v47._0_8_ = v102 as [u8; 8];
  if v102 == 0 {
    /* kuna: unstructured goto to label_105d95d48 */ panic!("kuna: unstructured goto to label_105d95d48");
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v47);
  __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB6_7storage16StorageAllocatorB1n_EB6_(v47,a1,v48,&mut v44,v48,a5,0);
  v43 = v47._0_8_;
  v168 = CONCAT71(v220,v51) as *mut u64;
  v24._4_4_ = v70._4_4_;
  v24._0_4_ = v70 as u32;
  v24._8_4_ = v221;
  v24._12_4_ = v222;
  v76 = v63;
  v27._1_7_ = v224;
  v27[0] = v223;
  v27._8_8_ = v225;
  if v47._0_8_ == 0xffffffffffffffff {
    v80 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(&mut v76) as *mut u64;
    v106 = v193;
    /* kuna: unstructured goto to label_105d97d60 */ panic!("kuna: unstructured goto to label_105d97d60");
  }
  v170 = v230;
  v171 = v231;
  v172 = v232;
  v173 = v233;
  v174 = v234;
  v175 = v235;
  v176 = v236;
  v177 = v237;
  v55._8_8_ = v227;
  v55._0_8_ = v226;
  v169._8_8_ = v229;
  v169._0_8_ = v228;
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(&mut v45);
  if v45 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v45 as i64 * 0x38,8);
  }
  if v194 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v195,v194 as i64 * 0x38,8);
  }
  (**((v197._8_8_ + 0x20) as *mut *mut *const ()))(v200,v198,v199);
  if v66 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v66);
  }
  v192 = v76;
  v193 = v168;
  v194 = v24._0_8_ as *mut u64;
  v195 = v24._8_8_ as *mut i64;
  v26._0_16_ = v27._0_16_;
  v200 = v172;
  v66 = v173;
  v203._8_8_ = v177;
  v203._0_8_ = v176;
  v201 = v174;
  v202 = v175;
  v198 = v170;
  v199 = v171;
  v196._0_16_ = v55._0_16_;
  v45 = v43 as *mut u64;
  v197._0_16_ = v169._0_16_;
  if v173 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v66);
  }
  v66 = 0;
  __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBM_(&mut v53,&mut v45);
  v231 = v199;
  v232 = v200;
  v233 = v66;
  v234 = v201;
  v235 = v202;
  v236 = v203._0_8_;
  v237 = v203._8_8_;
  v222 = ((v195 as u64) >> 0x20) as u32;
  v221 = SUB84(v195,0);
  v224 = SUB167(v26._0_16_,1);
  v223 = SUB161(v26._0_16_,0);
  v225 = v26._8_8_;
  v226 = v196._0_8_;
  v227 = v196._8_8_;
  v228 = v197._0_8_;
  v229 = v197._8_8_;
  v230 = v198;
  v63 = v192;
  v47._0_8_ = v45 as [u8; 8];
  v70._4_4_ = ((v194 as u64) >> 0x20) as u32;
  v70._0_4_ = v194 as u32;
  v220 = ((v193 as u64) >> 8) as [u8; 7];
  v51 = v193 as u8;
  v80 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorE18apply_content_planB7_(&mut v44,a1,v47) as *mut u64;
  if v80 != core::ptr::null_mut__ {
// label_105d974e4:
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(&mut v53);
    if v53 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65._0_8_,v53 as i64 * 0x38,8);
    }
    /* kuna: unstructured goto to label_105d95da0 */ panic!("kuna: unstructured goto to label_105d95da0");
  }
  v87 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE23validate_splice_backingB7_(v50,v65._0_8_,v65._8_8_);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v91 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
  if v91 != core::ptr::null_mut__ {
    *v91 = 0;
    v91[2] = 0;
    v91[5] = 0;
    v91[0xb] = 0;
    v91[0xc] = 8;
    v91[0xd] = 0;
    *(&mut v91[0xf] as *mut u8) = 2;
    *(&mut v91[0x18] as *mut u8) = 2;
    *(&mut v91[0x1e] as *mut u8) = 2;
    v91[0x1f] = 0;
    v91[0x20] = 0;
    *(&mut v91[0x21] as *mut u8) = 0;
    v47._0_16_ = *a1;
    v28._0_16_ = a1[1];
    v70._4_4_ = SUB164(v28._0_16_,0xc);
    v70._0_4_ = SUB164(v28._0_16_,8);
    v220 = SUB167(v28._0_16_,1);
    v51 = SUB161(v28._0_16_,0);
    v223 = 4;
    v222 = ((v91 as u64) >> 0x20) as u32;
    v221 = SUB84(v91,0);
    v80 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtB5_5ErrorEINtB5_7ContextuB1b_E7contextNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageEB1T_(v87,v47) as *mut u64;
    /* kuna: unstructured goto to label_105d974e4 */ panic!("kuna: unstructured goto to label_105d974e4");
  }
// label_105d97fc0:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v100);
}
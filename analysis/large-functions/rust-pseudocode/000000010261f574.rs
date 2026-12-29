// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10261f574
// Symbol: __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView13link_location
// Demangled: <thread_view::ThreadView>::link_location

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView13link_location(mut a0: *mut u8, mut a1: i64, mut a2: i64) // return-dupe
{
  let mut v1: u8; // w8 | w9
  let mut v2: u8; // stack - 0x364 | stack - 0x3c4 | w1 | w10 | w12 | w13 | w14
  let mut v3: u8; // stack - 0x3a4 | stack - 0x3c8 | w11 | w13 | w14 | w2 | w9
  let mut v4: u8; // stack - 0x36c | stack - 0x3a8 | stack - 0x3cc | w12 | w13 | w14 | w15 | w3 | w8
  let mut v5: u8; // stack - 0x3d0 | w13 | w16 | w4 | w5
  let mut v6: u8; // stack - 0x374 | stack - 0x388 | stack - 0x3e4 | w0 | w1 | w13 | w14 | w17 | w5
  let mut v7: u8; // stack - 0x38c | stack - 0x3e8 | w1 | w13 | w2 | w5
  let mut v8: u8; // stack - 0x378 | stack - 0x390 | w0 | w13 | w14 | w15 | w17 | w3 | w6
  let mut v9: u8; // stack - 0x3b0 | stack - 0x3d4 | w14 | w20 | w22 | w4 | w8
  let mut v10: u8; // stack - 0x3b4 | stack - 0x3d8 | w13 | w14 | w22 | w23 | w7 | w8
  let mut v11: u8; // stack - 0x3b8 | stack - 0x3dc | w14 | w23 | w26 | w3
  let mut v12: u8; // stack - 0x3bc | stack - 0x3e0 | w13 | w26 | w30
  let mut v13: u8; // stack - 0x394 | w13 | w15 | w4
  let mut v14: u8; // stack - 0x398 | w13 | w4 | w5
  let mut v15: u8; // stack - 0x39c | w14 | w17 | w5 | w7
  let mut v16: u8; // stack - 0x3a0 | w1 | w13 | w16 | w7
  let mut v17: u8; // w16
  let mut v18: u8; // stack - 0x3ac | stack - 0x3b0 | stack - 0x3d0 | stack - 0x3d4 | w13 | w14 | w20 | w22 | w4 | w5 | w8 | w9
  let mut v19: u8; // w16 | w30
  let mut v20: u32; // w11
  let mut v21: u32; // w12
  let mut v22: u32; // stack - 0x170 | stack - 0x1f0 | stack - 0x2f0 | stack - 0xf0 | w10 | w13 | w8
  let mut v23: [u8; 3]; // stack - 0x16c | stack - 0xec
  let mut v24: u32; // stack - 0x168 | stack - 0x1e8 | stack - 0x2e8 | stack - 0xe8 | w10 | w13 | w8
  let mut v25: [u8; 3]; // stack - 0x164 | stack - 0xe4
  let mut v26: u32; // stack - 0x160 | stack - 0x1e0 | stack - 0x2e0 | stack - 0xe0 | w10 | w13 | w8
  let mut v27: [u8; 3]; // stack - 0x15c | stack - 0xdc
  let mut v28: u32; // stack - 0x158 | stack - 0x1d8 | stack - 0x2d8 | stack - 0xd8 | w10 | w13 | w8
  let mut v29: [u8; 3]; // stack - 0x154 | stack - 0xd4
  let mut v30: u32; // stack - 0x150 | stack - 0x1d0 | stack - 0x2d0 | stack - 0xd0 | w10 | w13 | w8
  let mut v31: [u8; 3]; // stack - 0x14c | stack - 0xcc
  let mut v32: u32; // stack - 0x148 | stack - 0x1c8 | stack - 0x2c8 | stack - 0xc8 | w10 | w13 | w8
  let mut v33: [u8; 3]; // stack - 0x144 | stack - 0xc4
  let mut v34: u32; // stack - 0x140 | stack - 0x1c0 | stack - 0x2c0 | stack - 0xc0 | w10 | w13 | w8
  let mut v35: [u8; 3]; // stack - 0x13c | stack - 0xbc
  let mut v36: u32; // stack - 0x138 | stack - 0x1b8 | stack - 0x2b8 | stack - 0xb8 | w10 | w13 | w8
  let mut v37: [u8; 3]; // stack - 0x134 | stack - 0xb4
  let mut v38: u32; // stack - 0x130 | stack - 0x1b0 | stack - 0x2b0 | stack - 0xb0 | w10 | w13 | w8
  let mut v39: u8; // stack - 0x12d | stack - 0x1ad | stack - 0x2ad
  let mut v40: [u8; 3]; // stack - 0x12c | stack - 0x1ac | stack - 0x2ac | stack - 0xac
  let mut v41: u32; // stack - 0x128 | stack - 0x1a8 | stack - 0x2a8 | stack - 0xa8 | w10 | w13 | w8
  let mut v42: u8; // stack - 0x125 | stack - 0x1a5 | stack - 0x2a5
  let mut v43: [u8; 3]; // stack - 0x124 | stack - 0x1a4 | stack - 0x2a4 | stack - 0xa4
  let mut v44: u32; // stack - 0x120 | stack - 0x1a0 | stack - 0x2a0 | stack - 0xa0 | w10 | w8
  let mut v45: u8; // stack - 0x11d | stack - 0x19d | stack - 0x29d
  let mut v46: [u8; 3]; // stack - 0x11c | stack - 0x19c | stack - 0x29c | stack - 0x9c
  let mut v47: u32; // stack - 0x118 | stack - 0x198 | stack - 0x298 | stack - 0x98 | w10 | w8
  let mut v48: [u8; 3]; // stack - 0x114 | stack - 0x94
  let mut v49: u32; // stack - 0x110 | stack - 0x190 | stack - 0x290 | stack - 0x90 | w10 | w8
  let mut v50: [u8; 3]; // stack - 0x10c | stack - 0x8c
  let mut v51: u32; // stack - 0x108 | stack - 0x188 | stack - 0x288 | stack - 0x88 | w8
  let mut v52: u8; // stack - 0x105 | stack - 0x185 | stack - 0x285
  let mut v53: [u8; 3]; // stack - 0x104 | stack - 0x184 | stack - 0x284 | stack - 0x84
  let mut v54: u32; // stack - 0x100 | stack - 0x180 | stack - 0x280 | stack - 0x80 | w8 | w9
  let mut v55: u8; // stack - 0x17d | stack - 0x27d | stack - 0xfd
  let mut v56: [u8; 3]; // stack - 0x17c | stack - 0x27c | stack - 0x7c | stack - 0xfc
  let mut v57: u32; // stack - 0x178 | stack - 0x278 | stack - 0x78 | stack - 0xf8 | w8
  let mut v58: u8; // stack - 0x175 | stack - 0x275 | stack - 0xf5
  let mut v59: [u8; 3]; // stack - 0x174 | stack - 0x274 | stack - 0x74 | stack - 0xf4
  let mut v60: u8; // stack - 0x340 | w9
  let mut v61: u32; // stack - 0xc0 | w10 | w13 | w8 | w9
  let mut v62: [u8; 76]; // stack - 0x3ec
  let mut v63: u8; // stack - 0x360 | stack - 0x364 | stack - 0x3a8 | w0 | w1 | w12 | w13 | w14 | w30
  let mut v64: u8; // stack - 0x354 | stack - 0x364 | stack - 0x368 | stack - 0x39c | w1 | w12 | w13 | w14 | w2 | w5 | w8
  let mut v65: u8; // stack - 0x368 | stack - 0x36c | w13 | w14 | w15 | w2 | w3
  let mut v66: u8; // stack - 0x36c | stack - 0x370 | w13 | w15 | w16 | w3 | w4
  let mut v67: u8; // stack - 0x370 | stack - 0x374 | w13 | w15 | w16 | w17 | w4 | w5
  let mut v68: u8; // stack - 0x374 | stack - 0x37c | w1 | w13 | w14 | w17 | w5 | w7
  let mut v69: u8; // stack - 0x378 | stack - 0x37c | w0 | w1 | w13 | w14 | w17 | w5 | w6 | w7
  let mut v70: *mut u32; // x8
  let mut v71: u8; // stack - 0x384 | stack - 0x3c0 | stack - 0x3c4 | w10 | w14 | w23 | w26 | w8
  let mut v72: u8; // stack - 0x3a4 | stack - 0x3a8 | stack - 0x3cc | w11 | w12 | w13 | w14 | w8 | w9
  let mut v73: u64; // x11
  let mut v74: i64; // x11
  let mut v75: u8; // stack - 0x3a8 | stack - 0x3ac | stack - 0x3d0 | w12 | w13 | w20 | w30 | w5 | w8 | w9
  let mut v76: i64; // x12
  let mut v77: u64; // stack - 0x300 | x10 | x12
  let mut v78: u8; // stack - 0x350 | stack - 0x354 | stack - 0x398 | stack - 0x39c | w10 | w13 | w14 | w5 | w8
  let mut v79: u8; // stack - 0x348 | stack - 0x354 | stack - 0x358 | stack - 0x38c | stack - 0x3a0 | w13 | w14 | w15 | w24 | w25 | w4 | w8
  let mut v80: u8; // stack - 0x358 | stack - 0x35c | stack - 0x3a0 | stack - 0x3a4 | w11 | w13 | w14 | w15 | w16 | w4
  let mut v81: u8; // stack - 0x35c | stack - 0x360 | stack - 0x3a4 | stack - 0x3a8 | w0 | w11 | w13 | w14 | w16 | w30
  let mut v82: u8; // stack - 0x378 | stack - 0x394 | w13 | w17 | w26 | w28 | w30 | w6
  let mut v83: u64; // x0 | x20
  let mut v84: u8; // stack - 0x3b0 | stack - 0x3b4 | stack - 0x3d8 | w13 | w14 | w20 | w22 | w23 | w7 | w8
  let mut v85: u8; // stack - 0x3b4 | stack - 0x3b8 | stack - 0x3dc | w14 | w23 | w26 | w3 | w8
  let mut v86: u8; // stack - 0x344 | stack - 0x348 | stack - 0x38c | w13 | w15 | w24 | w25 | w8 | w9
  let mut v87: u8; // stack - 0x348 | stack - 0x34c | stack - 0x390 | w13 | w24 | w25 | w27 | w8 | w9
  let mut v88: u8; // stack - 0x394 | stack - 0x3b8 | stack - 0x3bc | stack - 0x3e0 | w13 | w14 | w23 | w26 | w28 | w30
  let mut v89: u8; // stack - 0x34c | stack - 0x350 | stack - 0x398 | w10 | w13 | w14 | w25 | w27 | w8 | w9
  let mut v90: u8; // stack - 0x344 | stack - 0x380 | stack - 0x384 | stack - 0x388 | w14 | w15 | w24 | w28 | w30 | w7 | w8 | w9
  let mut v91: u8; // stack - 0x360 | stack - 0x380 | stack - 0x384 | stack - 0x388 | stack - 0x3a8 | stack - 0x3bc | stack - 0x3e4 | w0 | w1 | w13 | w14 | w16 | w26 | w28 | w30 | w8
  let mut v92: [u8; 16]; // x1:x0
  let mut v93: u8; // stack - 0x3a0 | w13 | w14 | w16 | w30 | w4 | w7
  let mut v94: u8; // stack - 0x39c | stack - 0x3a0 | w1 | w13 | w14 | w16 | w5 | w7
  let mut v95: u8; // stack - 0x398 | stack - 0x39c | w10 | w13 | w14 | w17 | w4 | w5 | w7
  let mut v96: u8; // stack - 0x394 | stack - 0x398 | w13 | w15 | w26 | w30 | w4 | w5
  let mut v97: u8; // stack - 0x390 | stack - 0x394 | w13 | w15 | w25 | w3 | w4
  let mut v98: u8; // stack - 0x38c | stack - 0x390 | w13 | w14 | w15 | w2 | w24 | w3
  let mut v99: u8; // stack - 0x388 | stack - 0x38c | stack - 0x3e8 | w0 | w1 | w13 | w14 | w2 | w7
  let mut v100: u8; // stack - 0x380 | stack - 0x384 | stack - 0x3a4 | stack - 0x3c8 | w10 | w11 | w13 | w28 | w30 | w8 | w9
  let mut v101: u8; // stack - 0x33f | w9
  let mut v102: [u8; 6]; // stack - 0x33e
  let mut v103: u16; // stack - 0x338
  let mut v104: [u8; 6]; // stack - 0x336
  let mut v105: u16; // stack - 0x330
  let mut v106: [u8; 6]; // stack - 0x32e
  let mut v107: u64; // stack - 0x328 | x10 | x9
  let mut v108: i64; // stack - 0x320 | x11
  let mut v109: u8; // stack - 0x318 | w10
  let mut v110: u8; // stack - 0x317 | w10
  let mut v111: [u8; 6]; // stack - 0x316
  let mut v112: u16; // stack - 0x310
  let mut v113: [u8; 6]; // stack - 0x30e
  let mut v114: u16; // stack - 0x308
  let mut v115: [u8; 6]; // stack - 0x306
  let mut v116: u64; // stack - 0x300 | x10 | x12
  let mut v117: i64; // stack - 0x2f8 | x12
  let mut v118: u32; // stack - 0x170 | stack - 0x270 | stack - 0xf0 | w13 | w8
  let mut v119: [u8; 3]; // stack - 0x16c | stack - 0x26c | stack - 0xec
  let mut v120: u32; // stack - 0x168 | stack - 0x268 | stack - 0xe8 | w13 | w8 | w9
  let mut v121: [u8; 3]; // stack - 0x164 | stack - 0x264 | stack - 0xe4
  let mut v122: u32; // stack - 0x160 | stack - 0x260 | stack - 0xe0 | w13 | w8 | w9
  let mut v123: [u8; 3]; // stack - 0x15c | stack - 0x25c | stack - 0xdc
  let mut v124: u32; // stack - 0x158 | stack - 0x258 | stack - 0xd8 | w13 | w8 | w9
  let mut v125: [u8; 3]; // stack - 0x154 | stack - 0x254 | stack - 0xd4
  let mut v126: u32; // stack - 0x150 | stack - 0x250 | stack - 0xd0 | w13 | w8 | w9
  let mut v127: [u8; 3]; // stack - 0x14c | stack - 0x24c | stack - 0xcc
  let mut v128: u32; // stack - 0x148 | stack - 0x248 | stack - 0xc8 | w13 | w8 | w9
  let mut v129: [u8; 3]; // stack - 0x144 | stack - 0x244 | stack - 0xc4
  let mut v130: u32; // stack - 0x140 | stack - 0x240 | stack - 0xc0 | w13 | w8 | w9
  let mut v131: [u8; 3]; // stack - 0x13c | stack - 0x23c | stack - 0xbc
  let mut v132: u32; // stack - 0x138 | stack - 0x238 | stack - 0xb8 | w13 | w8 | w9
  let mut v133: [u8; 3]; // stack - 0x134 | stack - 0x234 | stack - 0xb4
  let mut v134: u32; // stack - 0x130 | stack - 0x230 | stack - 0xb0 | w13 | w8 | w9
  let mut v135: [u8; 3]; // stack - 0x12c | stack - 0x22c | stack - 0xac
  let mut v136: u32; // stack - 0x128 | stack - 0x228 | stack - 0xa8 | w13 | w8 | w9
  let mut v137: [u8; 3]; // stack - 0x124 | stack - 0x224 | stack - 0xa4
  let mut v138: u32; // stack - 0x120 | stack - 0x220 | stack - 0xa0 | w8 | w9
  let mut v139: [u8; 3]; // stack - 0x11c | stack - 0x21c | stack - 0x9c
  let mut v140: u32; // stack - 0x118 | stack - 0x218 | stack - 0x98 | w10 | w8 | w9
  let mut v141: [u8; 3]; // stack - 0x114 | stack - 0x214 | stack - 0x94
  let mut v142: u32; // stack - 0x110 | stack - 0x210 | stack - 0x90 | w10 | w8 | w9
  let mut v143: [u8; 3]; // stack - 0x10c | stack - 0x20c | stack - 0x8c
  let mut v144: u32; // stack - 0x108 | stack - 0x208 | stack - 0x88 | w8
  let mut v145: [u8; 3]; // stack - 0x104 | stack - 0x204 | stack - 0x84
  let mut v146: u32; // stack - 0x100 | stack - 0x200 | stack - 0x80 | w8 | w9
  let mut v147: [u8; 3]; // stack - 0x1fc | stack - 0x7c | stack - 0xfc
  let mut v148: u32; // stack - 0x1f8 | stack - 0x78 | stack - 0xf8 | w8
  let mut v149: [u8; 3]; // stack - 0x1f4 | stack - 0x74 | stack - 0xf4
  let mut v150: u8; // stack - 0x1ed
  let mut v151: u8; // stack - 0x1e5
  let mut v152: u8; // stack - 0x1dd
  let mut v153: u8; // stack - 0x1d5
  let mut v154: u8; // stack - 0x1cd
  let mut v155: u8; // stack - 0x1c5
  let mut v156: u8; // stack - 0x1bd
  let mut v157: u8; // stack - 0x1b5
  let mut v158: u8; // stack - 0x195
  let mut v159: u8; // stack - 0x18d
  let mut v160: u32; // stack - 0x170 | stack - 0x1f0 | stack - 0x2f0 | stack - 0xf0 | w10 | w13 | w8
  let mut v161: [u8; 3]; // stack - 0x16c | stack - 0xec
  let mut v162: u32; // stack - 0x168 | stack - 0x1e8 | stack - 0x2e8 | stack - 0xe8 | w10 | w13 | w8 | w9
  let mut v163: [u8; 3]; // stack - 0x164 | stack - 0xe4
  let mut v164: u32; // stack - 0x160 | stack - 0x1e0 | stack - 0x2e0 | stack - 0xe0 | w10 | w13 | w8 | w9
  let mut v165: [u8; 3]; // stack - 0x15c | stack - 0xdc
  let mut v166: u32; // stack - 0x158 | stack - 0x1d8 | stack - 0x2d8 | stack - 0xd8 | w10 | w13 | w8 | w9
  let mut v167: [u8; 3]; // stack - 0x154 | stack - 0xd4
  let mut v168: u32; // stack - 0x150 | stack - 0x1d0 | stack - 0x2d0 | stack - 0xd0 | w10 | w13 | w8 | w9
  let mut v169: [u8; 3]; // stack - 0x14c | stack - 0xcc
  let mut v170: u32; // stack - 0x148 | stack - 0x1c8 | stack - 0x2c8 | stack - 0xc8 | w10 | w13 | w8 | w9
  let mut v171: [u8; 3]; // stack - 0x144 | stack - 0xc4
  let mut v172: u32; // stack - 0x140 | stack - 0x1c0 | stack - 0x2c0 | stack - 0xc0 | w10 | w13 | w8 | w9
  let mut v173: [u8; 3]; // stack - 0x13c | stack - 0xbc
  let mut v174: u32; // stack - 0x138 | stack - 0x1b8 | stack - 0x2b8 | stack - 0xb8 | w10 | w13 | w8 | w9
  let mut v175: [u8; 3]; // stack - 0x134 | stack - 0xb4
  let mut v176: u32; // stack - 0x130 | stack - 0x1ad | stack - 0x1b0 | stack - 0x2ad | stack - 0x2b0 | stack - 0xb0 | w10 | w13 | w8 | w9
  let mut v177: [u8; 3]; // stack - 0x12c | stack - 0x1ac | stack - 0x2ac | stack - 0xac
  let mut v178: u32; // stack - 0x128 | stack - 0x1a5 | stack - 0x1a8 | stack - 0x2a5 | stack - 0x2a8 | stack - 0xa8 | w10 | w13 | w8 | w9
  let mut v179: [u8; 3]; // stack - 0x124 | stack - 0x1a4 | stack - 0x2a4 | stack - 0xa4
  let mut v180: u32; // stack - 0x120 | stack - 0x19d | stack - 0x1a0 | stack - 0x29d | stack - 0x2a0 | stack - 0xa0 | w10 | w8 | w9
  let mut v181: [u8; 3]; // stack - 0x11c | stack - 0x19c | stack - 0x29c | stack - 0x9c
  let mut v182: u32; // stack - 0x118 | stack - 0x198 | stack - 0x298 | stack - 0x98 | w10 | w8 | w9
  let mut v183: [u8; 3]; // stack - 0x114 | stack - 0x94
  let mut v184: u32; // stack - 0x110 | stack - 0x190 | stack - 0x290 | stack - 0x90 | w10 | w8 | w9
  let mut v185: [u8; 3]; // stack - 0x10c | stack - 0x8c
  let mut v186: u32; // stack - 0x108 | stack - 0x185 | stack - 0x188 | stack - 0x208 | stack - 0x285 | stack - 0x288 | stack - 0x88 | w8
  let mut v187: [u8; 3]; // stack - 0x104 | stack - 0x184 | stack - 0x284 | stack - 0x84
  let mut v188: u32; // stack - 0x100 | stack - 0x17d | stack - 0x180 | stack - 0x200 | stack - 0x27d | stack - 0x280 | stack - 0x80 | w8 | w9
  let mut v189: [u8; 3]; // stack - 0x17c | stack - 0x27c | stack - 0x7c | stack - 0xfc
  let mut v190: u32; // stack - 0x175 | stack - 0x178 | stack - 0x1f8 | stack - 0x275 | stack - 0x278 | stack - 0x78 | stack - 0xf8 | w8
  let mut v191: [u8; 3]; // stack - 0x174 | stack - 0x274 | stack - 0x74 | stack - 0xf4
  let mut v192: u32; // stack - 0xf0 | w13 | w8
  let mut v193: [u8; 3]; // stack - 0xec
  let mut v194: u32; // stack - 0xe8 | w10 | w13 | w8 | w9
  let mut v195: [u8; 3]; // stack - 0xe4
  let mut v196: u32; // stack - 0xe0 | w10 | w13 | w8 | w9
  let mut v197: [u8; 3]; // stack - 0xdc
  let mut v198: u32; // stack - 0xd8 | w10 | w13 | w8 | w9
  let mut v199: [u8; 3]; // stack - 0xd4
  let mut v200: u32; // stack - 0xd0 | w10 | w13 | w8 | w9
  let mut v201: [u8; 3]; // stack - 0xcc
  let mut v202: u32; // stack - 0xc8 | w10 | w13 | w8 | w9
  let mut v203: [u8; 3]; // stack - 0xc4
  let mut v204: [u8; 3]; // stack - 0xbc
  let mut v205: u32; // stack - 0xb8 | w10 | w13 | w8 | w9
  let mut v206: [u8; 3]; // stack - 0xb4
  let mut v207: u32; // stack - 0x130 | stack - 0xb0 | w10 | w13 | w8 | w9
  let mut v208: [u8; 3]; // stack - 0xac
  let mut v209: u32; // stack - 0x128 | stack - 0xa8 | w10 | w13 | w8 | w9
  let mut v210: [u8; 3]; // stack - 0xa4
  let mut v211: u32; // stack - 0x120 | stack - 0xa0 | w10 | w8 | w9
  let mut v212: [u8; 3]; // stack - 0x9c
  let mut v213: u32; // stack - 0x98 | w10 | w8 | w9
  let mut v214: [u8; 3]; // stack - 0x94
  let mut v215: u32; // stack - 0x90 | w10 | w8 | w9
  let mut v216: [u8; 3]; // stack - 0x8c
  let mut v217: u32; // stack - 0x108 | stack - 0x88 | w8
  let mut v218: [u8; 3]; // stack - 0x84
  let mut v219: u32; // stack - 0x100 | stack - 0x80 | w8 | w9
  let mut v220: [u8; 3]; // stack - 0x7c
  let mut v221: u32; // stack - 0x78 | stack - 0xf8 | w8
  let mut v222: [u8; 3]; // stack - 0x74
  
  v92 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 + 0x28,*((a1 + 0x2030) as *mut u32),*((a1 + 0x2034) as *mut u32));
  v83 = SUB168(v92,0);
  if v83 == 0 {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32801,0xf,0x10962ffc0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
  }
  (**((SUB168(v92,8) + 0x18) as *mut *mut *const ()))(&mut v60);
  if CONCAT62(v104,v103) != -0xc1040e2e837e64d || CONCAT62(v102,CONCAT11(v101,v60)) != 0x752fbe3d67108bf1 {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32801,0xf,0x10962ffc0);
  }
  v84 = &mut v61 as u8;
  v85 = SUB161(v92,0);
  __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor18resolved_selection(&mut v60,v83);
  v1 = 0x2;
  if 2 <= *((v83 + 0x3808) as *mut u8) {
    v1 = *((v83 + 0x3808) as *mut u8) - 2;
  }
  if v1 != b'\0' { // branch-flip
    if v1 == 0x1 {
      /* kuna: unstructured goto to label_1026205d8 */ panic!("kuna: unstructured goto to label_1026205d8");
    }
    v91 = *((v83 + 0x35d8) as *mut u8);
    v86 = *((v83 + 0x35e0) as *mut u8);
    v222 = ((*((v83 + 0x35e4) as *mut u32) as u32) >> 8) as [u8; 3];
    v221 = *((v83 + 0x35e1) as *mut u32);
    v87 = *((v83 + 0x35e8) as *mut u8);
    v220 = ((*((v83 + 0x35ec) as *mut u32) as u32) >> 8) as [u8; 3];
    v219 = *((v83 + 0x35e9) as *mut u32);
    v89 = *((v83 + 0x35f0) as *mut u8);
    v218 = ((*((v83 + 0x35f4) as *mut u32) as u32) >> 8) as [u8; 3];
    v217 = *((v83 + 0x35f1) as *mut u32);
    v78 = *((v83 + 0x35f8) as *mut u8);
    v216 = ((*((v83 + 0x35fc) as *mut u32) as u32) >> 8) as [u8; 3];
    v215._0_3_ = *((v83 + 0x35f9) as *mut u32) as [u8; 3];
    v215._3_1_ = *((v83 + 0x35fc) as *mut u32) as u8;
    v79 = *((v83 + 0x3600) as *mut u8);
    v214 = ((*((v83 + 0x3604) as *mut u32) as u32) >> 8) as [u8; 3];
    v213._0_3_ = *((v83 + 0x3601) as *mut u32) as [u8; 3];
    v213._3_1_ = *((v83 + 0x3604) as *mut u32) as u8;
    v80 = *((v83 + 0x3608) as *mut u8);
    v212 = ((*((v83 + 0x360c) as *mut u32) as u32) >> 8) as [u8; 3];
    v211._0_3_ = *((v83 + 0x3609) as *mut u32) as [u8; 3];
    v211._3_1_ = *((v83 + 0x360c) as *mut u32) as u8;
    v81 = *((v83 + 0x3610) as *mut u8);
    v210 = ((*((v83 + 0x3614) as *mut u32) as u32) >> 8) as [u8; 3];
    v209 = *((v83 + 0x3611) as *mut u32);
    v63 = *((v83 + 0x3618) as *mut u8);
    v208 = ((*((v83 + 0x361c) as *mut u32) as u32) >> 8) as [u8; 3];
    v207 = *((v83 + 0x3619) as *mut u32);
    v64 = *((v83 + 0x3620) as *mut u8);
    v206 = ((*((v83 + 0x3624) as *mut u32) as u32) >> 8) as [u8; 3];
    v205 = *((v83 + 0x3621) as *mut u32);
    v65 = *((v83 + 0x3628) as *mut u8);
    v204 = ((*((v83 + 0x362c) as *mut u32) as u32) >> 8) as [u8; 3];
    v61 = *((v83 + 0x3629) as *mut u32);
    v66 = *((v83 + 0x3630) as *mut u8);
    v202 = *((v83 + 0x3631) as *mut u32);
    v203 = ((*((v83 + 0x3634) as *mut u32) as u32) >> 8) as [u8; 3];
    v67 = *((v83 + 0x3638) as *mut u8);
    v200 = *((v83 + 0x3639) as *mut u32);
    v201 = ((*((v83 + 0x363c) as *mut u32) as u32) >> 8) as [u8; 3];
    v68 = *((v83 + 0x3640) as *mut u8);
    v198 = *((v83 + 0x3641) as *mut u32);
    v199 = ((*((v83 + 0x3644) as *mut u32) as u32) >> 8) as [u8; 3];
    v196 = *((v83 + 0x3649) as *mut u32);
    v197 = ((*((v83 + 0x364c) as *mut u32) as u32) >> 8) as [u8; 3];
    v195 = ((*((v83 + 0x3654) as *mut u32) as u32) >> 8) as [u8; 3];
    v194 = *((v83 + 0x3651) as *mut u32);
    v193 = ((*((v83 + 0x365c) as *mut u32) as u32) >> 8) as [u8; 3];
    v192 = *((v83 + 0x3659) as *mut u32);
    v69 = *((v83 + 0x3648) as *mut u8);
    v82 = *((v83 + 0x3650) as *mut u8);
    v88 = *((v83 + 0x3658) as *mut u8);
    v99 = *((v83 + 0x3670) as *mut u8);
    v98 = *((v83 + 0x3678) as *mut u8);
    v97 = *((v83 + 0x3680) as *mut u8);
    v95 = *((v83 + 0x3688) as *mut u8);
    v94 = *((v83 + 0x3690) as *mut u8);
    v93 = *((v83 + 0x3698) as *mut u8);
    v72 = *((v83 + 0x36a0) as *mut u8);
    v75 = *((v83 + 0x36a8) as *mut u8);
    v2 = *((v83 + 14000) as *mut u8);
    v3 = *((v83 + 0x36b8) as *mut u8);
    v4 = *((v83 + 0x36c0) as *mut u8);
    v5 = *((v83 + 0x36c8) as *mut u8);
    v6 = *((v83 + 0x36d0) as *mut u8);
    v7 = *((v83 + 0x36d8) as *mut u8);
    v8 = *((v83 + 0x36e0) as *mut u8);
    v96 = *((v83 + 0x36e8) as *mut u8);
    v100 = v91;
    if 3 <= v91 {
      if v91 != 3 {
        if v91 == 4 {
          /* kuna: unstructured goto to label_1026205d8 */ panic!("kuna: unstructured goto to label_1026205d8");
        }
        /* kuna: unstructured goto to label_10261f884 */ panic!("kuna: unstructured goto to label_10261f884");
      }
      v2 = v64;
      v4 = v66;
      v6 = v68;
      v8 = v82;
      v64 = v79;
      v79 = v87;
      v87 = v89;
      v90 = v86;
      /* kuna: unstructured goto to label_10261fbc4 */ panic!("kuna: unstructured goto to label_10261fbc4");
    }
// label_10261f884:
    if v88 != 2 {
      if v88 == 1 {
        /* kuna: unstructured goto to label_1026205d8 */ panic!("kuna: unstructured goto to label_1026205d8");
      }
      v70 = (v83 + 0x36e9) as *mut u32;
      v222 = ((*((v83 + 0x3674) as *mut u32) as u32) >> 8) as [u8; 3];
      v221._0_3_ = *((v83 + 0x3671) as *mut u32) as [u8; 3];
      v221._3_1_ = *((v83 + 0x3674) as *mut u32) as u8;
      v220 = ((*((v83 + 0x367c) as *mut u32) as u32) >> 8) as [u8; 3];
      v219._0_3_ = *((v83 + 0x3679) as *mut u32) as [u8; 3];
      v219._3_1_ = *((v83 + 0x367c) as *mut u32) as u8;
      v218 = ((*((v83 + 0x3684) as *mut u32) as u32) >> 8) as [u8; 3];
      v217._0_3_ = *((v83 + 0x3681) as *mut u32) as [u8; 3];
      v217._3_1_ = *((v83 + 0x3684) as *mut u32) as u8;
      v216 = ((*((v83 + 0x368c) as *mut u32) as u32) >> 8) as [u8; 3];
      v215 = *((v83 + 0x3689) as *mut u32);
      v213 = *((v83 + 0x3691) as *mut u32);
      v214 = ((*((v83 + 0x3694) as *mut u32) as u32) >> 8) as [u8; 3];
      v212 = ((*((v83 + 0x369c) as *mut u32) as u32) >> 8) as [u8; 3];
      v211 = *((v83 + 0x3699) as *mut u32);
      v210 = ((*((v83 + 0x36a4) as *mut u32) as u32) >> 8) as [u8; 3];
      v209 = *((v83 + 0x36a1) as *mut u32);
      v208 = ((*((v83 + 0x36ac) as *mut u32) as u32) >> 8) as [u8; 3];
      v207 = *((v83 + 0x36a9) as *mut u32);
      v206 = ((*((v83 + 0x36b4) as *mut u32) as u32) >> 8) as [u8; 3];
      v205 = *((v83 + 0x36b1) as *mut u32);
      v61 = *((v83 + 0x36b9) as *mut u32);
      v204 = ((*((v83 + 0x36bc) as *mut u32) as u32) >> 8) as [u8; 3];
      v202 = *((v83 + 0x36c1) as *mut u32);
      v203 = ((*((v83 + 0x36c4) as *mut u32) as u32) >> 8) as [u8; 3];
      v200 = *((v83 + 0x36c9) as *mut u32);
      v201 = ((*((v83 + 0x36cc) as *mut u32) as u32) >> 8) as [u8; 3];
      v198 = *((v83 + 0x36d1) as *mut u32);
      v199 = ((*((v83 + 0x36d4) as *mut u32) as u32) >> 8) as [u8; 3];
      v196 = *((v83 + 0x36d9) as *mut u32);
      v197 = ((*((v83 + 0x36dc) as *mut u32) as u32) >> 8) as [u8; 3];
      v194 = *((v83 + 0x36e1) as *mut u32);
      v195 = ((*((v83 + 0x36e4) as *mut u32) as u32) >> 8) as [u8; 3];
      v64 = v94;
      v80 = v93;
      v88 = v96;
      v79 = v98;
      v87 = v97;
      v78 = v95;
      v90 = v99;
      /* kuna: unstructured goto to label_10261fb90 */ panic!("kuna: unstructured goto to label_10261fb90");
    }
    v191 = ((*((v83 + 0x35dc) as *mut u32) as u32) >> 8) as [u8; 3];
    v190._0_3_ = *((v83 + 0x35d9) as *mut u32) as [u8; 3];
    v190._3_1_ = *((v83 + 0x35dc) as *mut u32) as u8;
    v189 = ((*((v83 + 0x35e4) as *mut u32) as u32) >> 8) as [u8; 3];
    v188._0_3_ = *((v83 + 0x35e1) as *mut u32) as [u8; 3];
    v188._3_1_ = *((v83 + 0x35e4) as *mut u32) as u8;
    v187 = ((*((v83 + 0x35ec) as *mut u32) as u32) >> 8) as [u8; 3];
    v186._0_3_ = *((v83 + 0x35e9) as *mut u32) as [u8; 3];
    v186._3_1_ = *((v83 + 0x35ec) as *mut u32) as u8;
    v185 = ((*((v83 + 0x35f4) as *mut u32) as u32) >> 8) as [u8; 3];
    v184 = *((v83 + 0x35f1) as *mut u32);
    v182 = *((v83 + 0x35f9) as *mut u32);
    v183 = ((*((v83 + 0x35fc) as *mut u32) as u32) >> 8) as [u8; 3];
    v181 = ((*((v83 + 0x3604) as *mut u32) as u32) >> 8) as [u8; 3];
    v180 = *((v83 + 0x3601) as *mut u32);
    v179 = ((*((v83 + 0x360c) as *mut u32) as u32) >> 8) as [u8; 3];
    v178 = *((v83 + 0x3609) as *mut u32);
    v177 = ((*((v83 + 0x3614) as *mut u32) as u32) >> 8) as [u8; 3];
    v176 = *((v83 + 0x3611) as *mut u32);
    v175 = ((*((v83 + 0x361c) as *mut u32) as u32) >> 8) as [u8; 3];
    v174 = *((v83 + 0x3619) as *mut u32);
    v172 = *((v83 + 0x3621) as *mut u32);
    v173 = ((*((v83 + 0x3624) as *mut u32) as u32) >> 8) as [u8; 3];
    v170 = *((v83 + 0x3629) as *mut u32);
    v171 = ((*((v83 + 0x362c) as *mut u32) as u32) >> 8) as [u8; 3];
    v168 = *((v83 + 0x3631) as *mut u32);
    v169 = ((*((v83 + 0x3634) as *mut u32) as u32) >> 8) as [u8; 3];
    v166 = *((v83 + 0x3639) as *mut u32);
    v167 = ((*((v83 + 0x363c) as *mut u32) as u32) >> 8) as [u8; 3];
    v164 = *((v83 + 0x3641) as *mut u32);
    v165 = ((*((v83 + 0x3644) as *mut u32) as u32) >> 8) as [u8; 3];
    v162 = *((v83 + 0x3649) as *mut u32);
    v163 = ((*((v83 + 0x364c) as *mut u32) as u32) >> 8) as [u8; 3];
    v160 = *((v83 + 0x3651) as *mut u32);
    v161 = ((*((v83 + 0x3654) as *mut u32) as u32) >> 8) as [u8; 3];
    v90 = v91;
  }
  else {
    v90 = *((v83 + 0x35d8) as *mut u8);
    v222 = ((*((v83 + 0x35dc) as *mut u32) as u32) >> 8) as [u8; 3];
    v221 = *((v83 + 0x35d9) as *mut u32);
    v79 = *((v83 + 0x35e0) as *mut u8);
    v219 = *((v83 + 0x35e1) as *mut u32);
    v220 = ((*((v83 + 0x35e4) as *mut u32) as u32) >> 8) as [u8; 3];
    v87 = *((v83 + 0x35e8) as *mut u8);
    v218 = ((*((v83 + 0x35ec) as *mut u32) as u32) >> 8) as [u8; 3];
    v217 = *((v83 + 0x35e9) as *mut u32);
    v215 = *((v83 + 0x35f1) as *mut u32);
    v78 = *((v83 + 0x35f0) as *mut u8);
    v216 = ((*((v83 + 0x35f4) as *mut u32) as u32) >> 8) as [u8; 3];
    v64 = *((v83 + 0x35f8) as *mut u8);
    v214 = ((*((v83 + 0x35fc) as *mut u32) as u32) >> 8) as [u8; 3];
    v213 = *((v83 + 0x35f9) as *mut u32);
    v80 = *((v83 + 0x3600) as *mut u8);
    v212 = ((*((v83 + 0x3604) as *mut u32) as u32) >> 8) as [u8; 3];
    v211 = *((v83 + 0x3601) as *mut u32);
    v72 = *((v83 + 0x3608) as *mut u8);
    v210 = ((*((v83 + 0x360c) as *mut u32) as u32) >> 8) as [u8; 3];
    v209._0_3_ = *((v83 + 0x3609) as *mut u32) as [u8; 3];
    v209._3_1_ = *((v83 + 0x360c) as *mut u32) as u8;
    v75 = *((v83 + 0x3610) as *mut u8);
    v207 = *((v83 + 0x3611) as *mut u32);
    v208 = ((*((v83 + 0x3614) as *mut u32) as u32) >> 8) as [u8; 3];
    v2 = *((v83 + 0x3618) as *mut u8);
    v205 = *((v83 + 0x3619) as *mut u32);
    v206 = ((*((v83 + 0x361c) as *mut u32) as u32) >> 8) as [u8; 3];
    v61 = *((v83 + 0x3621) as *mut u32);
    v3 = *((v83 + 0x3620) as *mut u8);
    v204 = ((*((v83 + 0x3624) as *mut u32) as u32) >> 8) as [u8; 3];
    v4 = *((v83 + 0x3628) as *mut u8);
    v202 = *((v83 + 0x3629) as *mut u32);
    v203 = ((*((v83 + 0x362c) as *mut u32) as u32) >> 8) as [u8; 3];
    v5 = *((v83 + 0x3630) as *mut u8);
    v200 = *((v83 + 0x3631) as *mut u32);
    v201 = ((*((v83 + 0x3634) as *mut u32) as u32) >> 8) as [u8; 3];
    v6 = *((v83 + 0x3638) as *mut u8);
    v198 = *((v83 + 0x3639) as *mut u32);
    v199 = ((*((v83 + 0x363c) as *mut u32) as u32) >> 8) as [u8; 3];
    v7 = *((v83 + 0x3640) as *mut u8);
    v196 = *((v83 + 0x3641) as *mut u32);
    v197 = ((*((v83 + 0x3644) as *mut u32) as u32) >> 8) as [u8; 3];
    v8 = *((v83 + 0x3648) as *mut u8);
    v194 = *((v83 + 0x3649) as *mut u32);
    v195 = ((*((v83 + 0x364c) as *mut u32) as u32) >> 8) as [u8; 3];
    v70 = (v83 + 0x3651) as *mut u32;
    v88 = *((v83 + 0x3650) as *mut u8);
// label_10261fb90:
    v193 = ((*((v70 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
    v192._0_3_ = *v70 as [u8; 3];
    v192._3_1_ = *((v70 as i64 + 3) as *mut u32) as u8;
    v65 = v3;
    v67 = v5;
    v69 = v7;
    v63 = v75;
    v81 = v72;
// label_10261fbc4:
    v89 = v78;
    v86 = v79;
    v82 = v88;
    v79 = v80;
    v78 = v64;
    v80 = v81;
    v81 = v63;
    v68 = v69;
    v69 = v8;
    v66 = v67;
    v67 = v6;
    v64 = v65;
    v65 = v4;
    v63 = v2;
    v191 = v222;
    v190 = v221;
    v189 = v220;
    v188 = v219;
    v187 = v218;
    v186 = v217;
    v185 = v216;
    v184 = v215;
    v183 = v214;
    v182 = v213;
    v181 = v212;
    v180 = v211;
    v179 = v210;
    v178 = v209;
    v177 = v208;
    v176 = v207;
    v175 = v206;
    v174 = v205;
    v173 = v204;
    v172 = v61;
    v171 = v203;
    v170 = v202;
    v169 = v201;
    v168 = v200;
    v167 = v199;
    v166 = v198;
    v165 = v197;
    v164 = v196;
    v163 = v195;
    v162 = v194;
    v161 = v193;
    v160 = v192;
    v91 = v81;
    if v90 == 0xff {
      /* kuna: unstructured goto to label_1026205d8 */ panic!("kuna: unstructured goto to label_1026205d8");
    }
  }
  v59 = v191;
  v57 = v190;
  v56 = v189;
  v54 = v188;
  v53 = v187;
  v51 = v186;
  v50 = v185;
  v49 = v184;
  v48 = v183;
  v47 = v182;
  v46 = v181;
  v44 = v180;
  v43 = v179;
  v41 = v178;
  v40 = v177;
  v38 = v176;
  v37 = v175;
  v36 = v174;
  v35 = v173;
  v34 = v172;
  v33 = v171;
  v32 = v170;
  v31 = v169;
  v30 = v168;
  v29 = v167;
  v28 = v166;
  v27 = v165;
  v26 = v164;
  v25 = v163;
  v24 = v162;
  v23 = v161;
  v22 = v160;
  v58 = v190._3_1_;
  v55 = v188._3_1_;
  v52 = v186._3_1_;
  v45 = v180._3_1_;
  v42 = v178._3_1_;
  v39 = v176._3_1_;
  v20 = v60 as u32 - 3;
  if v60 <= 2 {
    v20 = 2;
  }
  v88 = v62 as u8;
  v21 = v109 as u32 - 3;
  if v109 <= 2 {
    v21 = 2;
  }
  if v20 == v21 {
    v20 &= 0xff;
    v73 = v20 as u64;
    v77 = v21 as u64;
    if v20 != 0 { // branch-flip
      if v20 != 1 { // branch-flip
        if (v108 == v117 && (v60 == v109)) {
          if v60 != 0 { // branch-flip
            if v60 == 1 {
              /* kuna: unstructured goto to label_10261ff80 */ panic!("kuna: unstructured goto to label_10261ff80");
            }
            v74 = CONCAT26(v112,v111);
            v76 = CONCAT26(v114,v113);
            if (CONCAT26(v105,v104) == v76 && CONCAT26(v103,v102) == v74 && (v101 == v110)) {
              /* kuna: unstructured goto to label_10261ff94 */ panic!("kuna: unstructured goto to label_10261ff94");
            }
          }
          else {
            v73 = CONCAT62(v115,v114);
            v77 = v116;
            if v107 == v116 && CONCAT62(v106,v105) == v73 {
              /* kuna: unstructured goto to label_102620038 */ panic!("kuna: unstructured goto to label_102620038");
            }
          }
        }
      }
      else {
// label_10261ff80:
        v74 = CONCAT62(v113,v112);
        v76 = CONCAT62(v115,v114);
        if CONCAT62(v106,v105) == v76 && CONCAT62(v104,v103) == v74 {
// label_10261ff94:
          v75 = v76 as u8;
          v72 = v74 as u8;
          if v107 == v116 {
            /* kuna: unstructured goto to label_102620048 */ panic!("kuna: unstructured goto to label_102620048");
          }
        }
      }
    }
    else {
// label_102620038:
      v75 = v77 as u8;
      v72 = v73 as u8;
      if CONCAT62(v104,v103) == CONCAT62(v113,v112) {
// label_102620048:
        v71 = 0xff;
        /* kuna: unstructured goto to label_1026205e0 */ panic!("kuna: unstructured goto to label_1026205e0");
      }
    }
  }
  v1 = 0x2;
  if 2 <= *((v83 + 0x3808) as *mut u8) {
    v1 = *((v83 + 0x3808) as *mut u8) - 2;
  }
  if v1 != 0x2 { // branch-flip
    if v1 == 0x1 {
      /* kuna: unstructured goto to label_1026205d8 */ panic!("kuna: unstructured goto to label_1026205d8");
    }
    v2 = *((v83 + 0x3658) as *mut u8);
    v222 = ((*((v83 + 0x365c) as *mut u32) as u32) >> 8) as [u8; 3];
    v221 = *((v83 + 0x3659) as *mut u32);
    v3 = *((v83 + 0x3660) as *mut u8);
    v219 = *((v83 + 0x3661) as *mut u32);
    v220 = ((*((v83 + 0x3664) as *mut u32) as u32) >> 8) as [u8; 3];
    v4 = *((v83 + 0x3668) as *mut u8);
    v218 = ((*((v83 + 0x366c) as *mut u32) as u32) >> 8) as [u8; 3];
    v217 = *((v83 + 0x3669) as *mut u32);
    v215 = *((v83 + 0x3671) as *mut u32);
    v5 = *((v83 + 0x3670) as *mut u8);
    v216 = ((*((v83 + 0x3674) as *mut u32) as u32) >> 8) as [u8; 3];
    v9 = *((v83 + 0x3678) as *mut u8);
    v214 = ((*((v83 + 0x367c) as *mut u32) as u32) >> 8) as [u8; 3];
    v213 = *((v83 + 0x3679) as *mut u32);
    v10 = *((v83 + 0x3680) as *mut u8);
    v212 = ((*((v83 + 0x3684) as *mut u32) as u32) >> 8) as [u8; 3];
    v211 = *((v83 + 0x3681) as *mut u32);
    v11 = *((v83 + 0x3688) as *mut u8);
    v210 = ((*((v83 + 0x368c) as *mut u32) as u32) >> 8) as [u8; 3];
    v209._0_3_ = *((v83 + 0x3689) as *mut u32) as [u8; 3];
    v209._3_1_ = *((v83 + 0x368c) as *mut u32) as u8;
    v12 = *((v83 + 0x3690) as *mut u8);
    v207 = *((v83 + 0x3691) as *mut u32);
    v208 = ((*((v83 + 0x3694) as *mut u32) as u32) >> 8) as [u8; 3];
    v6 = *((v83 + 0x3698) as *mut u8);
    v205 = *((v83 + 0x3699) as *mut u32);
    v206 = ((*((v83 + 0x369c) as *mut u32) as u32) >> 8) as [u8; 3];
    v61 = *((v83 + 0x36a1) as *mut u32);
    v7 = *((v83 + 0x36a0) as *mut u8);
    v204 = ((*((v83 + 0x36a4) as *mut u32) as u32) >> 8) as [u8; 3];
    v8 = *((v83 + 0x36a8) as *mut u8);
    v202 = *((v83 + 0x36a9) as *mut u32);
    v203 = ((*((v83 + 0x36ac) as *mut u32) as u32) >> 8) as [u8; 3];
    v13 = *((v83 + 14000) as *mut u8);
    v200 = *((v83 + 0x36b1) as *mut u32);
    v201 = ((*((v83 + 0x36b4) as *mut u32) as u32) >> 8) as [u8; 3];
    v14 = *((v83 + 0x36b8) as *mut u8);
    v198 = *((v83 + 0x36b9) as *mut u32);
    v199 = ((*((v83 + 0x36bc) as *mut u32) as u32) >> 8) as [u8; 3];
    v15 = *((v83 + 0x36c0) as *mut u8);
    v196 = *((v83 + 0x36c1) as *mut u32);
    v197 = ((*((v83 + 0x36c4) as *mut u32) as u32) >> 8) as [u8; 3];
    v16 = *((v83 + 0x36c8) as *mut u8);
    v194 = *((v83 + 0x36c9) as *mut u32);
    v195 = ((*((v83 + 0x36cc) as *mut u32) as u32) >> 8) as [u8; 3];
    v70 = (v83 + 0x36d1) as *mut u32;
    v17 = *((v83 + 0x36d0) as *mut u8);
// label_102620214:
    v193 = ((*((v70 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
    v192._0_3_ = *v70 as [u8; 3];
    v192._3_1_ = *((v70 as i64 + 3) as *mut u32) as u8;
    v19 = v17;
    v18 = v5;
    v71 = v2;
// label_102620244:
    v99 = v7;
    v94 = v16;
    v95 = v15;
    v96 = v14;
    v97 = v13;
    v98 = v8;
    v91 = v6;
    v75 = v18;
    v72 = v4;
    v100 = v3;
    v191 = v222;
    v190 = v221;
    v189 = v220;
    v188 = v219;
    v187 = v218;
    v186 = v217;
    v185 = v216;
    v184 = v215;
    v183 = v214;
    v182 = v213;
    v181 = v212;
    v180 = v211;
    v179 = v210;
    v178 = v209;
    v177 = v208;
    v176 = v207;
    v175 = v206;
    v174 = v205;
    v173 = v204;
    v172 = v61;
    v171 = v203;
    v170 = v202;
    v169 = v201;
    v168 = v200;
    v167 = v199;
    v166 = v198;
    v165 = v197;
    v164 = v196;
    v163 = v195;
    v162 = v194;
    v161 = v193;
    v160 = v192;
    v93 = v19;
    v88 = v12;
    v85 = v11;
    v84 = v10;
    v18 = v9;
    if v71 == 0xff {
// label_1026205d8:
      *a0 = 0xff;
      return;
    }
  }
  else {
    v71 = *((v83 + 0x36f0) as *mut u8);
    v100 = *((v83 + 0x36f8) as *mut u8);
    v222 = ((*((v83 + 0x36fc) as *mut u32) as u32) >> 8) as [u8; 3];
    v221 = *((v83 + 0x36f9) as *mut u32);
    v72 = *((v83 + 0x3700) as *mut u8);
    v220 = ((*((v83 + 0x3704) as *mut u32) as u32) >> 8) as [u8; 3];
    v219 = *((v83 + 0x3701) as *mut u32);
    v75 = *((v83 + 0x3708) as *mut u8);
    v218 = ((*((v83 + 0x370c) as *mut u32) as u32) >> 8) as [u8; 3];
    v217 = *((v83 + 0x3709) as *mut u32);
    v18 = *((v83 + 0x3710) as *mut u8);
    v216 = ((*((v83 + 0x3714) as *mut u32) as u32) >> 8) as [u8; 3];
    v215._0_3_ = *((v83 + 0x3711) as *mut u32) as [u8; 3];
    v215._3_1_ = *((v83 + 0x3714) as *mut u32) as u8;
    v84 = *((v83 + 0x3718) as *mut u8);
    v214 = ((*((v83 + 0x371c) as *mut u32) as u32) >> 8) as [u8; 3];
    v213._0_3_ = *((v83 + 0x3719) as *mut u32) as [u8; 3];
    v213._3_1_ = *((v83 + 0x371c) as *mut u32) as u8;
    v85 = *((v83 + 0x3720) as *mut u8);
    v212 = ((*((v83 + 0x3724) as *mut u32) as u32) >> 8) as [u8; 3];
    v211._0_3_ = *((v83 + 0x3721) as *mut u32) as [u8; 3];
    v211._3_1_ = *((v83 + 0x3724) as *mut u32) as u8;
    v88 = *((v83 + 0x3728) as *mut u8);
    v210 = ((*((v83 + 0x372c) as *mut u32) as u32) >> 8) as [u8; 3];
    v209 = *((v83 + 0x3729) as *mut u32);
    v91 = *((v83 + 0x3730) as *mut u8);
    v208 = ((*((v83 + 0x3734) as *mut u32) as u32) >> 8) as [u8; 3];
    v207 = *((v83 + 0x3731) as *mut u32);
    v99 = *((v83 + 0x3738) as *mut u8);
    v206 = ((*((v83 + 0x373c) as *mut u32) as u32) >> 8) as [u8; 3];
    v205 = *((v83 + 0x3739) as *mut u32);
    v98 = *((v83 + 0x3740) as *mut u8);
    v204 = ((*((v83 + 0x3744) as *mut u32) as u32) >> 8) as [u8; 3];
    v61 = *((v83 + 0x3741) as *mut u32);
    v97 = *((v83 + 0x3748) as *mut u8);
    v202 = *((v83 + 0x3749) as *mut u32);
    v203 = ((*((v83 + 0x374c) as *mut u32) as u32) >> 8) as [u8; 3];
    v96 = *((v83 + 0x3750) as *mut u8);
    v200 = *((v83 + 0x3751) as *mut u32);
    v201 = ((*((v83 + 0x3754) as *mut u32) as u32) >> 8) as [u8; 3];
    v95 = *((v83 + 0x3758) as *mut u8);
    v198 = *((v83 + 0x3759) as *mut u32);
    v199 = ((*((v83 + 0x375c) as *mut u32) as u32) >> 8) as [u8; 3];
    v196 = *((v83 + 0x3761) as *mut u32);
    v197 = ((*((v83 + 0x3764) as *mut u32) as u32) >> 8) as [u8; 3];
    v195 = ((*((v83 + 0x376c) as *mut u32) as u32) >> 8) as [u8; 3];
    v194 = *((v83 + 0x3769) as *mut u32);
    v193 = ((*((v83 + 0x3774) as *mut u32) as u32) >> 8) as [u8; 3];
    v192 = *((v83 + 0x3771) as *mut u32);
    v94 = *((v83 + 0x3760) as *mut u8);
    v93 = *((v83 + 0x3768) as *mut u8);
    v19 = *((v83 + 0x3770) as *mut u8);
    v2 = *((v83 + 0x3788) as *mut u8);
    v3 = *((v83 + 0x3790) as *mut u8);
    v4 = *((v83 + 0x3798) as *mut u8);
    v5 = *((v83 + 0x37a0) as *mut u8);
    v9 = *((v83 + 0x37a8) as *mut u8);
    v10 = *((v83 + 0x37b0) as *mut u8);
    v11 = *((v83 + 0x37b8) as *mut u8);
    v12 = *((v83 + 0x37c0) as *mut u8);
    v6 = *((v83 + 0x37c8) as *mut u8);
    v7 = *((v83 + 0x37d0) as *mut u8);
    v8 = *((v83 + 0x37d8) as *mut u8);
    v13 = *((v83 + 0x37e0) as *mut u8);
    v14 = *((v83 + 0x37e8) as *mut u8);
    v15 = *((v83 + 0x37f0) as *mut u8);
    v16 = *((v83 + 0x37f8) as *mut u8);
    v17 = *((v83 + 0x3800) as *mut u8);
    if 3 <= v71 {
      if v71 != 3 {
        if v71 == 4 {
          /* kuna: unstructured goto to label_1026205d8 */ panic!("kuna: unstructured goto to label_1026205d8");
        }
        /* kuna: unstructured goto to label_1026205c8 */ panic!("kuna: unstructured goto to label_1026205c8");
      }
      v3 = v72;
      v4 = v75;
      v12 = v91;
      v6 = v99;
      v8 = v97;
      v13 = v96;
      v14 = v95;
      v15 = v94;
      v16 = v93;
      v71 = v100;
      v7 = v98;
      v11 = v88;
      v10 = v85;
      v9 = v84;
      /* kuna: unstructured goto to label_102620244 */ panic!("kuna: unstructured goto to label_102620244");
    }
// label_1026205c8:
    if v19 != 2 {
      if v19 == 1 {
        /* kuna: unstructured goto to label_1026205d8 */ panic!("kuna: unstructured goto to label_1026205d8");
      }
      v70 = (v83 + 0x3801) as *mut u32;
      v222 = ((*((v83 + 0x378c) as *mut u32) as u32) >> 8) as [u8; 3];
      v221._0_3_ = *((v83 + 0x3789) as *mut u32) as [u8; 3];
      v221._3_1_ = *((v83 + 0x378c) as *mut u32) as u8;
      v220 = ((*((v83 + 0x3794) as *mut u32) as u32) >> 8) as [u8; 3];
      v219._0_3_ = *((v83 + 0x3791) as *mut u32) as [u8; 3];
      v219._3_1_ = *((v83 + 0x3794) as *mut u32) as u8;
      v218 = ((*((v83 + 0x379c) as *mut u32) as u32) >> 8) as [u8; 3];
      v217._0_3_ = *((v83 + 0x3799) as *mut u32) as [u8; 3];
      v217._3_1_ = *((v83 + 0x379c) as *mut u32) as u8;
      v216 = ((*((v83 + 0x37a4) as *mut u32) as u32) >> 8) as [u8; 3];
      v215 = *((v83 + 0x37a1) as *mut u32);
      v213 = *((v83 + 0x37a9) as *mut u32);
      v214 = ((*((v83 + 0x37ac) as *mut u32) as u32) >> 8) as [u8; 3];
      v212 = ((*((v83 + 0x37b4) as *mut u32) as u32) >> 8) as [u8; 3];
      v211 = *((v83 + 0x37b1) as *mut u32);
      v210 = ((*((v83 + 0x37bc) as *mut u32) as u32) >> 8) as [u8; 3];
      v209 = *((v83 + 0x37b9) as *mut u32);
      v208 = ((*((v83 + 0x37c4) as *mut u32) as u32) >> 8) as [u8; 3];
      v207 = *((v83 + 0x37c1) as *mut u32);
      v206 = ((*((v83 + 0x37cc) as *mut u32) as u32) >> 8) as [u8; 3];
      v205 = *((v83 + 0x37c9) as *mut u32);
      v61 = *((v83 + 0x37d1) as *mut u32);
      v204 = ((*((v83 + 0x37d4) as *mut u32) as u32) >> 8) as [u8; 3];
      v202 = *((v83 + 0x37d9) as *mut u32);
      v203 = ((*((v83 + 0x37dc) as *mut u32) as u32) >> 8) as [u8; 3];
      v200 = *((v83 + 0x37e1) as *mut u32);
      v201 = ((*((v83 + 0x37e4) as *mut u32) as u32) >> 8) as [u8; 3];
      v198 = *((v83 + 0x37e9) as *mut u32);
      v199 = ((*((v83 + 0x37ec) as *mut u32) as u32) >> 8) as [u8; 3];
      v196 = *((v83 + 0x37f1) as *mut u32);
      v197 = ((*((v83 + 0x37f4) as *mut u32) as u32) >> 8) as [u8; 3];
      v194 = *((v83 + 0x37f9) as *mut u32);
      v195 = ((*((v83 + 0x37fc) as *mut u32) as u32) >> 8) as [u8; 3];
      /* kuna: unstructured goto to label_102620214 */ panic!("kuna: unstructured goto to label_102620214");
    }
    v191 = ((*((v83 + 0x36f4) as *mut u32) as u32) >> 8) as [u8; 3];
    v190._0_3_ = *((v83 + 0x36f1) as *mut u32) as [u8; 3];
    v190._3_1_ = *((v83 + 0x36f4) as *mut u32) as u8;
    v189 = ((*((v83 + 0x36fc) as *mut u32) as u32) >> 8) as [u8; 3];
    v188._0_3_ = *((v83 + 0x36f9) as *mut u32) as [u8; 3];
    v188._3_1_ = *((v83 + 0x36fc) as *mut u32) as u8;
    v187 = ((*((v83 + 0x3704) as *mut u32) as u32) >> 8) as [u8; 3];
    v186._0_3_ = *((v83 + 0x3701) as *mut u32) as [u8; 3];
    v186._3_1_ = *((v83 + 0x3704) as *mut u32) as u8;
    v185 = ((*((v83 + 0x370c) as *mut u32) as u32) >> 8) as [u8; 3];
    v184 = *((v83 + 0x3709) as *mut u32);
    v182 = *((v83 + 0x3711) as *mut u32);
    v183 = ((*((v83 + 0x3714) as *mut u32) as u32) >> 8) as [u8; 3];
    v181 = ((*((v83 + 0x371c) as *mut u32) as u32) >> 8) as [u8; 3];
    v180 = *((v83 + 0x3719) as *mut u32);
    v179 = ((*((v83 + 0x3724) as *mut u32) as u32) >> 8) as [u8; 3];
    v178 = *((v83 + 0x3721) as *mut u32);
    v177 = ((*((v83 + 0x372c) as *mut u32) as u32) >> 8) as [u8; 3];
    v176 = *((v83 + 0x3729) as *mut u32);
    v175 = ((*((v83 + 0x3734) as *mut u32) as u32) >> 8) as [u8; 3];
    v174 = *((v83 + 0x3731) as *mut u32);
    v172 = *((v83 + 0x3739) as *mut u32);
    v173 = ((*((v83 + 0x373c) as *mut u32) as u32) >> 8) as [u8; 3];
    v170 = *((v83 + 0x3741) as *mut u32);
    v171 = ((*((v83 + 0x3744) as *mut u32) as u32) >> 8) as [u8; 3];
    v168 = *((v83 + 0x3749) as *mut u32);
    v169 = ((*((v83 + 0x374c) as *mut u32) as u32) >> 8) as [u8; 3];
    v166 = *((v83 + 0x3751) as *mut u32);
    v167 = ((*((v83 + 0x3754) as *mut u32) as u32) >> 8) as [u8; 3];
    v164 = *((v83 + 0x3759) as *mut u32);
    v165 = ((*((v83 + 0x375c) as *mut u32) as u32) >> 8) as [u8; 3];
    v162 = *((v83 + 0x3761) as *mut u32);
    v163 = ((*((v83 + 0x3764) as *mut u32) as u32) >> 8) as [u8; 3];
    v160 = *((v83 + 0x3769) as *mut u32);
    v161 = ((*((v83 + 0x376c) as *mut u32) as u32) >> 8) as [u8; 3];
  }
  v83 = v18 as u64;
  v149 = v191;
  v148 = v190;
  v147 = v189;
  v146 = v188;
  v145 = v187;
  v144 = v186;
  v143 = v185;
  v142 = v184;
  v141 = v183;
  v140 = v182;
  v139 = v181;
  v138 = v180;
  v137 = v179;
  v136 = v178;
  v135 = v177;
  v134 = v176;
  v133 = v175;
  v132 = v174;
  v131 = v173;
  v130 = v172;
  v129 = v171;
  v128 = v170;
  v127 = v169;
  v126 = v168;
  v125 = v167;
  v124 = v166;
  v123 = v165;
  v122 = v164;
  v121 = v163;
  v120 = v162;
  v119 = v161;
  v118 = v160;
// label_1026205e0:
  *a0 = v90;
  a0[8] = v86;
  a0[0x10] = v87;
  a0[0x18] = v89;
  *(&mut a0[4] as *mut u32) = CONCAT31(v59,v58);
  *(&mut a0[1] as *mut u32) = v57;
  *(&mut a0[0xc] as *mut u32) = CONCAT31(v56,v55);
  *(&mut a0[9] as *mut u32) = v54;
  *(&mut a0[0x14] as *mut u32) = CONCAT31(v53,v52);
  *(&mut a0[0x11] as *mut u32) = v51;
  v159 = ((v49 as u32) >> 0x18) as u8;
  *(&mut a0[0x1c] as *mut u32) = CONCAT31(v50,v159);
  *(&mut a0[0x19] as *mut u32) = v49;
  a0[0x20] = v78;
  v158 = ((v47 as u32) >> 0x18) as u8;
  *(&mut a0[0x24] as *mut u32) = CONCAT31(v48,v158);
  *(&mut a0[0x21] as *mut u32) = v47;
  a0[0x28] = v79;
  *(&mut a0[0x2c] as *mut u32) = CONCAT31(v46,v45);
  *(&mut a0[0x29] as *mut u32) = v44;
  a0[0x30] = v80;
  *(&mut a0[0x34] as *mut u32) = CONCAT31(v43,v42);
  *(&mut a0[0x31] as *mut u32) = v41;
  a0[0x38] = v81;
  *(&mut a0[0x3c] as *mut u32) = CONCAT31(v40,v39);
  *(&mut a0[0x39] as *mut u32) = v38;
  a0[0x40] = v63;
  v157 = ((v36 as u32) >> 0x18) as u8;
  *(&mut a0[0x44] as *mut u32) = CONCAT31(v37,v157);
  *(&mut a0[0x41] as *mut u32) = v36;
  a0[0x48] = v64;
  v156 = ((v34 as u32) >> 0x18) as u8;
  *(&mut a0[0x4c] as *mut u32) = CONCAT31(v35,v156);
  *(&mut a0[0x49] as *mut u32) = v34;
  a0[0x50] = v65;
  v155 = ((v32 as u32) >> 0x18) as u8;
  *(&mut a0[0x54] as *mut u32) = CONCAT31(v33,v155);
  *(&mut a0[0x51] as *mut u32) = v32;
  a0[0x58] = v66;
  v154 = ((v30 as u32) >> 0x18) as u8;
  *(&mut a0[0x5c] as *mut u32) = CONCAT31(v31,v154);
  *(&mut a0[0x59] as *mut u32) = v30;
  a0[0x60] = v67;
  v153 = ((v28 as u32) >> 0x18) as u8;
  *(&mut a0[100] as *mut u32) = CONCAT31(v29,v153);
  *(&mut a0[0x61] as *mut u32) = v28;
  a0[0x68] = v68;
  v152 = ((v26 as u32) >> 0x18) as u8;
  *(&mut a0[0x6c] as *mut u32) = CONCAT31(v27,v152);
  *(&mut a0[0x69] as *mut u32) = v26;
  a0[0x70] = v69;
  v151 = ((v24 as u32) >> 0x18) as u8;
  *(&mut a0[0x74] as *mut u32) = CONCAT31(v25,v151);
  *(&mut a0[0x71] as *mut u32) = v24;
  a0[0x78] = v82;
  v150 = ((v22 as u32) >> 0x18) as u8;
  *(&mut a0[0x7c] as *mut u32) = CONCAT31(v23,v150);
  *(&mut a0[0x79] as *mut u32) = v22;
  a0[0x80] = v71;
  *(&mut a0[0x84] as *mut u32) = CONCAT31(v149,v148._3_1_);
  *(&mut a0[0x81] as *mut u32) = v148;
  a0[0x88] = v100;
  *(&mut a0[0x8c] as *mut u32) = CONCAT31(v147,v146._3_1_);
  *(&mut a0[0x89] as *mut u32) = v146;
  a0[0x90] = v72;
  *(&mut a0[0x94] as *mut u32) = CONCAT31(v145,v144._3_1_);
  *(&mut a0[0x91] as *mut u32) = v144;
  a0[0x98] = v75;
  *(&mut a0[0x9c] as *mut u32) = CONCAT31(v143,v142._3_1_);
  *(&mut a0[0x99] as *mut u32) = v142;
  a0[0xa0] = v83 as u8;
  *(&mut a0[0xa4] as *mut u32) = CONCAT31(v141,v140._3_1_);
  *(&mut a0[0xa1] as *mut u32) = v140;
  a0[0xa8] = v84;
  *(&mut a0[0xac] as *mut u32) = CONCAT31(v139,v138._3_1_);
  *(&mut a0[0xa9] as *mut u32) = v138;
  a0[0xb0] = v85;
  *(&mut a0[0xb4] as *mut u32) = CONCAT31(v137,v136._3_1_);
  *(&mut a0[0xb1] as *mut u32) = v136;
  a0[0xb8] = v88;
  *(&mut a0[0xbc] as *mut u32) = CONCAT31(v135,v134._3_1_);
  *(&mut a0[0xb9] as *mut u32) = v134;
  a0[0xc0] = v91;
  *(&mut a0[0xc4] as *mut u32) = CONCAT31(v133,v132._3_1_);
  *(&mut a0[0xc1] as *mut u32) = v132;
  a0[200] = v99;
  *(&mut a0[0xcc] as *mut u32) = CONCAT31(v131,v130._3_1_);
  *(&mut a0[0xc9] as *mut u32) = v130;
  a0[0xd0] = v98;
  *(&mut a0[0xd4] as *mut u32) = CONCAT31(v129,v128._3_1_);
  *(&mut a0[0xd1] as *mut u32) = v128;
  a0[0xd8] = v97;
  *(&mut a0[0xdc] as *mut u32) = CONCAT31(v127,v126._3_1_);
  *(&mut a0[0xd9] as *mut u32) = v126;
  a0[0xe0] = v96;
  *(&mut a0[0xe4] as *mut u32) = CONCAT31(v125,v124._3_1_);
  *(&mut a0[0xe1] as *mut u32) = v124;
  a0[0xe8] = v95;
  *(&mut a0[0xec] as *mut u32) = CONCAT31(v123,v122._3_1_);
  *(&mut a0[0xe9] as *mut u32) = v122;
  a0[0xf0] = v94;
  *(&mut a0[0xf4] as *mut u32) = CONCAT31(v121,v120._3_1_);
  *(&mut a0[0xf1] as *mut u32) = v120;
  a0[0xf8] = v93;
  *(&mut a0[0xfc] as *mut u32) = CONCAT31(v119,v118._3_1_);
  *(&mut a0[0xf9] as *mut u32) = v118;
  return;
}
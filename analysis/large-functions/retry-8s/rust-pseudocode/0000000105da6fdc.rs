// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105da6fdc; symbol: __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB6_7storage16StorageAllocatorEB6_

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB6_7storage16StorageAllocatorEB6_(mut a0: *mut i64, mut a1: *mut [u8; 16], mut a2: i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut (), mut a6: u32) // return-dupe x3
{
  let mut v1: i64; // stack - 0x28d8 | x10 | x13 | x14
  let mut v2: *mut i64; // stack - 0x1110 | stack - 0x2930 | x10 | x8
  let mut v3: *mut [u8; 16]; // stack - 0x28d0 | x11 | x8
  let mut v4: u8; // tmp
  let mut v5: *mut i64; // stack - 0x1118 | stack - 0x2988 | x21 | x22 | x8 | x9
  let mut v6: u8; // stack - 0x2964 | w10 | w8
  let mut v7: u8; // stack - 0x2968 | w8
  let mut v8: u8; // w10
  let mut v9: u8; // stack - 0x10f8 | stack - 0x1118 | w25
  let mut v10: [u8; 16]; // q1 | stack - 0x1110 | stack - 0x11e2 | stack - 0x11e7 | stack - 0x11e8
  let mut v11: [u8; 16]; // q1 | stack - 0x1110 | stack - 0x11e2 | stack - 0x11e7 | stack - 0x11e8
  let mut v12: [u8; 16]; // q0 | stack - 0x1124 | stack - 0x1128 | stack - 0x1130 | stack - 0x80 | x8
  let mut v13: [u8; 16]; // q0 | stack - 0x1117 | stack - 0x1118 | stack - 0x11b0 | stack - 0x11ba | stack - 0x11e8 | stack - 0x11ea | stack - 0x11ff | stack - 0x1200 | stack - 0x22f0 | x1:x0
  let mut v14: [u8; 16]; // q0 | q1 | stack - 0x1108 | stack - 0x1117 | stack - 0x1118 | stack - 0x22f0
  let mut v15: *mut u64; // stack - 0x2858 | x0 | x24 | x9
  let mut v16: [u8; 7]; // tmp
  let mut v17: i64; // tmp
  let mut v18: u8; // stack - 0x11d0
  let mut v19: [u8; 7]; // stack - 0x11cf
  let mut v20: u32; // stack - 0x1128
  let mut v21: u8; // stack - 0x1118
  let mut v22: [u8; 7]; // stack - 0x1117
  let mut v23: [u8; 7]; // stack - 0x1117
  let mut v24: u64; // stack - 0x1290 | stack - 0x12a0 | x14 | x19 | x26
  let mut v25: u64; // stack - 0x1278 | x20 | x25
  let mut v26: u64; // stack - 0x1270 | x10 | x27 | x28
  let mut v27: u8; // stack - 0x1120 | stack - 0x1200 | w8
  let mut v28: [u8; 544]; // stack - 0x25e8 | w11
  let mut v29: i64; // d0 | d1 | q1 | stack - 0x22f0 | stack - 0x2370 | x8 | x9
  let mut v30: [u8; 544]; // stack - 0x2810
  let mut v31: i64; // d1 | q0 | q1 | stack - 0x22b8 | stack - 0x2338
  let mut v32: u32; // stack - 0x1108
  let mut v33: i64; // d0 | stack - 0x2388 | x8
  let mut v34: i64; // d0 | stack - 0x1260 | stack - 0xd0
  let mut v35: [u8; 16]; // d0 | q0 | stack - 0x1117 | stack - 0x1118 | stack - 0x1148 | stack - 0x1150 | stack - 0x11d0 | stack - 0x1240 | stack - 0x1248 | stack - 0x98 | stack - 0xa0 | x21 | x8
  let mut v36: [u64; 5]; // stack - 0x1eb8
  let mut v37: u32; // stack - 0x10f7 | stack - 0x1170 | w8 | w9
  let mut v38: [u8; 16]; // d0 | q0 | stack - 0x1148 | stack - 0x1150 | stack - 0x11d0 | stack - 0x98 | stack - 0xa0 | x21
  let mut v39: u8; // stack - 0x1200
  let mut v40: u8; // stack - 0x11d0
  let mut v41: u64; // d0 | stack - 0x11a0 | x8
  let mut v42: i64; // d0 | stack - 0x1120 | stack - 0x23c0 | x8
  let mut v43: i64; // d0 | stack - 0x1260 | x8
  let mut v44: i64; // stack - 0x1248 | x8
  let mut v45: i64; // d1 | stack - 0x2318 | x8
  let mut v46: [u8; 3032]; // stack - 0x1e90
  let mut v47: bool; // cy | tmpcy | tmpzr | w10 | w11 | w8 | w9 | zr
  let mut v48: bool; // tmpzr | w8 | zr
  let mut v49: bool; // tmpzr | zr
  let mut v50: bool; // stack - 0x2944 | tmpzr | w22 | w27 | zr
  let mut v51: i64; // stack - 0x28a0 | x0 | x10 | x26 | x27 | x8
  let mut v52: *mut u64; // x0 | x10 | x12 | x19 | x20 | x8 | x9
  let mut v53: *mut [u8; 16]; // stack - 0x2950 | x0 | x21 | x22 | x8
  let mut v54: u64; // q0 | stack - 0x1128 | stack - 0x11f0 | stack - 0x1278 | stack - 0x2830 | stack - 0x2978 | x1 | x11 | x19 | x20 | x25 | x26 | x8 | x9
  let mut v55: u64; // stack - 0x1280 | x1 | x27 | x28
  let mut v56: u64; // d0 | d1 | stack - 0x1120 | stack - 0x1150 | stack - 0x11c0 | stack - 0x11cf | stack - 0x11d0 | stack - 0x11ff | stack - 0x28c8 | stack - 0xa0 | x0 | x1 | x10 | x20 | x21 | x22 | x8 | x9
  let mut v57: u64; // q0 | stack - 0x1120 | stack - 0x1128 | stack - 0x11e0 | stack - 0x2390 | x2 | x27 | x9
  let mut v58: i64; // stack - 0x2870 | x10 | x12 | x8
  let mut v59: *mut i64; // stack - 0x1118 | stack - 0x22e8 | stack - 0x2938 | x10 | x11 | x21 | x22 | x8 | x9
  let mut v60: u64; // stack - 0x2908 | x8 | x9
  let mut v61: u64; // stack - 0x1288 | x20 | x25 | x8
  let mut v62: i64; // stack - 0x1238 | stack - 0x28a0 | stack - 0x90 | x0 | x10 | x19 | x20 | x26 | x27 | x28 | x8
  let mut v63: u64; // q0 | q1 | stack - 0x1180 | stack - 0x11a8 | stack - 0x11b8 | stack - 0x11c7 | stack - 0x11f7 | x10 | x11 | x8
  let mut v64: *mut [u8; 16]; // x8
  let mut v65: *mut [u8; 16]; // x0 | x21 | x22 | x8
  let mut v66: u32; // w9
  let mut v67: u64; // stack - 0x2830 | stack - 0x2978 | x8 | x9
  let mut v68: *mut i64; // stack - 0x1110 | stack - 0x1298 | stack - 0x12a8 | x12 | x21 | x23 | x9
  let mut v69: *mut i64; // stack - 0x12a8 | stack - 0x2868 | x11 | x13 | x19 | x21 | x23 | x9
  let mut v70: *mut u64; // x9
  let mut v71: *mut u64; // x9
  let mut v72: u8; // stack - 0x1120 | w10
  let mut v73: u32; // stack - 0x296c | w10 | w20 | w21 | w8
  let mut v74: *mut u64; // x10 | x12 | x8
  let mut v75: *mut u64; // x10
  let mut v76: *mut [u8; 16]; // stack - 0x29a0 | x10 | x8
  let mut v77: u64; // stack - 0x1270 | x10 | x27 | x28
  let mut v78: u64; // stack - 0x1270 | stack - 0x2860 | x10 | x11 | x12 | x27 | x28
  let mut v79: u64; // x10
  let mut v80: u64; // stack - 0x1108 | stack - 0x1118 | stack - 0x1288 | stack - 0x12a0 | stack - 0x2820 | stack - 0x2830 | stack - 0x28e0 | x10 | x11 | x15 | x19 | x20 | x25 | x26 | x8 | x9
  let mut v81: *mut u8; // x11
  let mut v82: *mut i64; // stack - 0x12a8 | x11 | x12 | x21 | x23 | x9
  let mut v83: u64; // stack - 0x12a0 | x15 | x19 | x26
  let mut v84: u64; // stack - 0x11d0 | stack - 0x1200 | stack - 0x12a0 | stack - 0x12b8 | stack - 0x28b8 | x0 | x15 | x19 | x20 | x25 | x26
  let mut v85: *mut i64; // stack - 0x1110 | stack - 0x1298 | stack - 0x12a8 | stack - 0x28c0 | x10 | x19 | x21 | x23 | x24 | x28 | x8
  let mut v86: u32; // stack - 0x296c | w10 | w11 | w20 | w23 | w8
  let mut v87: i64; // q1 | x20
  let mut v88: u64; // stack - 0x1278 | x11 | x20 | x25
  let mut v89: u64; // stack - 0x1290 | stack - 0x12a0 | x14 | x19 | x20 | x26
  let mut v90: u32; // stack - 0x2994 | w11 | w13 | w21 | w9
  let mut v91: *mut i64; // stack - 0x28c0 | x10 | x21 | x24 | x28 | x8 | x9
  let mut v92: i64; // stack - 0x28e8 | stack - 0x28f8 | x21 | x27 | x9
  let mut v93: u64; // stack - 0x1280 | stack - 0x28e0 | x1 | x14 | x19 | x21 | x27 | x28
  let mut v94: *mut u8; // x21
  let mut v95: i64; // stack - 0x28c8 | x22 | x8
  let mut v96: *mut i64; // x22 | x9
  let mut v97: u64; // stack - 0x2850 | x24 | x8 | x9
  let mut v98: *mut u64; // stack - 0x2858 | stack - 0x2958 | x0 | x24 | x9
  let mut v99: u32; // w10 | w25
  let mut v100: i64; // d1 | stack - 0x2378 | stack - 0x28f0 | x10 | x19 | x28 | x8
  let mut v101: u64; // d1 | stack - 0x11f0
  let mut v102: u64; // q1 | stack - 0x11e8
  let mut v103: u64; // stack - 0x29a8 | x8
  let mut v104: u64; // stack - 0x2910 | x8
  let mut v105: i64; // stack - 0x28f8 | x10 | x21 | x27 | x8 | x9
  let mut v106: u64; // stack - 0x1280 | stack - 0x28e0 | x1 | x10 | x14 | x19 | x27 | x28 | x8 | x9
  let mut v107: i64; // stack - 0x2890 | x8 | x9
  let mut v108: u64; // stack - 0x2860 | stack - 0x2880 | x10 | x12 | x20 | x8 | x9
  let mut v109: *mut i64; // stack - 0x1120 | stack - 0x12a8 | stack - 0x2848 | x12 | x21 | x23 | x8 | x9
  let mut v110: *mut i64; // stack - 0x1110 | stack - 0x2840 | stack - 0x2868 | x10 | x11 | x13 | x19 | x2 | x8 | x9
  let mut v111: u64; // stack - 0x1108 | stack - 0x1290 | stack - 0x12a0 | stack - 0x2838 | x14 | x19 | x26 | x8
  let mut v112: u64; // stack - 0x1108 | stack - 0x2830 | x11 | x19 | x8 | x9
  let mut v113: u64; // stack - 0x1280 | stack - 0x2828 | stack - 0x28e0 | x1 | x14 | x19 | x27 | x28 | x3
  let mut v114: u64; // stack - 0x1118 | stack - 0x12a0 | stack - 0x2820 | x15 | x19 | x20 | x26 | x8
  let mut v115: *mut i64; // stack - 0x1110 | stack - 0x22e0 | stack - 0x25f0 | stack - 0x2898 | x21 | x24 | x27 | x28 | x4 | x9
  let mut v116: *mut (); // stack - 0x22e0 | stack - 0x23c8 | stack - 0x2878 | x10 | x25 | x26 | x5
  let mut v117: u64; // q0 | stack - 0x1118 | stack - 0x23b8
  let mut v118: u64; // stack - 0x23b0
  let mut v119: i64; // stack - 0x23a8 | x1
  let mut v120: u64; // stack - 0x23a0
  let mut v121: u64; // stack - 0x2398
  let mut v122: u64; // stack - 0x1120 | stack - 0x2390 | x27 | x8
  let mut v123: i64; // q0 | stack - 0x2380 | x8
  let mut v124: i64; // d1 | stack - 0x2378 | x19
  let mut v125: i64; // d0 | stack - 0x22f0 | stack - 0x2370 | x8
  let mut v126: u64; // q0 | stack - 0x2368
  let mut v127: u64; // d1 | stack - 0x2360
  let mut v128: u64; // d0 | q1 | stack - 0x22d8 | stack - 0x2358
  let mut v129: u64; // d0 | q0 | stack - 0x22d0 | stack - 0x2350
  let mut v130: u64; // q0 | stack - 0x22c8 | stack - 0x2348
  let mut v131: u64; // d1 | stack - 0x22c0 | stack - 0x2340
  let mut v132: i64; // q1 | stack - 0x22b8 | stack - 0x2338 | x8
  let mut v133: i64; // d0 | stack - 0x22b0 | stack - 0x2330
  let mut v134: i64; // q0 | stack - 0x22a8 | stack - 0x2328
  let mut v135: i64; // stack - 0x22a0 | stack - 0x2320 | x9
  let mut v136: i64; // d0 | q1 | stack - 0x2310 | stack - 0xa0
  let mut v137: i64; // d0 | q0 | stack - 0x2308 | stack - 0x98
  let mut v138: [u8; 16]; // q0 | q1 | stack - 0x2300 | stack - 0x90 | x8
  let mut v139: [u8; 7]; // stack - 0x22e8
  let mut v140: u8; // stack - 0x22e1
  let mut v141: [u8; 7]; // stack - 0x22e0
  let mut v142: u8; // stack - 0x22d9
  let mut v143: u64; // d0 | d1 | q0 | q1 | stack - 0x22d8 | stack - 0x2358
  let mut v144: i64; // d0 | d1 | q0 | q1 | stack - 0x22d0 | stack - 0x2350
  let mut v145: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x22c8 | stack - 0x2340 | stack - 0x2348
  let mut v146: i64; // d0 | q1 | stack - 0x22b0 | stack - 0x2330
  let mut v147: i64; // d0 | q0 | stack - 0x22a8 | stack - 0x2328
  let mut v148: i64; // q0 | stack - 0x22a0 | stack - 0x2320 | x8 | x9
  let mut v149: u64; // stack - 0x2060
  let mut v150: u32; // stack - 0x1ec0
  let mut v151: u64; // stack - 0x12b8 | x0
  let mut v152: *mut i64; // stack - 0x12a8 | x12 | x21 | x23 | x9
  let mut v153: u64; // stack - 0x12a0 | x15 | x19 | x26
  let mut v154: *mut i64; // stack - 0x1298 | stack - 0x12a8 | x12 | x21 | x23
  let mut v155: u64; // stack - 0x1290 | stack - 0x12a0 | x14 | x19 | x26
  let mut v156: u64; // stack - 0x1288 | x20 | x25 | x8
  let mut v157: u64; // stack - 0x1280 | x1 | x27 | x28
  let mut v158: u64; // stack - 0x1278 | x11 | x20 | x25
  let mut v159: u64; // stack - 0x1270 | x10 | x27 | x28
  let mut v160: u64; // q0 | stack - 0x1258
  let mut v161: u64; // stack - 0x1250 | x8
  let mut v162: i64; // stack - 0x1240 | x8
  let mut v163: i64; // stack - 0x1238 | stack - 0x90 | x19 | x8
  let mut v164: [u8; 16]; // q0 | stack - 0x11c8 | stack - 0x1230
  let mut v165: [u8; 16]; // q1 | stack - 0x11b8 | stack - 0x1220
  let mut v166: u64; // stack - 0x11a8 | stack - 0x1210 | x8 | x9
  let mut v167: [u8; 7]; // stack - 0x11ff
  let mut v168: u8; // stack - 0x11f8
  let mut v169: [u8; 7]; // stack - 0x11f7
  let mut v170: u8; // stack - 0x11db | stack - 0x11f0 | w9
  let mut v171: i32; // stack - 0x11da | stack - 0x11ef | w13 | w14 | w9
  let mut v172: u8; // stack - 0x11eb
  let mut v173: u16; // stack - 0x11ea
  let mut v174: u8; // stack - 0x11e8
  let mut v175: [u8; 5]; // stack - 0x11e7
  let mut v176: u16; // stack - 0x11e2
  let mut v177: u8; // stack - 0x11e0
  let mut v178: i32; // stack - 0x11df | w13
  let mut v179: u8; // stack - 0x11db | stack - 0x11f0
  let mut v180: u16; // stack - 0x11da
  let mut v181: [u8; 7]; // stack - 0x11cf
  let mut v182: u8; // stack - 0x11c8
  let mut v183: [u8; 7]; // stack - 0x11c7
  let mut v184: u8; // stack - 0x11c0 | w8
  let mut v185: i32; // stack - 0x11bf | w12 | w8
  let mut v186: u8; // stack - 0x11bb
  let mut v187: u16; // stack - 0x11ba
  let mut v188: u8; // stack - 0x11b8
  let mut v189: [u8; 5]; // stack - 0x11b7
  let mut v190: u16; // stack - 0x11b2
  let mut v191: u8; // stack - 0x11b0
  let mut v192: i32; // stack - 0x11af | w12
  let mut v193: u8; // stack - 0x11ab
  let mut v194: u16; // stack - 0x11aa
  let mut v195: u8; // stack - 0x11a8 | w8
  let mut v196: i64; // q0 | stack - 0x1198
  let mut v197: i64; // d1 | stack - 0x1190 | stack - 0x11b8
  let mut v198: i64; // q1 | stack - 0x1188 | stack - 0x11b0
  let mut v199: u32; // stack - 0x116c
  let mut v200: u64; // d1 | q0 | stack - 0x1140
  let mut v201: i64; // d0 | q1 | stack - 0x1138
  let mut v202: u64; // d0 | q0 | stack - 0x1130 | x8
  let mut v203: u32; // stack - 0x1128 | w8 | w9
  let mut v204: u32; // stack - 0x1124
  let mut v205: [u8; 7]; // stack - 0x111f | stack - 0x11ff
  let mut v206: u8; // stack - 0x1118 | stack - 0x11f8 | w20
  let mut v207: [u8; 7]; // stack - 0x1117 | stack - 0x11f7
  let mut v208: *mut i64; // q0 | stack - 0x10e8 | stack - 0x1110 | stack - 0x1298 | stack - 0x12a8 | stack - 0x22e0 | stack - 0x25f0 | stack - 0x2898 | stack - 0x2930 | stack - 0x98 | x10 | x12 | x19 | x21 | x23 | x24 | x27 | x28 | x4 | x8 | x9
  let mut v209: u32; // stack - 0x1104
  let mut v210: u32; // stack - 0x1100
  let mut v211: u32; // stack - 0x10fc
  let mut v212: u32; // stack - 0x10f8
  let mut v213: u32; // stack - 0x10f4 | w8
  let mut v214: u64; // stack - 0x10f0 | stack - 0x2390 | x8
  let mut v215: *mut i64; // stack - 0x10e8 | stack - 0x1110 | x8
  let mut v216: u64; // stack - 0x10e0
  let mut v217: u64; // stack - 0x1060
  let mut v218: u32; // stack - 0xef8
  let mut v219: [u8; 16]; // q0 | stack - 0x10f8 | stack - 0xef0
  let mut v220: i64; // stack - 0x1108 | stack - 0xee0 | x9
  let mut v221: u64; // stack - 0xed8
  let mut v222: u32; // stack - 0xcf0
  let mut v223: u64; // stack - 0xe8
  let mut v224: u8; // stack - 0xe0
  let mut v225: u64; // q0 | stack - 0x1258 | stack - 0xc8
  let mut v226: u64; // stack - 0x1250 | stack - 0xc0 | x8
  let mut v227: u8; // stack - 0xa8 | w8
  let mut v228: [u8; 16]; // q1 | stack - 0x10fc | stack - 0x1100 | stack - 0x1104 | stack - 0x1108 | stack - 0x1238 | stack - 0x90 | x8
  
  v217 = 0;
  v149 = 0;
  v100 = *a4;
  if *((v100 + 0x20) as *mut u32) != 0 { // branch-flip
    v73 = 0;
    v87 = 0;
    v52 = (v100 + 0x28) as *mut u64;
    loop {
      v74 = &mut v52[2];
      v73 |= *v52 as u32;
      v87 = v52[1] + v87;
      v52 = v74;
      if !(v74 != (v100 + 0x28 + *((v100 + 0x20) as *mut u32) as u64 * 0x10) as *mut u64) {
        break;
      }
    }
  }
  else {
    v87 = 0;
    v73 = 0;
  }
  v58 = a4[0x23];
  v1 = v58 + 0x28;
  if *((v58 + 0x20) as *mut u32) != 0 { // branch-flip
    v86 = 0;
    v95 = 0;
    v52 = (v58 + 0x28) as *mut u64;
    loop {
      v74 = &mut v52[2];
      v86 |= *v52 as u32;
      v95 = v52[1] + v95;
      v52 = v74;
      if !(v74 != (v1 + *((v58 + 0x20) as *mut u32) as u64 * 0x10) as *mut u64) {
        break;
      }
    }
    v51 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5);
    v90 = *((v51 + 0x10) as *mut u32);
    if v90 == 0 {
      /* kuna: unstructured goto to label_105da713c */ panic!("kuna: unstructured goto to label_105da713c");
    }
// label_105da70bc:
    v99 = 0;
    v97 = 0;
    v52 = (v51 + 0x18) as *mut u64;
    loop {
      v74 = &mut v52[2];
      v99 |= *v52 as u32;
      v97 = v52[1] + v97;
      v52 = v74;
      if !(v74 != &mut ((v51 + 0x18) as *mut u64)[v90 as u64 * 2]) {
        break;
      }
    }
    v52 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5 as i64 + 0x118) as *mut u64;
    v90 = *(&mut v52[2] as *mut u32);
    if v90 == 0 {
      /* kuna: unstructured goto to label_105da7154 */ panic!("kuna: unstructured goto to label_105da7154");
    }
// label_105da70f0:
    v66 = 0;
    v51 = 0;
    v74 = &mut v52[3];
    loop {
      v75 = &mut v74[2];
      v66 |= *v74 as u32;
      v51 = v74[1] + v51;
      v74 = v75;
      if !(v75 != &mut (&mut v52[3])[v90 as u64 * 2]) {
        break;
      }
    }
    if (v73 | v86) & 1 != 0 {
      /* kuna: unstructured goto to label_105da7170 */ panic!("kuna: unstructured goto to label_105da7170");
    }
// label_105da7168:
    if v95 == v87 {
      /* kuna: unstructured goto to label_105da7170 */ panic!("kuna: unstructured goto to label_105da7170");
    }
// label_105da718c:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
    if v52 == core::ptr::null_mut__ {
// label_105da9270:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
      /* kuna: unstructured goto to label_105da927c */ panic!("kuna: unstructured goto to label_105da927c");
    }
    *v52 = 0;
    v52[2] = 0;
    v52[5] = 0;
    v52[0xb] = 0;
    v52[0xc] = 8;
    v52[0xd] = 0;
    *(&mut v52[0xf] as *mut u8) = 2;
    *(&mut v52[0x18] as *mut u8) = 2;
    *(&mut v52[0x1e] as *mut u8) = 2;
    v52[0x1f] = 0;
    v52[0x20] = 0;
    *(&mut v52[0x21] as *mut u8) = 0;
    v27 = *((*a1 as i64 + 8) as *mut u8);
    v13._0_16_ = *((*a1 as i64 + 9) as *mut [u8; 16]);
    v139 = SUB167(v13._0_16_,8);
    v29 = SUB168(v13._0_16_,0);
    v141 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
    v140 = *(&mut a1[1][8] as *mut u64) as u8;
    v72 = 0x4;
    v81 = v28;
    v67 = *(*a1 as *mut u64);
// label_105da7200:
    *v81 = v72;
    if v27 != 0x2 {
      *((a0 as i64 + 0x11) as *mut i64) = v29;
      *((a0 as i64 + 0x19) as *mut u64) = CONCAT17(v140,v139);
      *(&mut a0[2] as *mut u8) = v27;
      a0[4] = CONCAT71(v141,v140);
      a0[5] = v52 as i64;
      *(&mut a0[6] as *mut u8) = v28[0];
      *a0 = -1;
      a0[1] = v67;
      return;
    }
  }
  else {
    v95 = 0;
    v86 = 0;
    v51 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5);
    v90 = *((v51 + 0x10) as *mut u32);
    if v90 != 0 {
      /* kuna: unstructured goto to label_105da70bc */ panic!("kuna: unstructured goto to label_105da70bc");
    }
// label_105da713c:
    v97 = 0;
    v99 = 0;
    v52 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5 as i64 + 0x118) as *mut u64;
    v90 = *(&mut v52[2] as *mut u32);
    if v90 != 0 {
      /* kuna: unstructured goto to label_105da70f0 */ panic!("kuna: unstructured goto to label_105da70f0");
    }
// label_105da7154:
    v51 = 0;
    v66 = 0;
    if (v73 | v86) & 1 == 0 {
      /* kuna: unstructured goto to label_105da7168 */ panic!("kuna: unstructured goto to label_105da7168");
    }
// label_105da7170:
    v67 = (v99 | v66) as u64;
    v72 = 0x2;
    v81 = &mut v27;
    if (v99 | v66) & 1 == 0 {
      if v51 != v97 {
        /* kuna: unstructured goto to label_105da718c */ panic!("kuna: unstructured goto to label_105da718c");
      }
      /* kuna: unstructured goto to label_105da7200 */ panic!("kuna: unstructured goto to label_105da7200");
    }
    v27 = 0x2;
  }
  v91 = &mut a4[1];
  v87 = *v91;
  v96 = a4[4] as *mut i64;
  if v87 != 0 { // branch-flip
    if v96 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105da927c */ panic!("kuna: unstructured goto to label_105da927c");
    }
    v29 = 0;
    v59 = v91;
  }
  else {
    v29 = 1;
    if v96 == core::ptr::null_mut__ {
      v29 = 2;
    }
    v59 = v96;
  }
  v143 &= 0xffffffff00000000;
  v142 = ((a4 as u64) >> 0x38) as u8;
  v141 = SUB87(a4,0);
  v140 = ((v59 as u64) >> 0x38) as u8;
  v139 = SUB87(v59,0);
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(&mut v29);
  memcpy(v30,&mut v29,0x220);
  v59 = *((a5 as i64 + 0x20) as *mut *mut i64);
  v115 = a4; // branch-flip
  if *((a5 as i64 + 8) as *mut i64) != 0 {
    if v59 != core::ptr::null_mut__ {
// label_105da927c:
      v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68); // return-dupe
      v54 = SUB168(v13._0_16_,8);
      v84 = SUB168(v13._0_16_,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v84,v54,0x109930a28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v29 = 0;
    v59 = (a5 as i64 + 8) as *mut i64;
  }
  else {
    v29 = 1;
    if v59 == core::ptr::null_mut__ {
      v29 = 2;
    }
  }
  v2 = &mut a4[0x23];
  v143 &= 0xffffffff00000000;
  v142 = ((a5 as u64) >> 0x38) as u8;
  v141 = SUB87(a5,0);
  v140 = ((v59 as u64) >> 0x38) as u8;
  v139 = SUB87(v59,0);
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v29);
  memcpy(v28,&mut v29,0x220);
  v42 = 0;
  v117 = 8;
  v119 = 0;
  v118 = 0;
  v122 = 0;
  v120 = 1;
  v121 = 0;
  v205 = 0;
  v27 = b'\0';
  v207 = 0;
  v206 = 8;
  v209 = 0;
  v32 = 0;
  v208 = core::ptr::null_mut__;
  v214 = 0;
  v211 = 0;
  v210 = 1;
  v213 = 0;
  v212 = 0;
  v116 = a5;
  __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v31,&mut v32);
  v143 = *(*a1 as *mut u64);
  v144 = *((*a1 as i64 + 8) as *mut u64);
  v145._0_16_ = a1[1];
  v29 = CONCAT71(v205,v27);
  v13[8] = v206;
  v13._0_8_ = v29;
  v13._9_7_ = v207;
  v140 = (v207 >> 0x30) as u8;
  v139 = SUB167(v13._0_16_,8);
  v142 = ((v208 as u64) >> 0x38) as u8;
  v141 = SUB87(v208,0);
  v45 = 0;
  if a4[0x5d] != 0 {
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v27,&mut a4[0x5d]);
    v45 = CONCAT71(v205,v27);
    v35._1_7_ = v207;
    v35[0] = v206;
    v228._4_4_ = v209;
    v228._0_4_ = v32;
    v228._12_4_ = v211;
    v228._8_4_ = v210;
    v35._8_8_ = v208 as u64;
  }
  v33 = 0;
  v123 = 8;
  v129 = v144;
  v130 = v145._0_8_;
  v131 = v145._8_8_;
  v132 = v31;
  v133 = v146;
  v134 = v147;
  v124 = 0;
  v135 = v148;
  v126 = CONCAT17(v140,v139);
  v127 = CONCAT17(v142,v141);
  v125 = v29;
  v128 = v143;
  v138._0_16_ = v228._0_16_;
  v136 = v35._0_8_;
  v137 = v35._8_8_;
  v208 = (*a3 + 0x10) as *mut i64;
  v220 = a2 + 0x10;
  v209 = ((v220 as u64) >> 0x20) as u32;
  v32 = v220 as u32;
  v222 = 0;
  v223 = 0;
  v205 = 0;
  v27 = b'\0';
  v224 = 0;
  v219._0_16_ = ZEXT816(0);
  v214 = 0;
  v213 = 0;
  v212 = 0;
  v216 = 0;
  v210 = 1;
  v221 = 0;
  v218 = 1;
  v215 = v208;
  __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceB1k_(&mut v27);
  memcpy(&mut v29,&mut v27,0x1048);
  v48 = a4[0x24] != 0;
  v59 = a4[0x27] as *mut i64;
  if v48 {
    v59 = &mut a4[0x24];
  }
  v49 = a4[0x27] as *mut i64 == core::ptr::null_mut__;
  v72 = 0x1;
  if v49 {
    v72 = 0x2;
  }
  if a4[0x24] != 0 {
    v72 = b'\0';
  }
  v5 = v96;
  if v87 != 0 {
    v5 = v91;
  }
  v4 = 0x1;
  if v96 == core::ptr::null_mut__ {
    v4 = 0x2;
  }
  v152 = 0x2 as *mut i64;
  v6 = *(&mut a4[0x62] as *mut u8);
  v3 = (a4 as i64 + 0x311) as *mut [u8; 16];
  v7 = *((a5 as i64 + 0x310) as *mut u8);
  v51 = *(*a1 as *mut i64);
  v76 = (*a1 as i64 + 9) as *mut [u8; 16];
  v8 = *((*a1 as i64 + 8) as *mut u8);
  v73 = v8 as u32;
  v67 = *(*v76 as *mut [u8; 7]) as u64;
  v91 = *(a1[1] as *mut *mut i64);
  v95 = *(&mut a1[1][8] as *mut i64);
  v60 = *((*a1 as i64 + 8) as *mut u64);
  if v87 != 0 {
    v4 = b'\0';
  }
  loop {
    v54 = v150 as u64;
    if v151 < v54 {
      loop {
        v84 = v151;
        if v54 <= v151 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v84,v54,0x109930a28);
        }
        v69 = v36[v151 * 6 + 2] as *mut i64;
        v84 = v36[v151 * 6 + 3];
        v90 = v69 as u32; // branch-flip
        if v46[v151 * 0x30] != b'\0' {
          v52 = v36[v151 * 6 + 4] as *mut u64;
          v78 = v52[9];
          if (v52[0xc] as u64) <= 1 {
            v78 = v52[0xc];
          }
          v97 = v52[1];
          if v78 != 0 {
            v97 = 0;
          }
          v80 = v36[v151 * 6];
          v93 = v36[v151 * 6 + 1];
          v88 = (v80 as u32 | (v78 == 0) as u32 & *v52 as u32) as u64;
          v78 = v97 + v93;
          v85 = v69;
          v89 = v84;
        }
        else {
          v52 = v36[v151 * 6 + 4] as *mut u64;
          v78 = v52[9];
          if (v52[0xc] as u64) <= 1 {
            v78 = v52[0xc];
          }
          v97 = v52[1];
          if v78 != 0 {
            v97 = 0;
          }
          v80 = v36[v151 * 6];
          v93 = v36[v151 * 6 + 1];
          v85 = ((v90 | (v78 == 0) as u32 & *v52 as u32) as u64) as *mut i64;
          v89 = v97 + v84;
          v88 = v80;
          v78 = v93;
        }
        v151 += 1;
        if v54 <= v151 {
          v150 = 0;
          v151 = 0;
          __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceB1k_(&mut v29);
        }
        v55 = v93;
        v82 = v69;
        v83 = v84;
        if v152 != 0x2 as *mut i64 { // branch-flip
          v61 = v156;
          if v154 != v69 { // branch-flip
// label_105da77c0:
            v109 = v152;
            v68 = v154;
            v114 = v153;
            v111 = v155;
            v113 = v157;
            v54 = v158;
            v77 = v159;
            v24 = v89;
            v25 = v88;
            v26 = v78;
            if v152 != v154 {
              /* kuna: unstructured goto to label_105da78c8 */ panic!("kuna: unstructured goto to label_105da78c8");
            }
            v109 = v152;
            v68 = v152;
            v114 = v153;
            v111 = v155;
            v113 = v157;
            if (v152 as u32 | (v153 == v155) as u32) & 1 == 0 {
              /* kuna: unstructured goto to label_105da78c8 */ panic!("kuna: unstructured goto to label_105da78c8");
            }
            if v156 != v158 {
              /* kuna: unstructured goto to label_105da78c8 */ panic!("kuna: unstructured goto to label_105da78c8");
            }
            if v156 & 1 != 0 {
              /* kuna: unstructured goto to label_105da76c0 */ panic!("kuna: unstructured goto to label_105da76c0");
            }
            v50 = v157 != v159;
            v61 = v80;
            v152 = v69;
            v153 = v84;
            v154 = v85;
            v155 = v89;
            v156 = v80;
            v157 = v93;
            v158 = v88;
            v159 = v78;
            if v50 {
              /* kuna: unstructured goto to label_105da78e8 */ panic!("kuna: unstructured goto to label_105da78e8");
            }
          }
          else {
            if v155 == v84 {
              v90 = 1;
            }
            if (v90 != 1 || v158 != v80 || ((v80 == 0 && (v159 != v93)))) {
              /* kuna: unstructured goto to label_105da77c0 */ panic!("kuna: unstructured goto to label_105da77c0");
            }
            v83 = v153;
            v82 = v152;
            v55 = v157;
          }
        }
        else {
// label_105da76c0:
          v61 = v80;
          v152 = v69;
          v153 = v84;
          v156 = v80;
          v157 = v93;
        }
        v54 = v150 as u64;
        v154 = v85;
        v155 = v89;
        v158 = v88;
        v159 = v78;
        if !(v151 < v54) {
          break;
        }
      }
      if v82 != v85 {
        /* kuna: unstructured goto to label_105da788c */ panic!("kuna: unstructured goto to label_105da788c");
      }
// label_105da769c:
      v152 = 0x2 as *mut i64;
      v69 = v152;
      v84 = v153;
      v109 = v82;
      v68 = v82;
      v114 = v83;
      v111 = v89;
      v113 = v55;
      v54 = v88;
      v77 = v78;
      v85 = v154;
      v24 = v155;
      v80 = v156;
      v25 = v158;
      v93 = v157;
      v26 = v159;
      if v83 != v89 && v82 == core::ptr::null_mut__ || v61 != v88 {
        /* kuna: unstructured goto to label_105da78c8 */ panic!("kuna: unstructured goto to label_105da78c8");
      }
      if v61 != 0 {
// label_105da8f80:
        v152 = 0x2 as *mut i64;
        v205 = ((v42 as u64) >> 8) as [u8; 7];
        v27 = v42 as u8;
        v207 = ((v117 as u64) >> 8) as [u8; 7];
        v206 = v117 as u8;
        v209 = ((v119 as u64) >> 0x20) as u32;
        v32 = v119 as u32;
        v208 = v118 as *mut i64;
        v213 = ((v121 as u64) >> 0x20) as u32;
        v212 = v121 as u32;
        v211 = ((v120 as u64) >> 0x20) as u32;
        v210 = v120 as u32;
        v214 = v122;
        __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v31,&mut v32);
        v143 = *(*a1 as *mut u64);
        v144 = *((*a1 as i64 + 8) as *mut i64);
        v145._0_16_ = a1[1];
        v29 = CONCAT71(v205,v27);
        v14[8] = v206;
        v14._0_8_ = v29;
        v14._9_7_ = v207;
        v140 = (v207 >> 0x30) as u8;
        v139 = SUB167(v14._0_16_,8);
        v142 = ((v208 as u64) >> 0x38) as u8;
        v141 = SUB87(v208,0);
        if v125 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126,v125 * 0x38,8);
        }
        (**((v132 + 0x20) as *mut *mut *const ()))(v135,v133,v134);
        a0[0xc] = v147;
        a0[0xd] = v148;
        a0[0xe] = v45;
        a0[0xf] = v136;
        a0[0x10] = v137;
        a0[0x11] = v138._0_8_;
        a0[0x12] = v138._8_8_;
        a0[4] = CONCAT17(v140,v139);
        a0[5] = CONCAT17(v142,v141);
        a0[6] = v143;
        a0[7] = v144;
        a0[8] = v145._0_8_;
        a0[9] = v145._8_8_;
        a0[10] = v31;
        a0[0xb] = v146;
        *a0 = v33;
        a0[1] = v123;
        a0[2] = v124;
        a0[3] = v29;
        return;
      }
      if v55 == v78 {
        /* kuna: unstructured goto to label_105da8f80 */ panic!("kuna: unstructured goto to label_105da8f80");
      }
// label_105da78e8:
      if v113 <= v77 {
        v57 = 0;
        /* kuna: unstructured goto to label_105da7904 */ panic!("kuna: unstructured goto to label_105da7904");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
      if v52 != core::ptr::null_mut__ {
        *v52 = 0;
        v52[2] = 0;
        v52[5] = 0;
        v52[0xb] = 0;
        v52[0xc] = 8;
        v52[0xd] = 0;
        *(&mut v52[0xf] as *mut u8) = 2;
        *(&mut v52[0x18] as *mut u8) = 2;
        *(&mut v52[0x1e] as *mut u8) = 2;
        v52[0x1f] = 0;
        v52[0x20] = 0;
        *(&mut v52[0x21] as *mut u8) = 0;
        *((a0 as i64 + 0x11) as *mut [u8; 16]) = *v76;
        v100 = *(&mut a1[1][8] as *mut i64);
        *(&mut a0[2] as *mut u8) = v8;
        a0[4] = v100;
        a0[5] = v52 as i64;
        *(&mut a0[6] as *mut u8) = 4;
// label_105da90e8:
        a0[1] = v51;
// label_105da90f4:
        *a0 = -1;
// label_105da90f8:
        if v124 != 0 {
          v52 = (v123 + 0x28) as *mut u64;
          v100 = v124;
          loop {
            if v52[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v52,v52[-1] << 6,8);
            }
            v52 = &mut v52[7];
            v100 -= 1;
            if !(v100 != 0) {
              break;
            }
          }
        }
        if v33 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v123,v33 * 0x38,8);
        }
        if v125 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126,v125 * 0x38,8);
        }
        (**((v132 + 0x20) as *mut *mut *const ()))(v135,v133,v134);
        if v45 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v45);
        }
        if v42 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v42 * 0x38,8);
        }
        if v119 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v120,v119,1);
          return;
        }
        return;
      }
      /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
    }
    if v152 == 0x2 as *mut i64 {
      /* kuna: unstructured goto to label_105da8f80 */ panic!("kuna: unstructured goto to label_105da8f80");
    }
    v55 = v157;
    v61 = v156;
    v82 = v152;
    v78 = v159;
    v89 = v155;
    v83 = v153;
    v88 = v158;
    v85 = v154;
    if v152 == v154 {
      /* kuna: unstructured goto to label_105da769c */ panic!("kuna: unstructured goto to label_105da769c");
    }
// label_105da788c:
    v152 = 0x2 as *mut i64;
    v69 = v152;
    v84 = v153;
    v109 = v82;
    v68 = v85;
    v114 = v83;
    v111 = v89;
    v113 = v55;
    v54 = v88;
    v77 = v78;
    v85 = v154;
    v24 = v155;
    v80 = v156;
    v25 = v158;
    v93 = v157;
    v26 = v159;
// label_105da78c8:
    v159 = v26;
    v157 = v93;
    v158 = v25;
    v156 = v80;
    v155 = v24;
    v154 = v85;
    v153 = v84;
    v152 = v69;
    if v61 & 1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
      if v52 != core::ptr::null_mut__ {
        v100 = *(a1[1] as *mut i64);
        v87 = *(&mut a1[1][8] as *mut i64);
        *(&mut a0[1] as *mut [u8; 16]) = *a1;
        *v52 = 0;
        v52[2] = 0;
        v52[5] = 0;
        v52[0xb] = 0;
        v52[0xc] = 8;
        v52[0xd] = 0;
        *(&mut v52[0xf] as *mut u8) = 2;
        *(&mut v52[0x18] as *mut u8) = 2;
        *(&mut v52[0x1e] as *mut u8) = 2;
        v52[0x1f] = 0;
        v52[0x20] = 0;
        *(&mut v52[0x21] as *mut u8) = 0;
        a0[3] = v100;
        a0[4] = v87;
        a0[5] = v52 as i64;
        *(&mut a0[6] as *mut u8) = 4;
        /* kuna: unstructured goto to label_105da90f4 */ panic!("kuna: unstructured goto to label_105da90f4");
      }
      /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
    }
    if v54 & 1 == 0 {
      /* kuna: unstructured goto to label_105da78e8 */ panic!("kuna: unstructured goto to label_105da78e8");
    }
    v57 = 1;
// label_105da7904:
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansB7_(&mut v27,a3,v113,v57);
    v97 = CONCAT71(v205,v27);
    if v97 == -1 {
      v100 = *(&mut a1[1][8] as *mut i64);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
      if v52 != core::ptr::null_mut__ {
        *v52 = 0;
        v52[2] = 0;
        v52[5] = 0;
        v52[0xb] = 0;
        v52[0xc] = 8;
        v52[0xd] = 0;
        *(&mut v52[0xf] as *mut u8) = 2;
        *(&mut v52[0x18] as *mut u8) = 2;
        *(&mut v52[0x1e] as *mut u8) = 2;
        v52[0x1f] = 0;
        v52[0x20] = 0;
        *(&mut v52[0x21] as *mut u8) = 0;
        *((a0 as i64 + 0x11) as *mut u32) = *(*v76 as *mut u32);
        *((a0 as i64 + 0x14) as *mut u32) = *((*a1 as i64 + 0xc) as *mut u32);
        *(&mut a0[2] as *mut u8) = v8;
        a0[3] = v91 as i64;
        a0[4] = v100;
        a0[5] = v52 as i64;
        a0[6] = 4;
        /* kuna: unstructured goto to label_105da90e8 */ panic!("kuna: unstructured goto to label_105da90e8");
      }
      /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
    }
    v15 = CONCAT71(v207,v206) as *mut u64;
    v43 = 0;
    v160 = 8;
    v161 = 0;
    v44 = 0;
    v162 = 8;
    v163 = 0;
    v92 = 0;
    if v208 != core::ptr::null_mut__ {
      v105 = 0;
      v50 = 0;
      v17 = v208 as i64 * 8;
      v98 = v15;
      v106 = v113;
      loop {
        v54 = v98[6];
        if v54 == 2 {
          break;
        }
        v84 = *v98;
        v78 = v98[7];
        v164._0_16_ = *(&mut v98[1] as *mut [u8; 16]);
        v165._0_16_ = *(&mut v98[3] as *mut [u8; 16]);
        v166 = v98[5];
        if v50 {
// label_105da8e40:
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
          if v52 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
          }
          *v52 = 0;
          v52[2] = 0;
          v52[5] = 0;
          v52[0xb] = 0;
          v52[0xc] = 8;
          v52[0xd] = 0;
          *(&mut v52[0xf] as *mut u8) = 2;
          *(&mut v52[0x18] as *mut u8) = 2;
          *(&mut v52[0x1e] as *mut u8) = 2;
          v104 = v104 & 0xffffffffffffff00 | 4;
// label_105da8dfc:
          v54 = v60 >> 8;
          v52[0x1f] = 0;
          v52[0x20] = 0;
          v86 = v60 as u32 & 0xff;
          *(&mut v52[0x21] as *mut u8) = 0;
          v62 = v51;
          v85 = v91;
          v56 = v95;
// label_105da8e18:
          if v97 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v97 << 6,8);
          }
          if v86 == 2 {
            /* kuna: unstructured goto to label_105da75ec */ panic!("kuna: unstructured goto to label_105da75ec");
          }
// label_105da9218:
          a0[2] = v86 as u64 | v54 << 8;
          a0[3] = v85 as i64;
          a0[4] = v56;
          a0[5] = v52 as i64;
          a0[6] = v104;
          *a0 = -1;
          a0[1] = v62;
          if v44 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v162,v44 << 5,8);
          }
          if v43 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v160,v43 << 6,8);
          }
          /* kuna: unstructured goto to label_105da90f8 */ panic!("kuna: unstructured goto to label_105da90f8");
        }
        v50 = v54 != 0;
        if v54 != 0 { // branch-flip
          v167 = (v84 >> 8) as [u8; 7];
          v39 = v84 as u8;
          v54 = v98[2];
          v169 = (v98[1] >> 8) as [u8; 7];
          v168 = v98[1] as u8;
          v173 = (v54 >> 0x30) as u16;
          v172 = (v54 >> 0x28) as u8;
          v171 = (v54 >> 8) as i32;
          v170 = v54 as u8;
          v13._0_16_ = *(&mut v98[3] as *mut [u8; 16]);
          v180 = SUB162(v13._0_16_,0xe);
          v179 = SUB161(v13._0_16_,0xd);
          v178 = SUB164(v13._0_16_,9);
          v177 = SUB161(v13._0_16_,8);
          v176 = SUB162(v13._0_16_,6);
          v175 = SUB165(v13._0_16_,1);
          v174 = SUB161(v13._0_16_,0);
          if *((v100 + 0x20) as *mut u32) != 0 {
            v90 = 0;
            v62 = 0;
            v52 = (v100 + 0x28) as *mut u64;
            loop {
              v74 = &mut v52[2];
              v90 |= *v52 as u32;
              v62 = v52[1] + v62;
              v52 = v74;
              if !(v74 != (v100 + 0x28 + *((v100 + 0x20) as *mut u32) as u64 * 0x10) as *mut u64) {
                break;
              }
            }
            v86 = *((v58 + 0x20) as *mut u32);
            if v86 != 0 {
// label_105da7a4c:
              v99 = 0;
              v56 = 0;
              v52 = (v58 + 0x28) as *mut u64;
              loop {
                v74 = &mut v52[2];
                v99 |= *v52 as u32;
                v56 = v52[1] + v56;
                v52 = v74;
                if !(v74 != (v1 + v86 as u64 * 0x10) as *mut u64) {
                  break;
                }
              }
              if v90 & 1 == 0 {
                /* kuna: unstructured goto to label_105da7b70 */ panic!("kuna: unstructured goto to label_105da7b70");
              }
              if v99 & 1 == 0 {
                /* kuna: unstructured goto to label_105da7a80 */ panic!("kuna: unstructured goto to label_105da7a80");
              }
              /* kuna: unstructured goto to label_105da7d1c */ panic!("kuna: unstructured goto to label_105da7d1c");
            }
            if v90 & 1 != 0 { // branch-flip
              v56 = 0;
// label_105da7a80:
              __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansB7_(&mut v27,a4,v56,1);
              v62 = CONCAT71(v205,v27);
              if v62 == -1 {
                /* kuna: unstructured goto to label_105da8e40 */ panic!("kuna: unstructured goto to label_105da8e40");
              }
              v69 = CONCAT71(v207,v206) as *mut i64;
              if (v208 != 0x1 as *mut i64 || (*(&mut v69[6] as *mut u32) & 1 == 0)) {
// label_105da8e24:
                if v62 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v62 << 6,8);
                }
                /* kuna: unstructured goto to label_105da8e40 */ panic!("kuna: unstructured goto to label_105da8e40");
              }
              v56 = v69[2];
              v63 = v69[3];
              v181 = ((*v69 as u64) >> 8) as [u8; 7];
              v40 = *v69 as u8;
              v183 = ((v69[1] as u64) >> 8) as [u8; 7];
              v182 = v69[1] as u8;
              v187 = (v56 >> 0x30) as u16;
              v186 = (v56 >> 0x28) as u8;
              v185 = (v56 >> 8) as i32;
              v184 = v56 as u8;
              v190 = (v63 >> 0x30) as u16;
              v189 = (v63 >> 8) as [u8; 5];
              v188 = v63 as u8;
              v13._0_16_ = *(&mut v69[4] as *mut [u8; 16]);
              v195 = SUB161(v13._0_16_,8);
              v194 = SUB162(v13._0_16_,6);
              v193 = SUB161(v13._0_16_,5);
              v192 = SUB164(v13._0_16_,1);
              v191 = SUB161(v13._0_16_,0);
            }
            else {
// label_105da7b70:
              if v62 == 0 {
                /* kuna: unstructured goto to label_105da7d1c */ panic!("kuna: unstructured goto to label_105da7d1c");
              }
              __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansB7_(&mut v27,a4,v62 + -1,0,1);
              v62 = CONCAT71(v205,v27);
              if v62 == -1 {
                /* kuna: unstructured goto to label_105da8e40 */ panic!("kuna: unstructured goto to label_105da8e40");
              }
              v69 = CONCAT71(v207,v206) as *mut i64;
              if (((v208 != 0x1 as *mut i64 || (*(&mut v69[6] as *mut u32) & 1 != 0)) || (v69[7] != 1)) || (v56 = *v69 + 1, *v69 == -1)) {
                /* kuna: unstructured goto to label_105da8e24 */ panic!("kuna: unstructured goto to label_105da8e24");
              }
              v41 = v69[1];
              v196 = v69[2];
              v197 = v69[3];
              v198 = v69[4];
              v63 = v69[5];
              v200 = *(*(&mut v69[2] as *mut [u8; 16]) as *mut u64);
              v38._8_8_ = v69[1];
              v38._0_8_ = v56;
              v201 = v69[3];
              v202 = *(*(&mut v69[4] as *mut [u8; 12]) as *mut u64);
              v204 = ((v69[5] as u64) >> 0x20) as u32;
              v203 = v69[5] as u32;
              if !(v96 == core::ptr::null_mut__ || v87 == 0) {
                /* kuna: unstructured goto to label_105da927c */ panic!("kuna: unstructured goto to label_105da927c");
              }
              v32 = 0;
              v205 = 0;
              v207 = ((v5 as u64) >> 8) as [u8; 7];
              v206 = v5 as u8;
              v35._8_8_ = v69[1];
              v35._0_8_ = v56;
              v12._12_4_ = v204;
              v12._0_12_ = *(&mut v69[4] as *mut [u8; 12]);
              v27 = v4;
              v208 = a4;
              v228._0_16_ = *(&mut v69[2] as *mut [u8; 16]);
              __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeB7_(&mut v34,a4,&mut v27,v35);
              if (v227 != 0x2 && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(&mut v37,&mut v27,v38), CONCAT44(v199,v37) != 2)) {
                v195 = 0x2;
              }
              else {
                v181 = (v56 >> 8) as [u8; 7];
                v40 = v56 as u8;
                v187 = ((v196 as u64) >> 0x30) as u16;
                v186 = ((v196 as u64) >> 0x28) as u8;
                v185 = ((v196 as u64) >> 8) as i32;
                v184 = v196 as u8;
                v183 = (v41 >> 8) as [u8; 7];
                v182 = v41 as u8;
                v190 = ((v197 as u64) >> 0x30) as u16;
                v189 = ((v197 as u64) >> 8) as [u8; 5];
                v188 = v197 as u8;
                v194 = ((v198 as u64) >> 0x30) as u16;
                v193 = ((v198 as u64) >> 0x28) as u8;
                v192 = ((v198 as u64) >> 8) as i32;
                v191 = v198 as u8;
                v195 = v63 as u8;
              }
            }
            if v62 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v62 << 6,8);
            }
            if ((v195 == 0x2 || (CONCAT71(v183,v182) != CONCAT71(v169,v168))) || (v184 != v170)) {
              /* kuna: unstructured goto to label_105da7d1c */ panic!("kuna: unstructured goto to label_105da7d1c");
            }
            if v184 & 1 == 0 {
              if (CONCAT17(v188,CONCAT25(v187,CONCAT14(v186,v185))) == CONCAT17(v174,CONCAT25(v173,CONCAT14(v172,v171))) && CONCAT17(v191,CONCAT25(v190,v189)) == CONCAT17(v177,CONCAT25(v176,v175))) && v192 == v178 {
                /* kuna: unstructured goto to label_105da8d24 */ panic!("kuna: unstructured goto to label_105da8d24");
              }
              /* kuna: unstructured goto to label_105da7d1c */ panic!("kuna: unstructured goto to label_105da7d1c");
            }
            if CONCAT17(v191,CONCAT25(v190,v189)) != CONCAT17(v177,CONCAT25(v176,v175)) || CONCAT17(v188,CONCAT25(v187,CONCAT14(v186,v185))) != CONCAT17(v174,CONCAT25(v173,CONCAT14(v172,v171))) {
              /* kuna: unstructured goto to label_105da7d1c */ panic!("kuna: unstructured goto to label_105da7d1c");
            }
// label_105da8d24:
            v54 = CONCAT71(v181,v40);
            v13._0_16_ = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtB6_7storage16StorageAllocatorEB6_(&mut v39,a5);
            if (SUB168(v13._0_16_,0) == 2 || (SUB164(v13._0_16_,0) & (v54 != SUB168(v13._0_16_,8)) as u32 != 0)) {
              /* kuna: unstructured goto to label_105da8e40 */ panic!("kuna: unstructured goto to label_105da8e40");
            }
// label_105da7d38:
            v78 = v54 - v84;
            if v54 < v84 {
              /* kuna: unstructured goto to label_105da8e40 */ panic!("kuna: unstructured goto to label_105da8e40");
            }
            /* kuna: unstructured goto to label_105da7d5c */ panic!("kuna: unstructured goto to label_105da7d5c");
          }
          v86 = *((v58 + 0x20) as *mut u32);
          if v86 != 0 {
            v62 = 0;
            v90 = 0;
            /* kuna: unstructured goto to label_105da7a4c */ panic!("kuna: unstructured goto to label_105da7a4c");
          }
// label_105da7d1c:
          v13._0_16_ = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtB6_7storage16StorageAllocatorEB6_(&mut v39,a5);
          v54 = SUB168(v13._0_16_,8);
          if SUB168(v13._0_16_,0) != 0 {
            if SUB168(v13._0_16_,0) == 2 {
              /* kuna: unstructured goto to label_105da8e40 */ panic!("kuna: unstructured goto to label_105da8e40");
            }
            /* kuna: unstructured goto to label_105da7d38 */ panic!("kuna: unstructured goto to label_105da7d38");
          }
          v69 = 0x1 as *mut i64;
          v78 = v79;
        }
        else {
// label_105da7d5c:
          v69 = core::ptr::null_mut__;
          if !v84 < v78 {
// label_105da7584:
            __RNCINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB8_7storage16StorageAllocatorB1p_E0B8_(&mut v27,a1);
            v86 = v206 as u32;
            v54 = v207 as u64;
            v62 = CONCAT71(v205,v27);
            v56 = CONCAT44(v209,v32);
            v52 = CONCAT44(v211,v210) as *mut u64;
            v104 = CONCAT44(v213,v212);
            v85 = v208;
            /* kuna: unstructured goto to label_105da8e18 */ panic!("kuna: unstructured goto to label_105da8e18");
          }
        }
        if v69 != core::ptr::null_mut__ || v78 != 0 {
          loop {
            v181 = (v84 >> 8) as [u8; 7];
            v19 = v181;
            v40 = v84 as u8;
            v18 = v40;
            v187 = SUB162(v164._0_16_,0xe);
            v186 = SUB161(v164._0_16_,0xd);
            v185 = SUB164(v164._0_16_,9);
            v184 = SUB161(v164._0_16_,8);
            v183 = SUB167(v164._0_16_,1);
            v182 = SUB161(v164._0_16_,0);
            v194 = SUB162(v165._0_16_,0xe);
            v193 = SUB161(v165._0_16_,0xd);
            v192 = SUB164(v165._0_16_,9);
            v191 = SUB161(v165._0_16_,8);
            v190 = SUB162(v165._0_16_,6);
            v189 = SUB165(v165._0_16_,1);
            v188 = SUB161(v165._0_16_,0);
            __RNvMs0_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20DirectFragmentCursorNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12extent_at_idB7_(&mut v27,v30,&mut v40);
            v22 = v207;
            v9 = v206;
            v16 = 0;
            v206 = v59 as u8;
            v21 = v206;
            v207 = ((v59 as u64) >> 8) as [u8; 7];
            v23 = v207;
            v206 = v9;
            v207 = v22;
            if CONCAT71(v205,v27) != 1 {
// label_105da7e40:
              v187 = SUB162(v164._0_16_,0xe);
              v186 = SUB161(v164._0_16_,0xd);
              v185 = SUB164(v164._0_16_,9);
              v184 = SUB161(v164._0_16_,8);
              v183 = SUB167(v164._0_16_,1);
              v182 = SUB161(v164._0_16_,0);
              v194 = SUB162(v165._0_16_,0xe);
              v193 = SUB161(v165._0_16_,0xd);
              v192 = SUB164(v165._0_16_,9);
              v191 = SUB161(v165._0_16_,8);
              v190 = SUB162(v165._0_16_,6);
              v189 = SUB165(v165._0_16_,1);
              v188 = SUB161(v165._0_16_,0);
              v40 = v18;
              v181 = v19;
              __RNvMs0_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20DirectFragmentCursorNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE12extent_at_idB7_(&mut v27,v28,&mut v40);
              if CONCAT71(v205,v27) == 1 {
                v110 = v208;
                v112 = CONCAT71(v207,v206);
                v108 = CONCAT44(v209,v32);
                v62 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5 as i64 + 0x118);
                if *((v62 + 0x10) as *mut u32) != 0 { // branch-flip
                  v90 = 0;
                  v54 = 0;
                  v52 = (v62 + 0x18) as *mut u64;
                  loop {
                    v74 = &mut v52[2];
                    v90 |= *v52 as u32;
                    v54 = v52[1] + v54;
                    v52 = v74;
                    if !(v74 != &mut ((v62 + 0x18) as *mut u64)[*((v62 + 0x10) as *mut u32) as u64 * 2]) {
                      break;
                    }
                  }
                  if v90 & 1 == 0 {
                    /* kuna: unstructured goto to label_105da7ee4 */ panic!("kuna: unstructured goto to label_105da7ee4");
                  }
                  if v110 == core::ptr::null_mut__ && v108 == 0 {
                    /* kuna: unstructured goto to label_105da8db4 */ panic!("kuna: unstructured goto to label_105da8db4");
                  }
// label_105da7f1c:
                  v47 = v110 < v69;
                  if v110 == v69 {
                    v47 = v110 == core::ptr::null_mut__ && v108 < v78;
                  }
                  if !v47 {
                    v110 = v69;
                    v108 = v78;
                  }
                  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22visible_fragment_spansB7_(&mut v27,a5 as i64 + 0x118,v112,v110,v108);
                  v107 = CONCAT71(v205,v27);
                  if v107 != -1 {
                    v85 = v208;
                    v53 = CONCAT71(v207,v206) as *mut [u8; 16];
                    v62 = (v208 as i64) << 6;
                    v54 = 0;
                    v82 = core::ptr::null_mut__;
                    if v208 != core::ptr::null_mut__ {
                      v70 = &mut v53[3][8] as *mut u64;
                      v56 = v62;
                      loop {
                        loop {
                          if v82 == 0x1 as *mut i64 {
                            /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                          }
                          if *(&mut v70[-1] as *mut u32) & 1 != 0 {
                            break;
                          }
                          v71 = &mut v70[8];
                          v47 = CARRY8(*v70,v54);
                          v54 = *v70 + v54;
                          if v47 {
                            /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                          }
                          v82 = core::ptr::null_mut__;
                          v56 -= 0x40;
                          v70 = v71;
                          if v56 == 0 {
                            /* kuna: unstructured goto to label_105da7fd0 */ panic!("kuna: unstructured goto to label_105da7fd0");
                          }
                        }
                        v82 = 0x1 as *mut i64;
                        v70 = &mut v70[8];
                        v56 -= 0x40;
                        if !(v56 != 0) {
                          break;
                        }
                      }
                    }
// label_105da7fd0:
                    if (v82 == v110 && ((v110 != core::ptr::null_mut__ || (v54 == v108)))) {
                      if (a6 != 0 && (v208 != core::ptr::null_mut__)) {
                        if v6 & 1 != 0 { // branch-flip
                          if v7 & 1 != 0 { // branch-flip
                            v65 = v53;
                            loop {
                              v200 = *(v65[1] as *mut u64);
                              v201 = *(&mut v65[1][8] as *mut i64);
                              v202 = *(v65[2] as *mut u64);
                              v57 = *(&mut v65[2][8] as *mut u64);
                              v204 = ((v57 as u64) >> 0x20) as u32;
                              v203 = v57 as u32;
                              v20 = v203;
                              v38._0_16_ = *v65;
                              v203._0_1_ = v57 as u8;
                              v203 = v20;
                              if v203 as u8 == 0x1 {
                                v171 = *((a4 as i64 + 0x321) as *mut i32);
                                v56 = *(*v3 as *mut i64);
                                v63 = *((a4 as i64 + 0x319) as *mut i64);
                                v168 = (v56 >> 0x38) as u8;
                                v167 = v56 as [u8; 7];
                                v170 = (v63 >> 0x38) as u8;
                                v169 = v63 as [u8; 7];
                                v180 = *((a5 as i64 + 0x321) as *mut i32) as u16;
                                v13._0_16_ = *((a5 as i64 + 0x311) as *mut [u8; 16]);
                                v179 = SUB161(v13._0_16_,0xf);
                                v178 = SUB164(v13._0_16_,0xb);
                                v177 = SUB161(v13._0_16_,10);
                                v176 = SUB162(v13._0_16_,8);
                                v175 = SUB165(v13._0_16_,3);
                                v174 = SUB161(v13._0_16_,2);
                                v173 = SUB162(v13._0_16_,0);
                                if (v56 != SUB168(v13._0_16_,0) || v63 != SUB168(v13._0_16_,8)) || v171 != *((a5 as i64 + 0x321) as *mut i32) {
                                  /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                                }
                              }
                              v65 = &mut v65[4];
                              v62 -= 0x40;
                              if !(v62 != 0) {
                                break;
                              }
                            }
                          }
                          else {
                            v65 = v53;
                            loop {
                              v200 = *(v65[1] as *mut u64);
                              v201 = *(&mut v65[1][8] as *mut i64);
                              v202 = *(v65[2] as *mut u64);
                              v54 = *(&mut v65[2][8] as *mut u64);
                              v204 = (v54 >> 0x20) as u32;
                              v203 = v54 as u32;
                              v64 = &mut v65[4];
                              v38._0_16_ = *v65;
                              if v54 & 1 != 0 {
                                /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                              }
                              v62 -= 0x40;
                              v65 = v64;
                              if !(v62 != 0) {
                                break;
                              }
                            }
                          }
                        }
                        else if v7 & 1 != 0 { // branch-flip
                          v65 = v53;
                          loop {
                            v200 = *(v65[1] as *mut u64);
                            v201 = *(&mut v65[1][8] as *mut i64);
                            v202 = *(v65[2] as *mut u64);
                            v54 = *(&mut v65[2][8] as *mut u64);
                            v204 = (v54 >> 0x20) as u32;
                            v203 = v54 as u32;
                            v64 = &mut v65[4];
                            v38._0_16_ = *v65;
                            if v54 & 1 != 0 {
                              /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                            }
                            v62 -= 0x40;
                            v65 = v64;
                            if !(v62 != 0) {
                              break;
                            }
                          }
                        }
                        else {
                          v65 = v53;
                          loop {
                            v200 = *(v65[1] as *mut u64);
                            v201 = *(&mut v65[1][8] as *mut i64);
                            v202 = *(v65[2] as *mut u64);
                            v57 = *(&mut v65[2][8] as *mut u64);
                            v204 = ((v57 as u64) >> 0x20) as u32;
                            v203 = v57 as u32;
                            v20 = v203;
                            v38._0_16_ = *v65;
                            v203._0_1_ = v57 as u8;
                            v47 = v203 as u8 == 0x1;
                            v203 = v20;
                            if v47 {
                              if !v49 && v48 {
                                v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
                                v54 = SUB168(v13._0_16_,8);
                                v84 = SUB168(v13._0_16_,0);
                                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v84,v54,0x109930a28);
                              }
                              v32 = 0;
                              v12._12_4_ = v204;
                              v12._0_12_ = *(v65[2] as *mut [u8; 12]);
                              v27 = v72;
                              v205 = v16;
                              v206 = v21;
                              v207 = v23;
                              v208 = v2;
                              v35._0_16_ = v38._0_16_;
                              v228._0_16_ = v65[1];
                              __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeB7_(&mut v34,&mut a4[0x23],&mut v27,v35);
                              if v227 == 0x2 {
                                /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                              }
                              __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(&mut v41,&mut v27,v38);
                              if v41 == 2 {
                                /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                              }
                            }
                            v65 = &mut v65[4];
                            v62 -= 0x40;
                            if !(v62 != 0) {
                              break;
                            }
                          }
                        }
                      }
                      v90 = 1;
                      /* kuna: unstructured goto to label_105da82ac */ panic!("kuna: unstructured goto to label_105da82ac");
                    }
// label_105da8da0:
                    if v107 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v107 << 6,8);
                    }
                  }
                }
                else {
                  v54 = 0;
// label_105da7ee4:
                  v80 = v54 - v112;
                  if v112 <= v54 {
                    if v110 != core::ptr::null_mut__ { // branch-flip
                      v110 = core::ptr::null_mut__;
                    }
                    else if v108 <= v80 {
                      v80 = v108;
                    }
                    v108 = v80;
                    if v108 != 0 {
                      /* kuna: unstructured goto to label_105da7f1c */ panic!("kuna: unstructured goto to label_105da7f1c");
                    }
                  }
                }
              }
// label_105da8db4:
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v52 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
              }
              *v52 = 0;
              v52[2] = 0;
              v52[5] = 0;
              v52[0xb] = 0;
              v52[0xc] = 8;
              v52[0xd] = 0;
              *(&mut v52[0xf] as *mut u8) = 2;
              *(&mut v52[0x18] as *mut u8) = 2;
              *(&mut v52[0x1e] as *mut u8) = 2;
              v104 = 4;
              /* kuna: unstructured goto to label_105da8dfc */ panic!("kuna: unstructured goto to label_105da8dfc");
            }
            v112 = CONCAT71(v22,v9);
            v54 = CONCAT44(v209,v32);
            v110 = v208;
            if *((v58 + 0x20) as *mut u32) == 0 {
              v108 = -v112;
              if v112 == 0 {
// label_105da7e2c:
                if v208 != core::ptr::null_mut__ {
                  v110 = core::ptr::null_mut__;
                  /* kuna: unstructured goto to label_105da7e38 */ panic!("kuna: unstructured goto to label_105da7e38");
                }
                if v54 <= v108 {
                  v108 = v54;
                }
                if v108 != 0 {
                  /* kuna: unstructured goto to label_105da80fc */ panic!("kuna: unstructured goto to label_105da80fc");
                }
              }
              /* kuna: unstructured goto to label_105da7e40 */ panic!("kuna: unstructured goto to label_105da7e40");
            }
            v90 = 0;
            v80 = 0;
            v52 = (v58 + 0x28) as *mut u64;
            loop {
              v74 = &mut v52[2];
              v90 |= *v52 as u32;
              v80 = v52[1] + v80;
              v52 = v74;
              if !(v74 != (v1 + *((v58 + 0x20) as *mut u32) as u64 * 0x10) as *mut u64) {
                break;
              }
            }
            v108 = v54;
            if v90 & 1 == 0 {
              v108 = v80 - v112;
              if v112 <= v80 {
                /* kuna: unstructured goto to label_105da7e2c */ panic!("kuna: unstructured goto to label_105da7e2c");
              }
              /* kuna: unstructured goto to label_105da7e40 */ panic!("kuna: unstructured goto to label_105da7e40");
            }
// label_105da7e38:
            if v110 == core::ptr::null_mut__ && v108 == 0 {
              /* kuna: unstructured goto to label_105da7e40 */ panic!("kuna: unstructured goto to label_105da7e40");
            }
// label_105da80fc:
            v47 = v110 < v69;
            if v110 == v69 {
              v47 = v110 == core::ptr::null_mut__ && v108 < v78;
            }
            if !v47 {
              v110 = v69;
              v108 = v78;
            }
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansB7_(&mut v27,&mut a4[0x23],v112,v110,v108);
            v107 = CONCAT71(v205,v27);
            if v107 == -1 {
              /* kuna: unstructured goto to label_105da8db4 */ panic!("kuna: unstructured goto to label_105da8db4");
            }
            v85 = v208;
            v53 = CONCAT71(v207,v206) as *mut [u8; 16];
            v62 = (v208 as i64) << 6;
            v54 = 0;
            v82 = core::ptr::null_mut__;
            if v208 != core::ptr::null_mut__ {
              v70 = &mut v53[3][8] as *mut u64;
              v56 = v62;
              loop {
                loop {
                  if v82 == 0x1 as *mut i64 {
                    /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                  }
                  if *(&mut v70[-1] as *mut u32) & 1 != 0 {
                    break;
                  }
                  v71 = &mut v70[8];
                  v47 = CARRY8(*v70,v54);
                  v54 = *v70 + v54;
                  if v47 {
                    /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                  }
                  v82 = core::ptr::null_mut__;
                  v56 -= 0x40;
                  v70 = v71;
                  if v56 == 0 {
                    /* kuna: unstructured goto to label_105da81b4 */ panic!("kuna: unstructured goto to label_105da81b4");
                  }
                }
                v82 = 0x1 as *mut i64;
                v70 = &mut v70[8];
                v56 -= 0x40;
                if !(v56 != 0) {
                  break;
                }
              }
            }
// label_105da81b4:
            if (v82 != v110 || ((v110 == core::ptr::null_mut__ && (v54 != v108)))) {
              /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
            }
            if v208 != core::ptr::null_mut__ {
              if v6 & 1 != 0 { // branch-flip
                v65 = v53;
                loop {
                  v200 = *(v65[1] as *mut u64);
                  v201 = *(&mut v65[1][8] as *mut i64);
                  v202 = *(v65[2] as *mut u64);
                  v57 = *(&mut v65[2][8] as *mut u64);
                  v204 = ((v57 as u64) >> 0x20) as u32;
                  v203 = v57 as u32;
                  v20 = v203;
                  v38._0_16_ = *v65;
                  v203._0_1_ = v57 as u8;
                  if v203 as u8 == 0x1 {
                    v171 = *((a4 as i64 + 0x321) as *mut i32);
                    v13._0_16_ = *v3;
                    v170 = SUB161(v13._0_16_,0xf);
                    v169 = SUB167(v13._0_16_,8);
                    v168 = SUB161(v13._0_16_,7);
                    v167 = SUB167(v13._0_16_,0);
                    v180 = v171 as u16;
                    v178 = SUB164(v13._0_16_,0xb);
                    v177 = SUB161(v13._0_16_,10);
                    v176 = SUB162(v13._0_16_,8);
                    v175 = SUB165(v13._0_16_,3);
                    v174 = SUB161(v13._0_16_,2);
                    v173 = SUB162(v13._0_16_,0);
                    v179 = v170;
                  }
                  v65 = &mut v65[4];
                  v62 -= 0x40;
                  v203 = v20;
                  if !(v62 != 0) {
                    break;
                  }
                }
              }
              else {
                v65 = v53;
                loop {
                  v200 = *(v65[1] as *mut u64);
                  v201 = *(&mut v65[1][8] as *mut i64);
                  v202 = *(v65[2] as *mut u64);
                  v57 = *(&mut v65[2][8] as *mut u64);
                  v204 = ((v57 as u64) >> 0x20) as u32;
                  v203 = v57 as u32;
                  v20 = v203;
                  v38._0_16_ = *v65;
                  v203._0_1_ = v57 as u8;
                  v47 = v203 as u8 == 0x1;
                  v203 = v20;
                  if v47 {
                    if !v49 && v48 {
                      v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
                      v54 = SUB168(v13._0_16_,8);
                      v84 = SUB168(v13._0_16_,0);
                      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v84,v54,0x109930a28);
                    }
                    v32 = 0;
                    v12._12_4_ = v204;
                    v12._0_12_ = *(v65[2] as *mut [u8; 12]);
                    v27 = v72;
                    v205 = v16;
                    v206 = v21;
                    v207 = v23;
                    v208 = v2;
                    v35._0_16_ = v38._0_16_;
                    v228._0_16_ = v65[1];
                    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeB7_(&mut v34,&mut a4[0x23],&mut v27,v35);
                    if (v227 == 0x2 || (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(&mut v41,&mut v27,v38), v41 == 2)) {
                      /* kuna: unstructured goto to label_105da8da0 */ panic!("kuna: unstructured goto to label_105da8da0");
                    }
                  }
                  v65 = &mut v65[4];
                  v62 -= 0x40;
                  if !(v62 != 0) {
                    break;
                  }
                }
              }
            }
            v90 = 0;
// label_105da82ac:
            v80 = v108 + v112;
            v82 = 0x2 as *mut i64;
            if !CARRY8(v108,v112) {
              v82 = core::ptr::null_mut__;
            }
            v86 = v73;
            v54 = v67;
            if v110 != core::ptr::null_mut__ { // branch-flip
              v82 = 0x1 as *mut i64;
// label_105da8378:
              if ((v90 != 0 || (v109 != core::ptr::null_mut__)) || (v112 < v114)) {
// label_105da8384:
                if v85 != core::ptr::null_mut__ {
                  v62 = (v85 as i64) << 6;
                  v94 = &mut v53[2][8];
                  v80 = v112;
                  loop {
                    v93 = *(&mut v94[8] as *mut u64);
                    if v93 == 2 {
                      break;
                    }
                    v65 = &mut v94[-0x28] as *mut [u8; 16];
                    v9 = *v94;
                    v89 = *(&mut v94[0x10] as *mut u64);
                    v13._0_16_ = *v65;
                    v101 = *(&mut v94[-0x18] as *mut u64);
                    v102 = *(&mut v94[-0x10] as *mut u64);
                    v57 = *(&mut v94[-8] as *mut u64);
                    v180 = ((v57 as u64) >> 0x30) as u16;
                    v179 = ((v57 as u64) >> 0x28) as u8;
                    v178 = ((v57 as u64) >> 8) as i32;
                    v177 = v57 as u8;
                    v173 = ((v101 as u64) >> 0x30) as u16;
                    v172 = ((v101 as u64) >> 0x28) as u8;
                    v171 = ((v101 as u64) >> 8) as i32;
                    v170 = v101 as u8;
                    v176 = ((v102 as u64) >> 0x30) as u16;
                    v175 = ((v102 as u64) >> 8) as [u8; 5];
                    v174 = v102 as u8;
                    v169 = SUB167(v13._0_16_,9);
                    v168 = SUB161(v13._0_16_,8);
                    v167 = SUB167(v13._0_16_,1);
                    v39 = SUB161(v13._0_16_,0);
                    v37 = *(&mut v94[1] as *mut u32);
                    v199._0_3_ = ((*(&mut v94[4] as *mut u32) as u32) >> 8) as [u8; 3];
                    if v90 & (a6 ^ 1) != 0 {
                      if v9 & 1 != 0 {
                        v38._0_16_ = *v65;
                        v200 = *(*(&mut v94[-0x18] as *mut [u8; 16]) as *mut u64);
                        v201 = *(&mut v94[-0x10] as *mut i64);
                        v202 = *(&mut v94[-8] as *mut u64);
                        v204._1_3_ = ((*(&mut v94[4] as *mut u32) as u32) >> 8) as [u8; 3];
                        v204._0_1_ = ((*(&mut v94[1] as *mut u32) as u32) >> 0x18) as u8;
                        v203._1_3_ = *(&mut v94[1] as *mut u32) as [u8; 3];
                        v203 = CONCAT31(v203._1_3_,1);
                        v56 = *(*v3 as *mut i64);
                        v63 = *((a4 as i64 + 0x319) as *mut i64);
                        v182 = (v56 >> 0x38) as u8;
                        v181 = v56 as [u8; 7];
                        v184 = (v63 >> 0x38) as u8;
                        v183 = v63 as [u8; 7];
                        v185 = *((a4 as i64 + 0x321) as *mut i32);
                        v13._0_16_ = *((a5 as i64 + 0x311) as *mut [u8; 16]);
                        v193 = SUB161(v13._0_16_,0xf);
                        v192 = SUB164(v13._0_16_,0xb);
                        v191 = SUB161(v13._0_16_,10);
                        v190 = SUB162(v13._0_16_,8);
                        v189 = SUB165(v13._0_16_,3);
                        v188 = SUB161(v13._0_16_,2);
                        v187 = SUB162(v13._0_16_,0);
                        v194 = *((a5 as i64 + 0x321) as *mut i32) as u16;
                        if v6 & 1 != 0 { // branch-flip
                          if (v7 & 1 != 0 && ((v56 == SUB168(v13._0_16_,0) && v63 == SUB168(v13._0_16_,8)) && v185 == *((a5 as i64 + 0x321) as *mut i32))) {
                            /* kuna: unstructured goto to label_105da8640 */ panic!("kuna: unstructured goto to label_105da8640");
                          }
                        }
                        else if v7 & 1 == 0 {
                          if !v49 && v48 {
                            v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
                            v54 = SUB168(v13._0_16_,8);
                            v84 = SUB168(v13._0_16_,0);
                            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v84,v54,0x109930a28);
                          }
                          v32 = 0;
                          v12._8_4_ = v203;
                          v12._0_8_ = v202;
                          v12._12_4_ = v204;
                          v27 = v72;
                          v205 = v16;
                          v206 = v21;
                          v207 = v23;
                          v208 = v2;
                          v35._0_16_ = *v65;
                          v228._0_16_ = *(&mut v94[-0x18] as *mut [u8; 16]);
                          __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeB7_(&mut v34,&mut a4[0x23],&mut v27,v35);
                          if (v227 != 0x2 && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(&mut v41,&mut v27,v38), v41 != 2)) {
                            /* kuna: unstructured goto to label_105da8640 */ panic!("kuna: unstructured goto to label_105da8640");
                          }
                        }
                      }
                      v57 = v122;
                      if v93 & 1 != 0 {
                        /* kuna: unstructured goto to label_105da89ac */ panic!("kuna: unstructured goto to label_105da89ac");
                      }
                      v208 = CONCAT26(v173,CONCAT15(v172,CONCAT41(v171,v170))) as *mut i64;
                      v10[8] = v174;
                      v10._0_8_ = v208 as u64;
                      v10._9_5_ = v175;
                      v10._14_2_ = v176;
                      v207 = v169;
                      v206 = v168;
                      v205 = v167;
                      v27 = v39;
                      v209 = SUB164(v10._0_16_,0xc);
                      v32 = CONCAT31(v175 as [u8; 3],v174);
                      v211 = (CONCAT26(v180,CONCAT15(v179,CONCAT41(v178,v177))) >> 0x20) as u32;
                      v210 = CONCAT41(v178,v177) as u32;
                      v212._1_3_ = v37 as [u8; 3];
                      v212 = CONCAT31(v212._1_3_,v9);
                      v213 = CONCAT31(v199 as [u8; 3],v37._3_1_);
                      v56 = __RINvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB6_15CapturedContent14capture_sourceNtNtB8_7storage16StorageAllocatorEB8_(&mut v42,a5,&mut v27,v89,v80);
                      if v56 != 0 { // branch-flip
                        v205 = (v56 >> 8) as [u8; 7];
                        v27 = v56 as u8;
                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                        v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                        if v52 == core::ptr::null_mut__ {
                          /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
                        }
                        *v52 = 0;
                        v52[2] = 0;
                        v52[5] = 0;
                        v52[0xb] = 0;
                        v52[0xc] = 8;
                        v52[0xd] = 0;
                        *(&mut v52[0xf] as *mut u8) = 2;
                        *(&mut v52[0x18] as *mut u8) = 2;
                        *(&mut v52[0x1e] as *mut u8) = 2;
                        v52[0x1f] = 0;
                        v52[0x20] = 0;
                        *(&mut v52[0x21] as *mut u8) = 0;
                        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v27);
                      }
                      else {
                        v13._0_16_ = *a1;
                        v14._0_16_ = a1[1];
                        v208 = SUB168(v13._0_16_,8);
                        v207 = SUB167(v13._0_16_,1);
                        v206 = SUB161(v13._0_16_,0);
                        v211 = SUB164(v14._0_16_,0xc);
                        v210 = SUB164(v14._0_16_,8);
                        v209 = SUB164(v14._0_16_,4);
                        v32 = SUB164(v14._0_16_,0);
                        v212 &= 0xffffff00;
                        v205 = ((v57 as u64) >> 8) as [u8; 7];
                        v27 = v57 as u8;
                        if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v43,&mut v27,0,v89) == 0 {
                          /* kuna: unstructured goto to label_105da83a8 */ panic!("kuna: unstructured goto to label_105da83a8");
                        }
                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                        v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                        if v52 == core::ptr::null_mut__ {
                          /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
                        }
                        *v52 = 0;
                        v52[2] = 0;
                        v52[5] = 0;
                        v52[0xb] = 0;
                        v52[0xc] = 8;
                        v52[0xd] = 0;
                        *(&mut v52[0xf] as *mut u8) = 2;
                        *(&mut v52[0x18] as *mut u8) = 2;
                        *(&mut v52[0x1e] as *mut u8) = 2;
                        v52[0x1f] = 0;
                        v52[0x20] = 0;
                        *(&mut v52[0x21] as *mut u8) = 0;
                      }
                      v93 = 4;
                      v62 = v51;
                      v85 = v91;
                      v56 = v95;
// label_105da8c20:
                      if v107 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v107 << 6,8);
                      }
                      /* kuna: unstructured goto to label_105da8a30 */ panic!("kuna: unstructured goto to label_105da8a30");
                    }
// label_105da8640:
                    v208 = CONCAT26(v173,CONCAT15(v172,CONCAT41(v171,v170))) as *mut i64;
                    v11[8] = v174;
                    v11._0_8_ = v208 as u64;
                    v11._9_5_ = v175;
                    v11._14_2_ = v176;
                    v207 = v169;
                    v206 = v168;
                    v205 = v167;
                    v27 = v39;
                    v209 = SUB164(v11._0_16_,0xc);
                    v32 = CONCAT31(v175 as [u8; 3],v174);
                    v211 = (CONCAT26(v180,CONCAT15(v179,CONCAT41(v178,v177))) >> 0x20) as u32;
                    v210 = CONCAT41(v178,v177) as u32;
                    v212._1_3_ = v37 as [u8; 3];
                    v212 = CONCAT31(v212._1_3_,v9);
                    v213 = CONCAT31(v199 as [u8; 3],v37._3_1_);
                    if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v43,&mut v27,v93,v89) & 1 != 0 {
// label_105da89ac:
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                      if v52 != core::ptr::null_mut__ {
                        *v52 = 0;
                        v52[2] = 0;
                        v52[5] = 0;
                        v52[0xb] = 0;
                        v52[0xc] = 8;
                        v52[0xd] = 0;
                        *(&mut v52[0xf] as *mut u8) = 2;
                        *(&mut v52[0x18] as *mut u8) = 2;
                        *(&mut v52[0x1e] as *mut u8) = 2;
                        v93 = 4;
                        v52[0x1f] = 0;
                        v52[0x20] = 0;
                        *(&mut v52[0x21] as *mut u8) = 0;
                        v62 = v51;
                        v85 = v91;
                        v56 = v95;
                        /* kuna: unstructured goto to label_105da8c20 */ panic!("kuna: unstructured goto to label_105da8c20");
                      }
                      /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
                    }
                    if v93 & 1 == 0 {
// label_105da83a8:
                      v47 = CARRY8(v89,v80);
                      v80 = v89 + v80;
                      if v47 {
                        __RNCINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB8_7storage16StorageAllocatorB1p_E0B8_(&mut v27,a1);
                        v86 = v206 as u32;
                        v54 = v207 as u64;
                        v62 = CONCAT71(v205,v27);
                        v56 = CONCAT44(v209,v32);
                        v52 = CONCAT44(v211,v210) as *mut u64;
                        v93 = (v212 as u8) as u64;
                        v103 = CONCAT43(v213,v212._1_3_) as u64;
                        v85 = v208;
                        /* kuna: unstructured goto to label_105da8c20 */ panic!("kuna: unstructured goto to label_105da8c20");
                      }
                    }
                    v94 = &mut v94[0x40];
                    v62 -= 0x40;
                    if !(v62 != 0) {
                      break;
                    }
                  }
                }
                if v107 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v107 << 6,8);
                }
                v62 = v163;
                if v163 == v44 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v44);
                }
                v52 = (v162 + v62 * 0x20) as *mut u64;
                *v52 = v110 as u64;
                v52[1] = v108;
                v52[2] = v112;
                *(&mut v52[3] as *mut u8) = v90 as u8;
                v163 = v62 + 1;
                v80 = v108 + v106;
                if (v110 == core::ptr::null_mut__ && v105 == 0 && (CARRY8(v108,v106))) {
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                  if v52 != core::ptr::null_mut__ {
                    *v52 = 0;
                    v52[2] = 0;
                    v52[5] = 0;
                    v52[0xb] = 0;
                    v52[0xc] = 8;
                    v52[0xd] = 0;
                    *(&mut v52[0xf] as *mut u8) = 2;
                    *(&mut v52[0x18] as *mut u8) = 2;
                    *(&mut v52[0x1e] as *mut u8) = 2;
                    v93 = 4;
                    v52[0x1f] = 0;
                    v52[0x20] = 0;
                    *(&mut v52[0x21] as *mut u8) = 0;
                    v56 = v95;
                    v62 = v51;
                    v85 = v91;
                    /* kuna: unstructured goto to label_105da8a30 */ panic!("kuna: unstructured goto to label_105da8a30");
                  }
                  /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
                }
                v62 = 2;
                if v106 <= v80 {
                  v62 = 0;
                }
                v47 = v105 != 0;
                v106 = v80;
                v105 = v62;
                if v110 != core::ptr::null_mut__ || v47 {
                  v105 = 1;
                }
              }
              else {
                if v82 != v68 { // branch-flip
                  v195 = v82 as u8 - v68 as u8;
// label_105da8a74:
                  if b'\0' < v195 {
                    /* kuna: unstructured goto to label_105da8384 */ panic!("kuna: unstructured goto to label_105da8384");
                  }
                }
                else if v68 == core::ptr::null_mut__ {
                  v195 = v111 < v80;
                  if v80 < v111 {
                    v195 = 0xff;
                  }
                  /* kuna: unstructured goto to label_105da8a74 */ panic!("kuna: unstructured goto to label_105da8a74");
                }
                v205 = 0;
                v27 = b'\0';
                v207 = (v114 >> 8) as [u8; 7];
                v206 = v114 as u8;
                v208 = core::ptr::null_mut__;
                v209 = (v112 >> 0x20) as u32;
                v32 = v112 as u32;
                v34 = v43;
                v225 = v160;
                v226 = v161;
                v43 = 0;
                v160 = 8;
                v161 = 0;
                v35._8_8_ = v162;
                v35._0_8_ = v44;
                v228._0_8_ = v163;
                v44 = 0;
                v162 = 8;
                v163 = 0;
                __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11push_spliceNtNtB7_7storage16StorageAllocatorEB7_(&mut v33,&mut v27,v92,v113,&mut v34,v35,a4,a5);
                v93 = v108 + v106;
                v109 = v82;
                if (v110 == core::ptr::null_mut__ && v105 == 0 && (CARRY8(v108,v106))) {
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                  if v52 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105da82fc */ panic!("kuna: unstructured goto to label_105da82fc");
                  }
                  /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
                }
                v92 = 2;
                if v106 <= v93 {
                  v92 = 0;
                }
                if v110 != core::ptr::null_mut__ || v105 != 0 {
                  v92 = 1;
                }
                v114 = v80;
                v113 = v93;
                v106 = v93;
                v105 = v92;
                if v107 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v107 << 6,8);
                }
              }
            }
            else {
              if !CARRY8(v108,v112) {
                /* kuna: unstructured goto to label_105da8378 */ panic!("kuna: unstructured goto to label_105da8378");
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v52 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105da9270 */ panic!("kuna: unstructured goto to label_105da9270");
              }
              v80 = v114;
// label_105da82fc:
              *v52 = 0;
              v52[2] = 0;
              v52[5] = 0;
              v52[0xb] = 0;
              v52[0xc] = 8;
              v52[0xd] = 0;
              *(&mut v52[0xf] as *mut u8) = 2;
              *(&mut v52[0x18] as *mut u8) = 2;
              *(&mut v52[0x1e] as *mut u8) = 2;
              v52[0x1f] = 0;
              v52[0x20] = 0;
              *(&mut v52[0x21] as *mut u8) = 0;
              if v107 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v107 << 6,8);
              }
              v93 = 4;
              v114 = v80;
              v56 = v95;
              v62 = v51;
              v85 = v91;
// label_105da8a30:
              if v86 != 2 {
                v104 = v93 | v103 << 8;
                if v97 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v97 << 6,8);
                }
                /* kuna: unstructured goto to label_105da9218 */ panic!("kuna: unstructured goto to label_105da9218");
              }
            }
            if v110 as u64 & 1 != 0 {
              break;
            }
            v47 = CARRY8(v108,v84);
            v84 = v108 + v84;
            if v47 {
              /* kuna: unstructured goto to label_105da7584 */ panic!("kuna: unstructured goto to label_105da7584");
            }
            v78 -= v108;
            if !(v69 != core::ptr::null_mut__ || v78 != 0) {
              break;
            }
          }
        }
        v98 = &mut v98[8];
        if !(v98 != &mut v15[v17]) {
          break;
        }
      }
    }
    if v97 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v97 << 6,8);
    }
// label_105da75ec:
    v205 = ((v109 as u64) >> 8) as [u8; 7];
    v27 = v109 as u8;
    v207 = (v114 >> 8) as [u8; 7];
    v206 = v114 as u8;
    v209 = (v111 >> 0x20) as u32;
    v32 = v111 as u32;
    v34 = v43;
    v225 = v160;
    v226 = v161;
    v35._8_8_ = v162;
    v35._0_8_ = v44;
    v228._0_8_ = v163;
    v208 = v68;
    __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11push_spliceNtNtB7_7storage16StorageAllocatorEB7_(&mut v33,&mut v27,v92,v113,&mut v34,v35,a4,a5);
  }
}
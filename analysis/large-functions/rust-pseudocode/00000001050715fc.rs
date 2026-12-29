// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1050715fc
// Symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector16reindex_recorded
// Demangled: <thread::item_projector::ItemProjector>::reindex_recorded

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector16reindex_recorded(mut a0: i64) // return-dupe x2
{
  let mut v1: *mut i64; // stack - 0x210 | stack - 0x310 | stack - 0x318 | x12 | x21 | x23
  let mut v2: *mut u64; // x21 | x27
  let mut v3: *mut [u8; 16]; // x12
  let mut v4: i64; // stack - 0x270 | x10 | x14 | x8 | x9
  let mut v5: *mut u64; // stack - 0x2e8 | x1 | x10 | x25 | x27
  let mut v6: i64; // stack - 0x330 | x10 | x14 | x9
  let mut v7: *mut u64; // stack - 0x300 | x10 | x13 | x22 | x9
  let mut v8: i64; // stack - 0x338 | x15 | x9
  let mut v9: i64; // stack - 0x2e0 | x11 | x2 | x8 | x9
  let mut v10: i64; // stack - 0x328 | x10 | x8 | x9
  let mut v11: *mut u8; // stack - 0x370 | x11 | x8
  let mut v12: u8; // stack - 0x11f | stack - 0x1af | stack - 0x250 | stack - 0x258 | stack - 0x290 | stack - 0x294 | w16 | w20 | w23 | w8 | w9
  let mut v13: u64; // tmp
  let mut v14: *mut u8; // tmp
  let mut v15: [u8; 16]; // q0 | stack - 0x1c3 | stack - 0x1c8 | stack - 0x1d0
  let mut v16: [u8; 16]; // q0 | stack - 0x1c3 | stack - 0x1c8 | stack - 0x1d0
  let mut v17: [u8; 16]; // q1 | q2 | stack - 0x147 | stack - 0x14f | stack - 0x150 | stack - 0xc0 | w2 | w27 | x21 | x5 | x9
  let mut v18: [u8; 16]; // q1 | stack - 0x147 | stack - 0x14f | stack - 0x150 | stack - 0x238 | stack - 0x268 | w8 | w9 | x8 | x9
  let mut v19: [u8; 16]; // q0 | q3 | stack - 0x137 | stack - 0x13b | stack - 0x13f | stack - 0x140 | stack - 0xb0 | w13
  let mut v20: [u8; 16]; // q0 | stack - 0x137 | stack - 0x13b | stack - 0x13f | stack - 0x140 | w12
  let mut v21: [u8; 16]; // q1 | stack - 0xb7 | stack - 0xb8 | stack - 0xbf | stack - 0xc0 | w2 | w27
  let mut v22: [u8; 16]; // q1 | stack - 0x238 | stack - 0xb7 | stack - 0xb8 | stack - 0xbf | stack - 0xc0 | w8 | w9
  let mut v23: [u8; 16]; // q0 | stack - 0xa7 | stack - 0xab | stack - 0xaf | stack - 0xb0 | w13
  let mut v24: [u8; 16]; // q1 | stack - 0xa7 | stack - 0xab | stack - 0xaf | stack - 0xb0 | w12
  let mut v25: [u8; 16]; // q0 | stack - 0xa7 | stack - 0xab | stack - 0xaf | stack - 0xb0 | w12
  let mut v26: [u8; 7]; // tmp
  let mut v27: u32; // stack - 0x238 | stack - 0x240 | stack - 0x278 | w1 | w9
  let mut v28: u32; // tmp
  let mut v29: [u8; 6]; // stack - 0x1ae
  let mut v30: u32; // stack - 0x1a3
  let mut v31: i32; // stack - 0x168 | stack - 0x240 | stack - 0xd8 | w10
  let mut v32: u8; // stack - 0x120 | stack - 0x27c | w16 | w23 | w24 | w8 | w9
  let mut v33: *mut i64; // stack - 0x220 | stack - 0x360 | x8
  let mut v34: u8; // stack - 0x118
  let mut v35: u8; // stack - 0x1b0 | stack - 0x27c | w11 | w16 | w24 | w8
  let mut v36: [u64; 3]; // stack - 0x88 | x19
  let mut v37: u8; // stack - 0x1a8
  let mut v38: *mut i64; // stack - 0x210 | stack - 0x218 | x23
  let mut v39: i64; // stack - 0x320 | tmp_ldxn | x1 | x8 | x9
  let mut v40: *mut (); // x1
  let mut v41: u64; // stack - 0x2f8 | x2 | x8 | x9
  let mut v42: *mut i64; // stack - 0x220 | stack - 0x360 | x8
  let mut v43: *mut i64; // stack - 0x200 | stack - 0x340 | x8
  let mut v44: i64; // stack - 0x2f0 | tmp_ldxn | x20 | x8 | x9
  let mut v45: u64; // stack - 0x308 | x10 | x8 | x9
  let mut v46: u64; // stack - 0x2c8 | x1 | x11 | x12 | x13 | x19 | x21 | x23 | x25 | x3 | x4 | x8
  let mut v47: *mut i64; // x8
  let mut v48: u8; // b0 | b8 | d0 | d8 | h0 | h8 | s0 | s8 | stack - 0x120 | w9
  let mut v49: u64; // d0 | stack - 0x278 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x2f8 | stack - 0x308 | stack - 0x88 | x0 | x1 | x10 | x11 | x12 | x13 | x14 | x19 | x2 | x22 | x24 | x25 | x27 | x8 | x9
  let mut v50: i64; // d0 | stack - 0x100 | x23 | x25 | x30 | x9
  let mut v51: u8; // w10 | w11
  let mut v52: *mut u64; // stack - 0x300 | x10 | x13 | x22 | x9
  let mut v53: *mut u64; // stack - 0x300 | x10 | x13 | x22 | x9
  let mut v54: *mut u8; // stack - 0x370 | x11 | x8
  let mut v55: *mut [u8; 16]; // x13
  let mut v56: u8; // b8 | d1 | d8 | h8 | h9 | s8 | s9 | stack - 0xc0 | w17 | w2 | w27
  let mut v57: u8; // b8 | d1 | d8 | d9 | h8 | s8 | s9 | w17
  let mut v58: u8; // b0 | b1 | b8 | d0 | d8 | h0 | h8 | s0 | s8 | stack - 0x120 | stack - 0x1b0 | stack - 0x27c | w16 | w17 | w19 | w20 | w23 | w24 | w8
  let mut v59: i64; // d0 | d9 | stack - 0x117 | stack - 0x230 | stack - 0x260 | stack - 0x2c0 | stack - 0xe0 | x10 | x11 | x15 | x19 | x20 | x26 | x28 | x8 | x9
  let mut v60: *mut i64; // stack - 0x210 | stack - 0x218 | stack - 0x2c8 | stack - 0x310 | stack - 0x318 | x12 | x19 | x21 | x23 | x24 | x4 | x5 | x8 | x9
  let mut v61: u8; // b8 | d8 | h8 | h9 | s1 | s8 | stack - 0x100 | stack - 0x180 | stack - 0x250 | stack - 0x294 | w10 | w20 | w21 | w9
  let mut v62: i64; // d0 | stack - 0x11f | stack - 0x260 | stack - 0x2c0 | x1 | x10 | x11 | x12 | x14 | x15 | x19 | x20 | x23 | x24 | x27 | x8 | x9
  let mut v63: *mut i64; // x20 | x28
  let mut v64: u64; // d0 | stack - 0x358 | stack - 0xb0 | x21 | x23 | x25 | x8
  let mut v65: bool; // tmpzr | w22 | zr
  let mut v66: u64; // d0 | stack - 0x268 | stack - 0x2d0 | stack - 0x2d8 | x0 | x10 | x11 | x13 | x21 | x22 | x23 | x26 | x27 | x8 | x9
  let mut v67: u64; // x0 | x10 | x11 | x21 | x25 | x8
  let mut v68: *mut u64; // stack - 0x230 | stack - 0x2e8 | stack - 0x348 | x1 | x10 | x24 | x25 | x27 | x9
  let mut v69: i64; // d0 | stack - 0x110 | stack - 0x238 | stack - 0x2a8 | x16 | x24 | x25 | x26 | x8
  let mut v70: *mut u64; // stack - 0x230 | stack - 0x348 | x21 | x24 | x27 | x9
  let mut v71: u64; // d0 | d1 | d3 | q3 | stack - 0x110 | stack - 0x158 | stack - 0x180 | stack - 0x240 | stack - 0x248 | stack - 0xb0 | stack - 0xc8 | x10 | x22 | x7 | x9
  let mut v72: [u8; 16]; // d0 | q0
  let mut v73: i64; // d0 | stack - 0x120 | x19 | x27
  let mut v74: i64; // d0 | stack - 0x2b8 | stack - 0xf0 | x17 | x26 | x27
  let mut v75: [u8; 16]; // d1 | q0 | q1 | stack - 0x170 | stack - 0xe0
  let mut v76: i64; // q0 | stack - 0x2b0 | stack - 0xd8 | x2 | x25 | x26
  let mut v77: i64; // q0 | stack - 0x260 | stack - 0x268 | stack - 0xc8 | x10 | x11 | x9
  let mut v78: u64; // q0 | stack - 0x260 | stack - 0xb8 | x10 | x11 | x26 | x6
  let mut v79: u64; // q0 | stack - 0xa8 | x21 | x26 | x3 | x6
  let mut v80: u64; // q0 | stack - 0xf8
  let mut v81: u64; // q0 | stack - 0xe8
  let mut v82: u64; // q0 | stack - 0x98
  let mut v83: [u8; 16]; // d1 | q1
  let mut v84: u64; // d2 | d4 | stack - 0x100 | stack - 0x1a0
  let mut v85: u64; // d3 | q4 | stack - 0x1b0 | stack - 0xf0
  let mut v86: u64; // d5 | q3 | stack - 0x1a8
  let mut v87: u64; // q5
  let mut v88: u64; // d6
  let mut v89: u64; // q6
  let mut v90: u64; // d7
  let mut v91: u64; // q7
  let mut v92: u8; // b9 | h1 | stack - 0x110 | stack - 0x150 | stack - 0x190 | stack - 0x238 | stack - 0x2a0 | stack - 0xc0 | w24 | w26 | w28 | w8 | w9
  let mut v93: u8; // b9 | d1 | d9 | s9
  let mut v94: u8; // b9 | h9 | s1 | s9 | stack - 0x150 | stack - 0x250 | stack - 0xf0 | w10 | w2 | w27 | w9
  let mut v95: u64; // d0 | d3 | d9 | stack - 0x120 | stack - 0x160 | stack - 0x190 | stack - 0x248 | stack - 0x250 | stack - 0x288 | stack - 0x290 | stack - 0xd0 | stack - 0xe0 | x19 | x22 | x8 | x9
  let mut v96: i64; // d9 | q0 | stack - 0x118 | stack - 0x14f | x21 | x5
  let mut v97: i64; // d9 | q0 | stack - 0x108
  let mut v98: i64; // d0 | d9 | stack - 0x350 | stack - 0xc0 | x23 | x25 | x26 | x9
  let mut v99: i64; // d0 | d9 | stack - 0x14f | stack - 0x238 | stack - 0x258 | stack - 0x268 | stack - 0xd0 | x10 | x13 | x20 | x21 | x25 | x26 | x9
  let mut v100: u8; // d1 | d9 | h9
  let mut v101: u8; // h9 | s9
  let mut v102: u8; // h9 | stack - 0x1a0 | w17 | w2 | w20
  let mut v103: u8; // d9 | s9
  let mut v104: u8; // s9
  let mut v105: u8; // d9 | s9
  let mut v106: u8; // d9 | s9
  let mut v107: u8; // d9
  let mut v108: u8; // d9
  let mut v109: u8; // d9
  let mut v110: u8; // d9
  let mut v111: u8; // d9
  let mut v112: u8; // d9
  let mut v113: u8; // d9
  let mut v114: u64; // d16
  let mut v115: u64; // q16
  let mut v116: u64; // d17
  let mut v117: u64; // q17
  let mut v118: u64; // stack - 0x2d8 | x10
  let mut v119: u64; // stack - 0x278 | x11 | x8
  let mut v120: u64; // stack - 0x268 | x10 | x11 | x8 | x9
  let mut v121: *mut u64; // stack - 0x230 | stack - 0x348 | x10 | x11 | x24 | x27 | x8 | x9
  let mut v122: *mut i64; // stack - 0x210 | stack - 0x218 | stack - 0x310 | stack - 0x318 | x12 | x21 | x23
  let mut v123: *mut i64; // stack - 0x200 | stack - 0x340 | x8
  let mut v124: u16; // stack - 0x1f4 | w8
  let mut v125: u8; // stack - 0x1f2 | w8
  let mut v126: i64; // d0 | stack - 0x1f0
  let mut v127: [u8; 5]; // stack - 0x1e8
  let mut v128: [u8; 3]; // stack - 0x1e3
  let mut v129: [u8; 5]; // stack - 0x1e0
  let mut v130: u16; // stack - 0x1d4 | stack - 0x1f4 | w8 | w9
  let mut v131: u8; // stack - 0x1d2 | stack - 0x1f2 | w10 | w8 | w9
  let mut v132: i64; // d0 | stack - 0x1d0 | stack - 0x1f0
  let mut v133: [u8; 5]; // stack - 0x1c8 | stack - 0x1e8
  let mut v134: [u8; 3]; // stack - 0x1c3 | stack - 0x1e3
  let mut v135: [u8; 5]; // stack - 0x1c0 | stack - 0x1e0
  let mut v136: u8; // stack - 0x1af | stack - 0x258 | stack - 0x294 | w23 | w9
  let mut v137: [u8; 6]; // stack - 0x1ae
  let mut v138: u32; // stack - 0x1a7
  let mut v139: u32; // stack - 0x1a3 | w20
  let mut v140: i32; // stack - 0x19f | w12
  let mut v141: u32; // stack - 0x19b
  let mut v142: [u8; 7]; // stack - 0x197
  let mut v143: u8; // stack - 0x190 | stack - 0x2a0 | w24
  let mut v144: i32; // stack - 0x18f | w13
  let mut v145: u32; // stack - 0x18b
  let mut v146: [u8; 7]; // stack - 0x187
  let mut v147: u8; // stack - 0x180 | stack - 0x250 | w10 | w9
  let mut v148: i32; // stack - 0x17f | w13
  let mut v149: u32; // stack - 0x17b
  let mut v150: [u8; 7]; // stack - 0x177
  let mut v151: u8; // stack - 0x170
  let mut v152: i32; // stack - 0x16f | w13
  let mut v153: [u8; 3]; // stack - 0x16b
  let mut v154: i32; // stack - 0x168 | stack - 0x240 | w10
  let mut v155: u32; // stack - 0x164
  let mut v156: [u8; 16]; // q1 | q2 | stack - 0x160 | stack - 0x248 | stack - 0x250 | stack - 0x290 | x10 | x22 | x7 | x9
  let mut v157: u8; // stack - 0x150 | stack - 0x238 | w2 | w27 | w8 | w9
  let mut v158: i64; // stack - 0x14f | stack - 0x268 | x21 | x5 | x8 | x9
  let mut v159: [u8; 7]; // stack - 0x147
  let mut v160: u8; // stack - 0x140
  let mut v161: i32; // stack - 0x13f | w12 | w13
  let mut v162: u32; // stack - 0x13b
  let mut v163: [u8; 7]; // stack - 0x137
  let mut v164: u32; // stack - 0x130
  let mut v165: u32; // stack - 0x12c
  let mut v166: u8; // stack - 0x11f | stack - 0x250 | stack - 0x258 | stack - 0x290 | w20 | w8 | w9
  let mut v167: [u8; 6]; // stack - 0x11e
  let mut v168: [u8; 7]; // stack - 0x117
  let mut v169: u8; // stack - 0x110 | w28
  let mut v170: i32; // stack - 0x10f | w11 | w13
  let mut v171: u32; // stack - 0x108 | stack - 0x10b
  let mut v172: [u8; 7]; // stack - 0x107
  let mut v173: u8; // stack - 0x100 | stack - 0x294 | w21
  let mut v174: i32; // stack - 0xff | w13
  let mut v175: u32; // stack - 0xf8 | stack - 0xfb
  let mut v176: [u8; 7]; // stack - 0xf7
  let mut v177: u8; // stack - 0x250 | stack - 0xf0 | w10 | w9
  let mut v178: i32; // stack - 0xef | w13
  let mut v179: u32; // stack - 0xe8 | stack - 0xeb
  let mut v180: [u8; 7]; // stack - 0xe7
  let mut v181: u8; // stack - 0xe0
  let mut v182: i32; // stack - 0xdf | w13
  let mut v183: [u8; 3]; // stack - 0xdb
  let mut v184: i32; // stack - 0x240 | stack - 0xd8 | w10
  let mut v185: u32; // stack - 0xd4
  let mut v186: [u8; 16]; // q1 | q2 | stack - 0x240 | stack - 0x248 | stack - 0x250 | stack - 0x288 | stack - 0xd0 | x10 | x19 | x22 | x7 | x8 | x9
  let mut v187: u8; // stack - 0x238 | stack - 0xc0 | w2 | w26 | w27 | w8 | w9
  let mut v188: [u8; 7]; // stack - 0xbf
  let mut v189: u8; // stack - 0xb8
  let mut v190: [u8; 7]; // stack - 0xb7
  let mut v191: u8; // stack - 0xb0
  let mut v192: i32; // stack - 0xaf | w12 | w13
  let mut v193: u32; // stack - 0xa8 | stack - 0xab
  let mut v194: [u8; 7]; // stack - 0xa7
  let mut v195: i64; // d0 | stack - 0xa0 | x9
  let mut v196: [u8; 5]; // stack - 0x98
  let mut v197: [u8; 3]; // stack - 0x93
  let mut v198: [u8; 5]; // stack - 0x90
  let mut v199: [u8; 3]; // stack - 0x8b
  
  v42 = *((a0 + 0x17c8) as *mut *mut i64);
  *((a0 + 0x17c8) as *mut u64) = 0;
  v33 = v42;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateTINtNtB6_3map11MapSnapshotNtNtCshxvaOLs88l5_5alloc6string6StringNtNtNtBR_8external7records14ExternalRecordEINtNtB20_3vec3VecTB1W_INtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBR_14item_projector17RecordedAggregateEEEENCNvMs4_B4f_NtB4f_13ItemProjector16reindex_recorded0EBR_(&mut v32,a0 + 0x10,&mut v33);
  v95 = CONCAT62(v167,CONCAT11(v166,v32));
  v38 = CONCAT35(v171 as [u8; 3],CONCAT41(v170,v169)) as *mut i64;
  v44 = CONCAT71(v172,v171._3_1_);
  v43 = *((a0 + 0x17c8) as *mut *mut i64);
  if v43 != core::ptr::null_mut__ {
    v39 = *v43;
    *v43 = v39 + -1;
    LORelease();
    if v39 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_6string6StringNtNtNtCsd3o7nXBhynO_6thread8external7records14ExternalRecordNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2d_(a0 + 0x17c8);
    }
  }
  *((a0 + 0x17c8) as *mut u64) = v95;
  v43 = &mut v38[v44 * 0xe];
  v122 = v38;
  v123 = v43;
  if v44 == 0 {
// label_105073cd8:
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtB9_6string6StringINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCsd3o7nXBhynO_6thread14item_projector17RecordedAggregateEEENtNtNtB1n_3ops4drop4Drop4dropB1Y_(&mut v38);
    if v33 == core::ptr::null_mut__ {
      return;
    }
    v44 = *v33;
    *v33 = v44 + -1;
    LORelease();
    if v44 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_6string6StringNtNtNtCsd3o7nXBhynO_6thread8external7records14ExternalRecordNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2d_(&mut v33);
      return;
    }
    return;
  }
  v60 = v38;
// label_1050718e0:
  v1 = &mut v60[0xe];
  v44 = v60[3];
  v122 = v1;
  if v44 != -1 {
    v39 = *v60;
    v7 = v60[1] as *mut u64;
    v41 = v60[2];
    v4 = v60[4];
    v8 = v60[5];
    v5 = v60[6] as *mut u64;
    v9 = v60[7];
    v6 = v60[8];
    v10 = v60[9];
    v45 = v60[10];
    v126 = v60[0xb];
    v127 = v60[0xc] as [u8; 5];
    v129 = ((*((v60 as i64 + 0x65) as *mut u64) as u64) >> 0x18) as [u8; 5];
    v128 = *((v60 as i64 + 0x65) as *mut u64) as [u8; 3];
    v124 = *((v60 as i64 + 0x6d) as *mut u16);
    v125 = *((v60 as i64 + 0x6f) as *mut u8);
    v49 = v41;
    if 8 <= v41 { // branch-flip
      v46 = 0;
      v52 = v7;
      loop {
        v53 = &mut v52[1];
        v46 = (*v52 ^ (v46 >> 0x3b | v46 << 5)) * 0x517cc1b727220a95;
        v49 -= 8;
        v52 = v53;
        if !(7 < v49) {
          break;
        }
      }
    }
    else {
      v46 = 0;
      v53 = v7;
    }
    v52 = v53;
    if 4 <= v49 {
      v52 = (v53 as i64 + 4) as *mut u64;
      v46 = (*(v53 as *mut u32) as u64 ^ (v46 >> 0x3b | v46 << 5)) * 0x517cc1b727220a95;
      v49 -= 4;
    }
    while v49 != 0 {
      v53 = (v52 as i64 + 1) as *mut u64;
      v46 = (*(v52 as *mut u8) as u64 ^ (v46 >> 0x3b | v46 << 5)) * 0x517cc1b727220a95;
      v49 -= 1;
      v52 = v53;
    }
    v62 = 0;
    v46 = ((v46 >> 0x3b | v46 << 5) ^ 0xff) * 0x517cc1b727220a95;
    v66 = *((a0 + 0x15f8) as *mut u64);
    v59 = *((a0 + 0x15f0) as *mut i64);
    v48 = (v46 >> 0x39) as u8;
    v46 &= v66;
    v95 = *((v59 + v46) as *mut u64);
    v49 = CONCAT17(-(((v95 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v95 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v95 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v95 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v95 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v95 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v95 as u64) >> 8) as u8 == v48),-(v95 as u8 == v48)))))))) & 0x8080808080808080;
// label_1050719e4:
    if v49 == 0 {
      /* kuna: unstructured goto to label_105071a30 */ panic!("kuna: unstructured goto to label_105071a30");
    }
    v67 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
    v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
    v67 = v46 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v66;
    v99 = v59 + v67 * -0x70;
    if (v41 != *((v99 + -0x60) as *mut u64) || (v40 = *((v99 + -0x68) as *mut *mut ()), memcmp(v7,v40,v41) != 0)) {
      v49 = v49 - 1 & v49;
      /* kuna: unstructured goto to label_1050719e4 */ panic!("kuna: unstructured goto to label_1050719e4");
    }
    v62 = (((v67 * 0x70) as i64) >> 4) * 0x6db6db6db6db6db7;
    v68 = (v59 + (v62 - 8 & v66)) as *mut u64;
    v95 = *v68;
    v71 = *((v59 + v62) as *mut u64);
    v49 = CONCAT17(-(((v71 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v71 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v71 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v71 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v71 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v71 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v71 as u64) >> 8) as u8 == 0xff),-(v71 as u8 == 0xff))))))));
    v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
    v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
    v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
    v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
    v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
    if 8 <= ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v95 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v95 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v95 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v95 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v95 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v95 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v95 as u64) >> 8) as u8 == 0xff),-(v95 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
      v51 = 0x80;
    }
    else {
      *((a0 + 0x1600) as *mut i64) = *((a0 + 0x1600) as *mut i64) + 1;
      v51 = 0xff;
    }
    *((v59 + v62) as *mut u8) = v51;
    *(&mut v68[1] as *mut u8) = v51;
    *((a0 + 0x1608) as *mut i64) = *((a0 + 0x1608) as *mut i64) + -1;
    v62 = *((v99 + -0x58) as *mut i64);
    if v62 == 2 {
      /* kuna: unstructured goto to label_105072d1c */ panic!("kuna: unstructured goto to label_105072d1c");
    }
    v59 = *((v99 + -0x50) as *mut i64);
    v64 = *((v99 + -0x48) as *mut i64);
    v68 = *((v99 + -0x40) as *mut *mut u64);
    v73 = *((v99 + -0x38) as *mut i64);
    v98 = *((v99 + -0x30) as *mut i64);
    v11 = *((v99 + -0x28) as *mut *mut u8);
    v69 = *((v99 + -0x20) as *mut i64);
    if *((v99 + -0x70) as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v99 + -0x68) as *mut u64),*((v99 + -0x70) as *mut i64),1);
    }
    v99 = v73 * 0x80;
    if v62 != 1 {
      /* kuna: unstructured goto to label_105072158 */ panic!("kuna: unstructured goto to label_105072158");
    }
    if v73 != 0 {
      v70 = v68;
      loop {
        v2 = &mut v70[0x10];
        v167 = 0;
        v166 = b'\0';
        v32 = 0;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v70,&mut v32);
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorjEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_jE0ECsd3o7nXBhynO_6thread(&mut v32,a0 + 0x1630,CONCAT62(v167,CONCAT11(v166,v32)),v70);
        v99 -= 0x80;
        v70 = v2;
        if !(v99 != 0) {
          break;
        }
      }
    }
    if *((a0 + 0x1668) as *mut i64) != 0 {
      v62 = 0;
      v66 = v59 * 0x517cc1b727220a95;
      v67 = *((a0 + 0x1658) as *mut u64);
      v99 = *((a0 + 0x1650) as *mut i64);
      v48 = (v66 >> 0x39) as u8;
      v46 = v66 & v67;
      v75._0_8_ = *((v99 + v46) as *mut u64);
      v75._8_8_ = 0;
      v49 = CONCAT17(-((v75._0_8_ >> 0x38) as u8 == v48),CONCAT16(-((v75._0_8_ >> 0x30) as u8 == v48),CONCAT15(-((v75._0_8_ >> 0x28) as u8 == v48),CONCAT14(-((v75._0_8_ >> 0x20) as u8 == v48),CONCAT13(-((v75._0_8_ >> 0x18) as u8 == v48),CONCAT12(-((v75._0_8_ >> 0x10) as u8 == v48),CONCAT11(-((v75._0_8_ >> 8) as u8 == v48),-(v75._0_8_ as u8 == v48)))))))) & 0x8080808080808080;
// label_105071c00:
      if v49 == 0 {
        /* kuna: unstructured goto to label_105071c30 */ panic!("kuna: unstructured goto to label_105071c30");
      }
      v13 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v50 = v99 + (v46 + ((LZCOUNT(v13 >> 0x20 | v13 << 0x20) as u64) >> 3) & v67) * -0x20;
      if v59 != *((v50 + -0x20) as *mut i64) {
        v49 = v49 - 1 & v49;
        /* kuna: unstructured goto to label_105071c00 */ panic!("kuna: unstructured goto to label_105071c00");
      }
      if v69 != 0 { // branch-flip
        v49 = *((v50 + -8) as *mut u64);
        if v49 != 0 {
          v54 = v11;
          v46 = v49;
          loop {
            if v46 != 0 {
              v62 = 0;
              v67 = 0;
              v99 = *((v50 + -0x10) as *mut i64);
              v12 = *v54;
              loop {
                if *((v99 + v62) as *mut u8) == v12 {
                  v58 = *((v99 + v62 + 0x10) as *mut u8);
                  if (v58 != 2) != (v54[0x10] == 2) {
                    if v58 != 2 { // branch-flip
                      if *((v99 + v62 + 8) as *mut i64) == *(&mut v54[8] as *mut i64) && v58 == v54[0x10] as u8 {
                        if v58 & 1 != 0 { // branch-flip
                          if *((v99 + v62 + 0x19) as *mut i64) == *(&mut v54[0x19] as *mut i64) && *((v99 + v62 + 0x11) as *mut i64) == *(&mut v54[0x11] as *mut i64) {
// label_105071ebc:
                            if ((*((v99 + v62 + 0x48) as *mut i32) == *(&mut v54[0x48] as *mut i32) && (*((v99 + v62 + 0x28) as *mut i64) == *(&mut v54[0x28] as *mut i64))) && (v102 = *((v99 + v62 + 0x30) as *mut u8), v102 == v54[0x30])) {
                              if v102 != b'\0' { // branch-flip
                                v65 = *((v99 + v62 + 0x31) as *mut i64) == *(&mut v54[0x31] as *mut i64) && *((v99 + v62 + 0x39) as *mut i64) == *(&mut v54[0x39] as *mut i64);
                              }
                              else {
                                v74 = v99 + v62;
                                v65 = (*((v74 + 0x31) as *mut i64) == *(&mut v54[0x31] as *mut i64) && *((v74 + 0x39) as *mut i64) == *(&mut v54[0x39] as *mut i64)) && *((v74 + 0x41) as *mut i32) == *(&mut v54[0x41] as *mut i32);
                              }
                              /* kuna: unstructured goto to label_105071f1c */ panic!("kuna: unstructured goto to label_105071f1c");
                            }
                          }
                        }
                        else {
                          v74 = v99 + v62;
                          if (*((v74 + 0x11) as *mut i64) == *(&mut v54[0x11] as *mut i64) && *((v74 + 0x19) as *mut i64) == *(&mut v54[0x19] as *mut i64)) && *((v74 + 0x21) as *mut i32) == *(&mut v54[0x21] as *mut i32) {
                            /* kuna: unstructured goto to label_105071ebc */ panic!("kuna: unstructured goto to label_105071ebc");
                          }
                        }
                      }
                    }
                    else {
                      v58 = *((v99 + v62 + 0x20) as *mut u8);
                      if (v58 == 2) == (v54[0x20] == 2) {
                        if v58 != 2 { // branch-flip
                          if (*((v99 + v62 + 0x18) as *mut i64) != *(&mut v54[0x18] as *mut i64) || (v58 != v54[0x20] & 1)) {
                            /* kuna: unstructured goto to label_105071cc8 */ panic!("kuna: unstructured goto to label_105071cc8");
                          }
                          if v58 & 1 != 0 {
                            /* kuna: unstructured goto to label_105071d3c */ panic!("kuna: unstructured goto to label_105071d3c");
                          }
                          v74 = v99 + v62;
                          v65 = (*((v74 + 0x21) as *mut i64) == *(&mut v54[0x21] as *mut i64) && *((v74 + 0x29) as *mut i64) == *(&mut v54[0x29] as *mut i64)) && *((v74 + 0x31) as *mut i32) == *(&mut v54[0x31] as *mut i32);
                        }
                        else {
// label_105071d3c:
                          v65 = *((v99 + v62 + 0x21) as *mut i64) == *(&mut v54[0x21] as *mut i64) && *((v99 + v62 + 0x29) as *mut i64) == *(&mut v54[0x29] as *mut i64);
                        }
// label_105071f1c:
                        if (v12 == 0x2 && (v65)) {
                          v74 = v99 + v62;
                          if ((*((v74 + 0x78) as *mut u8) == v54[0x78] && (*((v74 + 0x58) as *mut i64) == *(&mut v54[0x58] as *mut i64))) && (v102 = *((v99 + v62 + 0x60) as *mut u8), v102 == v54[0x60])) {
                            if v102 != b'\0' { // branch-flip
                              if *((v99 + v62 + 0x69) as *mut i64) == *(&mut v54[0x69] as *mut i64) && *((v99 + v62 + 0x61) as *mut i64) == *(&mut v54[0x61] as *mut i64) {
// label_105071f80:
                                if (*((v74 + 0x50) as *mut i64) == *(&mut v54[0x50] as *mut i64) && (*((v99 + v62 + 1) as *mut u8) == v54[1])) {
                                  /* kuna: unstructured goto to label_105071e54 */ panic!("kuna: unstructured goto to label_105071e54");
                                }
                              }
                            }
                            else {
                              v76 = v99 + v62;
                              if (*((v76 + 0x61) as *mut i64) == *(&mut v54[0x61] as *mut i64) && *((v76 + 0x69) as *mut i64) == *(&mut v54[0x69] as *mut i64)) && *((v76 + 0x71) as *mut i32) == *(&mut v54[0x71] as *mut i32) {
                                /* kuna: unstructured goto to label_105071f80 */ panic!("kuna: unstructured goto to label_105071f80");
                              }
                            }
                          }
                        }
                        else {
                          v65 = (v65 ^ 1) as bool;
                          if v12 == 0x2 {
                            v65 = 1;
                          }
                          if !v65 {
// label_105071e54:
                            v102 = *((v99 + v62 + 0x80) as *mut u8);
                            if v102 == v54[0x80] {
                              if v102 != b'\0' { // branch-flip
                                if *((v99 + v62 + 0x89) as *mut i64) == *(&mut v54[0x89] as *mut i64) && *((v99 + v62 + 0x81) as *mut i64) == *(&mut v54[0x81] as *mut i64) {
// label_105071fe0:
                                  if v49 <= v67 {
                                    __RNvNvMs_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecppE11swap_remove13assert_failed(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                                  }
                                  v3 = (v99 + v62) as *mut [u8; 16];
                                  v49 -= 1;
                                  v55 = (v99 + v49 * 0x98) as *mut [u8; 16];
                                  v75._0_16_ = *v55;
                                  v17._0_16_ = v55[1];
                                  v95 = *(v55[2] as *mut u64);
                                  v71 = *(&mut v55[2][8] as *mut u64);
                                  v84 = *(v55[3] as *mut u64);
                                  v85 = *(&mut v55[3][8] as *mut u64);
                                  v86 = *(v55[4] as *mut u64);
                                  v87 = *(&mut v55[4][8] as *mut u64);
                                  v88 = *(v55[5] as *mut u64);
                                  v89 = *(&mut v55[5][8] as *mut u64);
                                  v90 = *(v55[6] as *mut u64);
                                  v91 = *(&mut v55[6][8] as *mut u64);
                                  v114 = *(v55[7] as *mut u64);
                                  v115 = *(&mut v55[7][8] as *mut u64);
                                  v116 = *(v55[8] as *mut u64);
                                  v117 = *(&mut v55[8][8] as *mut u64);
                                  *(v3[9] as *mut u64) = *(v55[9] as *mut u64);
                                  *(v3[7] as *mut u64) = v114;
                                  *(&mut v3[7][8] as *mut u64) = v115;
                                  *(v3[8] as *mut u64) = v116;
                                  *(&mut v3[8][8] as *mut u64) = v117;
                                  *(v3[5] as *mut u64) = v88;
                                  *(&mut v3[5][8] as *mut u64) = v89;
                                  *(v3[6] as *mut u64) = v90;
                                  *(&mut v3[6][8] as *mut u64) = v91;
                                  *(v3[3] as *mut u64) = v84;
                                  *(&mut v3[3][8] as *mut u64) = v85;
                                  *(v3[4] as *mut u64) = v86;
                                  *(&mut v3[4][8] as *mut u64) = v87;
                                  v3[1] = v17._0_16_;
                                  *(v3[2] as *mut u64) = v95;
                                  *(&mut v3[2][8] as *mut u64) = v71;
                                  *v3 = v75._0_16_;
                                  *((v50 + -8) as *mut u64) = v49;
                                  v46 = v49;
                                  break;
                                }
                              }
                              else {
                                v74 = v99 + v62;
                                if (*((v74 + 0x81) as *mut i64) == *(&mut v54[0x81] as *mut i64) && *((v74 + 0x89) as *mut i64) == *(&mut v54[0x89] as *mut i64)) && *((v74 + 0x91) as *mut i32) == *(&mut v54[0x91] as *mut i32) {
                                  /* kuna: unstructured goto to label_105071fe0 */ panic!("kuna: unstructured goto to label_105071fe0");
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
// label_105071cc8:
                v67 += 1;
                v62 += 0x98;
                if !(v46 * 0x98 - v62 != 0) {
                  break;
                }
              }
            }
            v54 = &mut v54[0x98];
            if !(v54 != &mut v11[v69 * 0x98]) {
              break;
            }
          }
          /* kuna: unstructured goto to label_105072038 */ panic!("kuna: unstructured goto to label_105072038");
        }
      }
      else {
        v49 = *((v50 + -8) as *mut u64);
// label_105072038:
        if v49 != 0 {
          /* kuna: unstructured goto to label_105072158 */ panic!("kuna: unstructured goto to label_105072158");
        }
        v67 = *((a0 + 0x1658) as *mut u64);
        v99 = *((a0 + 0x1650) as *mut i64);
      }
      v62 = 0;
      v66 &= v67;
      v14 = (v99 + v66) as *mut u8;
      v58 = *v14;
      v92 = v14[1];
      v61 = v14[2];
      v94 = v14[3];
      v56 = v14[4];
      v57 = v14[5];
      v93 = v14[6];
      v100 = v14[7];
      v49 = CONCAT17(-(v100 == v48),CONCAT16(-(v93 == v48),CONCAT15(-(v57 == v48),CONCAT14(-(v56 == v48),CONCAT13(-(v94 == v48),CONCAT12(-(v61 == v48),CONCAT11(-(v92 == v48),-(v58 == v48)))))))) & 0x8080808080808080;
      loop {
        if v49 == 0 {
          if NEON_umaxv(CONCAT17(-(v100 == 0xff),CONCAT16(-(v93 == 0xff),CONCAT15(-(v57 == 0xff),CONCAT14(-(v56 == 0xff),CONCAT13(-(v94 == 0xff),CONCAT12(-(v61 == 0xff),CONCAT11(-(v92 == 0xff),-(v58 == 0xff)))))))),1) & 1 == 0 {
            v62 += 8;
            v66 = v66 + v62 & v67;
            v14 = (v99 + v66) as *mut u8;
            v58 = *v14;
            v92 = v14[1];
            v61 = v14[2];
            v94 = v14[3];
            v56 = v14[4];
            v57 = v14[5];
            v93 = v14[6];
            v100 = v14[7];
            v49 = CONCAT17(-(v100 == v48),CONCAT16(-(v93 == v48),CONCAT15(-(v57 == v48),CONCAT14(-(v56 == v48),CONCAT13(-(v94 == v48),CONCAT12(-(v61 == v48),CONCAT11(-(v92 == v48),-(v58 == v48)))))))) & 0x8080808080808080;
            continue;
          }
          break;
        }
        v46 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
        v46 = (v46 & 0xffff0000ffff0000) >> 0x10 | (v46 & 0xffff0000ffff) << 0x10;
        v46 = v66 + ((LZCOUNT(v46 >> 0x20 | v46 << 0x20) as u64) >> 3) & v67;
        v69 = v99 + v46 * -0x20;
        if v59 == *((v69 + -0x20) as *mut i64) {
          v70 = (v99 + (v46 - 8 & v67)) as *mut u64;
          v95 = *v70;
          v71 = *((v99 + v46) as *mut u64);
          v49 = CONCAT17(-(((v71 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v71 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v71 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v71 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v71 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v71 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v71 as u64) >> 8) as u8 == 0xff),-(v71 as u8 == 0xff))))))));
          v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
          v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
          v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
          v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
          v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
          if 8 <= ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v95 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v95 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v95 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v95 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v95 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v95 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v95 as u64) >> 8) as u8 == 0xff),-(v95 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
            v51 = 0x80;
          }
          else {
            *((a0 + 0x1660) as *mut i64) = *((a0 + 0x1660) as *mut i64) + 1;
            v51 = 0xff;
          }
          *((v99 + v46) as *mut u8) = v51;
          *(&mut v70[1] as *mut u8) = v51;
          *((a0 + 0x1668) as *mut i64) = *((a0 + 0x1668) as *mut i64) + -1;
          if ((*((v69 + -0x18) as *mut i64) - 1) as u64) <= 0xfffffffffffffffd {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v69 + -0x10) as *mut u64),*((v69 + -0x18) as *mut i64) * 0x98,8);
          }
          break;
        }
        v49 = v49 - 1 & v49;
      }
    }
// label_105072158:
    __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector17set_segments_held(a0,v68,v73,0);
    if v73 != 0 {
      v121 = v68;
      loop {
        v95 = *v121;
        v71 = v121[2];
        v84 = v121[4];
        v85 = v121[6];
        v175._0_3_ = ((v84 as u64) >> 0x28) as [u8; 3];
        v174 = ((v84 as u64) >> 8) as i32;
        v173 = v84 as u8;
        v176 = ((v121[5] as u64) >> 8) as [u8; 7];
        v175._3_1_ = v121[5] as u8;
        v179._0_3_ = ((v85 as u64) >> 0x28) as [u8; 3];
        v178 = ((v85 as u64) >> 8) as i32;
        v177 = v85 as u8;
        v180 = ((v121[7] as u64) >> 8) as [u8; 7];
        v179._3_1_ = v121[7] as u8;
        v167 = ((v95 as u64) >> 0x10) as [u8; 6];
        v166 = ((v95 as u64) >> 8) as u8;
        v32 = v95 as u8;
        v168 = ((v121[1] as u64) >> 8) as [u8; 7];
        v34 = v121[1] as u8;
        v171._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
        v170 = ((v71 as u64) >> 8) as i32;
        v169 = v71 as u8;
        v172 = ((v121[3] as u64) >> 8) as [u8; 7];
        v171._3_1_ = v121[3] as u8;
        v95 = v121[8];
        v186._0_16_ = *(&mut v121[10] as *mut [u8; 16]);
        v71 = v121[0xe];
        v188 = ((v121[0xc] as u64) >> 8) as [u8; 7];
        v187 = v121[0xc] as u8;
        v190 = ((v121[0xd] as u64) >> 8) as [u8; 7];
        v189 = v121[0xd] as u8;
        v193._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
        v192 = ((v71 as u64) >> 8) as i32;
        v191 = v71 as u8;
        v194 = ((v121[0xf] as u64) >> 8) as [u8; 7];
        v193._3_1_ = v121[0xf] as u8;
        v183 = ((v95 as u64) >> 0x28) as [u8; 3];
        v182 = ((v95 as u64) >> 8) as i32;
        v181 = v95 as u8;
        v185 = ((v121[9] as u64) >> 0x20) as u32;
        v184 = v121[9] as i32;
        v95 = v121[4];
        v71 = v121[6];
        v85 = *v121;
        v86 = v121[1];
        v84 = v121[2];
        v145._0_3_ = ((v95 as u64) >> 0x28) as [u8; 3];
        v144 = ((v95 as u64) >> 8) as i32;
        v143 = v95 as u8;
        v146 = ((v121[5] as u64) >> 8) as [u8; 7];
        v145._3_1_ = v121[5] as u8;
        v149._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
        v148 = ((v71 as u64) >> 8) as i32;
        v147 = v71 as u8;
        v150 = ((v121[7] as u64) >> 8) as [u8; 7];
        v149._3_1_ = v121[7] as u8;
        v137 = ((v85 as u64) >> 0x10) as [u8; 6];
        v136 = ((v85 as u64) >> 8) as u8;
        v35 = v85 as u8;
        v139._0_3_ = ((v86 as u64) >> 0x28) as [u8; 3];
        v138 = ((v86 as u64) >> 8) as u32;
        v37 = v86 as u8;
        v141._0_3_ = ((v84 as u64) >> 0x28) as [u8; 3];
        v140 = ((v84 as u64) >> 8) as i32;
        v139._3_1_ = v84 as u8;
        v142 = ((v121[3] as u64) >> 8) as [u8; 7];
        v141._3_1_ = v121[3] as u8;
        v75._0_16_ = *(&mut v121[8] as *mut [u8; 16]);
        v156._0_16_ = *(&mut v121[10] as *mut [u8; 16]);
        v17._0_16_ = *(&mut v121[0xc] as *mut [u8; 16]);
        v19._0_16_ = *(&mut v121[0xe] as *mut [u8; 16]);
        v159 = SUB167(v17._0_16_,9);
        v158 = SUB168(v17._0_16_,1);
        v157 = SUB161(v17._0_16_,0);
        v163 = SUB167(v19._0_16_,9);
        v162 = SUB164(v19._0_16_,5);
        v161 = SUB164(v19._0_16_,1);
        v160 = SUB161(v19._0_16_,0);
        v155 = SUB164(v75._0_16_,0xc);
        v154 = SUB164(v75._0_16_,8);
        v153 = SUB163(v75._0_16_,5);
        v152 = SUB164(v75._0_16_,1);
        v151 = SUB161(v75._0_16_,0);
        v165 = CONCAT31(v165._1_3_,1);
        v164 = 1;
        v36[0] = 0;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v35,v36);
        v49 = v36[0];
        if *((a0 + 0x1700) as *mut i64) == 0 {
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(a0 + 0x16f0,1,a0 + 0x1710,1);
        }
        v96 = v158;
        v94 = v157;
        v31 = v154;
        v61 = v147;
        v92 = v143;
        v30 = v139;
        v12 = v136;
        v58 = v35;
        v65 = 0;
        v62 = 0;
        v49 = (v49 >> 0x3b | v49 << 5) ^ 1;
        v60 = *((a0 + 0x16f0) as *mut *mut i64);
        v66 = ((v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0) ^ 1) * 0x517cc1b727220a95;
        v48 = (v66 >> 0x38) as u8;
        v56 = v48 >> 1;
        v46 = *((a0 + 0x16f8) as *mut u64);
        v27 = v162 >> 0x18;
        v121 = &mut v121[0x10];
        v79 = CONCAT17(v160,v159);
        v71 = v156._8_8_;
        v95 = v156._0_8_;
        v102 = v139._3_1_;
        v69 = CONCAT71(v142,v141._3_1_);
        v76 = CONCAT17(v147,v146);
        v74 = CONCAT44(v145,v144);
        v59 = CONCAT35(v139 as [u8; 3],CONCAT41(v138,v37));
        v50 = CONCAT17(v143,v142);
        v99 = CONCAT44(v141,v140);
        v28 = v145 >> 0x18;
        v78 = CONCAT17(v151,v150);
        v77 = CONCAT44(v149,v148);
        v66 &= v46;
        v97 = *((v60 as i64 + v66) as *mut i64);
        v49 = CONCAT17(-(((v97 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v97 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v97 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v97 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v97 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v97 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v97 as u64) >> 8) as u8 == v56),-(v97 as u8 == v56)))))))) & 0x8080808080808080;
        if v49 == 0 {
          /* kuna: unstructured goto to label_105072aa4 */ panic!("kuna: unstructured goto to label_105072aa4");
        }
// label_105072734:
        if v58 != 2 { // branch-flip
          loop {
            v67 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
            v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
            v67 = v66 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46;
            if ((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) != b'\0' && (*(&mut v60[v67 * -0x11 + -1] as *mut i32) == 1)) && (*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) == v58)) {
              v119 = CONCAT44(v119._4_4_,v27);
              if __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v37,&mut v60[v67 * -0x11 + -0x10]) & 1 != 0 {
                /* kuna: unstructured goto to label_105072b90 */ panic!("kuna: unstructured goto to label_105072b90");
              }
            }
            v49 = v49 - 1 & v49;
            if !(v49 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v67 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
            v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
            v67 = v66 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46;
            if ((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) != b'\0' && (*(&mut v60[v67 * -0x11 + -1] as *mut i32) == 1)) && ((*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) == 0x2 && ((v102 != 0x2) != (*(&mut v60[v67 * -0x11 + -0xf] as *mut u8) == 0x2))))) {
              if v102 != 0x2 { // branch-flip
                if v59 == v60[v67 * -0x11 + -0x10] && v102 == *(&mut v60[v67 * -0x11 + -0xf] as *mut u8) {
                  if v30 & 0x1000000 != 0 { // branch-flip
                    if v50 == *((v60 as i64 + v67 * -0x88 + -0x6f) as *mut i64) && v99 == *((v60 as i64 + v67 * -0x88 + -0x77) as *mut i64) {
// label_1050729bc:
                      if ((v31 == *(&mut v60[v67 * -0x11 + -8] as *mut i32) && (v60[v67 * -0x11 + -0xc] == v28 as u64 | v76 << 8)) && (*(&mut v60[v67 * -0x11 + -0xb] as *mut u8) == v61)) {
                        if v61 & 1 != 0 { // branch-flip
                          if v78 == *((v60 as i64 + v67 * -0x88 + -0x4f) as *mut i64) && v77 == *((v60 as i64 + v67 * -0x88 + -0x57) as *mut i64) {
                            /* kuna: unstructured goto to label_1050728d0 */ panic!("kuna: unstructured goto to label_1050728d0");
                          }
                        }
                        else if (CONCAT44(v149,v148) == *((v60 as i64 + v67 * -0x88 + -0x57) as *mut i64) && CONCAT17(v151,v150) == *((v60 as i64 + v67 * -0x88 + -0x4f) as *mut i64)) && v152 == *((v60 as i64 + v67 * -0x88 + -0x47) as *mut i32) {
                          /* kuna: unstructured goto to label_1050728d0 */ panic!("kuna: unstructured goto to label_1050728d0");
                        }
                      }
                    }
                  }
                  else if (CONCAT44(v141,v140) == *((v60 as i64 + v67 * -0x88 + -0x77) as *mut i64) && CONCAT17(v143,v142) == *((v60 as i64 + v67 * -0x88 + -0x6f) as *mut i64)) && v144 == *((v60 as i64 + v67 * -0x88 + -0x67) as *mut i32) {
                    /* kuna: unstructured goto to label_1050729bc */ panic!("kuna: unstructured goto to label_1050729bc");
                  }
                }
              }
              else if (v92 == 2) == (*(&mut v60[v67 * -0x11 + -0xd] as *mut u8) == 2) {
                if v92 != 2 { // branch-flip
                  if v69 == v60[v67 * -0x11 + -0xe] && v92 == *(&mut v60[v67 * -0x11 + -0xd] as *mut u8) & 1 {
                    if v92 & 1 != 0 {
                      /* kuna: unstructured goto to label_1050728bc */ panic!("kuna: unstructured goto to label_1050728bc");
                    }
                    if (CONCAT44(v145,v144) != *((v60 as i64 + v67 * -0x88 + -0x67) as *mut i64) || CONCAT17(v147,v146) != *((v60 as i64 + v67 * -0x88 + -0x5f) as *mut i64)) || v148 != *((v60 as i64 + v67 * -0x88 + -0x57) as *mut i32) {
                      /* kuna: unstructured goto to label_105072830 */ panic!("kuna: unstructured goto to label_105072830");
                    }
                    /* kuna: unstructured goto to label_1050728d0 */ panic!("kuna: unstructured goto to label_1050728d0");
                  }
                }
                else {
// label_1050728bc:
                  if v76 == *((v60 as i64 + v67 * -0x88 + -0x5f) as *mut i64) && v74 == *((v60 as i64 + v67 * -0x88 + -0x67) as *mut i64) {
// label_1050728d0:
                    if ((v27 == *(&mut v60[v67 * -0x11 + -2] as *mut u8) && (v71 == v60[v67 * -0x11 + -6])) && (v94 == *(&mut v60[v67 * -0x11 + -5] as *mut u8))) {
                      if v94 & 1 != 0 { // branch-flip
                        if v79 == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64) && v96 == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut i64) {
// label_105072a4c:
                          if (v95 == v60[v67 * -0x11 + -7] && (v12 == *((v60 as i64 + v67 * -0x88 + -0x87) as *mut u8))) {
                            /* kuna: unstructured goto to label_105072b90 */ panic!("kuna: unstructured goto to label_105072b90");
                          }
                        }
                      }
                      else if (v158 == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut i64) && CONCAT17(v160,v159) == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64)) && v161 == *((v60 as i64 + v67 * -0x88 + -0x17) as *mut i32) {
                        /* kuna: unstructured goto to label_105072a4c */ panic!("kuna: unstructured goto to label_105072a4c");
                      }
                    }
                  }
                }
              }
            }
// label_105072830:
            v49 = v49 - 1 & v49;
            if !(v49 != 0) {
              break;
            }
          }
        }
// label_105072aa4:
        loop {
          v101 = ((v97 as u64) >> 8) as u8;
          v104 = ((v97 as u64) >> 0x10) as u8;
          v106 = ((v97 as u64) >> 0x18) as u8;
          v108 = ((v97 as u64) >> 0x20) as u8;
          v110 = ((v97 as u64) >> 0x28) as u8;
          v112 = ((v97 as u64) >> 0x30) as u8;
          v49 = v118;
          if v65 {
            break;
          }
          v49 = CONCAT17(-(v97 < 0),CONCAT16(-(v112 < b'\0'),CONCAT15(-(v110 < b'\0'),CONCAT14(-(v108 < b'\0'),CONCAT13(-(v106 < b'\0'),CONCAT12(-(v104 < b'\0'),CONCAT11(-(v101 < b'\0'),-((v97 as u8) < b'\0'))))))));
          if v49 != 0 {
            v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
            v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
            v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
            v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
            v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
            v49 = v66 + ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) & v46;
            /* kuna: unstructured goto to label_105072acc */ panic!("kuna: unstructured goto to label_105072acc");
          }
          v65 = 0;
// label_105072af0:
          v62 += 8;
          v66 = v62 + v66 & v46;
          v97 = *((v60 as i64 + v66) as *mut i64);
          v49 = CONCAT17(-(((v97 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v97 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v97 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v97 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v97 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v97 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v97 as u64) >> 8) as u8 == v56),-(v97 as u8 == v56)))))))) & 0x8080808080808080;
          if v49 != 0 {
            /* kuna: unstructured goto to label_105072734 */ panic!("kuna: unstructured goto to label_105072734");
          }
        }
// label_105072acc:
        if NEON_umaxv(CONCAT17(-(((v97 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(v112 == 0xff),CONCAT15(-(v110 == 0xff),CONCAT14(-(v108 == 0xff),CONCAT13(-(v106 == 0xff),CONCAT12(-(v104 == 0xff),CONCAT11(-(v101 == 0xff),-(v97 as u8 == 0xff)))))))),1) & 1 == 0 {
          v65 = 1;
          v118 = v49;
          /* kuna: unstructured goto to label_105072af0 */ panic!("kuna: unstructured goto to label_105072af0");
        }
        v66 = *((v60 as i64 + v49) as *mut u8) as u64;
        if b'\0' <= *((v60 as i64 + v49) as *mut u8) {
          v62 = *v60;
          v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
          v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
          v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
          v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
          v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
          v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
          v49 = (LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3;
          v66 = *((v60 as i64 + v49) as *mut u8) as u64;
        }
        *((v60 as i64 + v49) as *mut u8) = v48 >> 1;
        *((v60 as i64 + (v49 - 8 & v46) + 8) as *mut u8) = v48 >> 1;
        *((a0 + 0x1700) as *mut u64) = *((a0 + 0x1700) as *mut i64) - (v66 & 1);
        *((a0 + 0x1708) as *mut i64) = *((a0 + 0x1708) as *mut i64) + 1;
        v60[v49 * -0x11 + -0x11] = CONCAT62(v137,CONCAT11(v136,v35));
        v60[v49 * -0x11 + -0x10] = CONCAT35(v139 as [u8; 3],CONCAT41(v138,v37));
        v60[v49 * -0x11 + -0xf] = CONCAT35(v141 as [u8; 3],CONCAT41(v140,v139._3_1_));
        v60[v49 * -0x11 + -0xe] = CONCAT71(v142,v141._3_1_);
        v60[v49 * -0x11 + -9] = CONCAT35(v153,CONCAT41(v152,v151));
        v60[v49 * -0x11 + -8] = CONCAT44(v155,v154);
        v60[v49 * -0x11 + -0xb] = CONCAT35(v149 as [u8; 3],CONCAT41(v148,v147));
        v60[v49 * -0x11 + -10] = CONCAT71(v150,v149._3_1_);
        v60[v49 * -0x11 + -0xd] = CONCAT35(v145 as [u8; 3],CONCAT41(v144,v143));
        v60[v49 * -0x11 + -0xc] = CONCAT71(v146,v145._3_1_);
        v17._1_8_ = v158;
        v17[0] = v157;
        v17._9_7_ = v159;
        v19._1_4_ = v161;
        v19[0] = v160;
        v19._5_4_ = v162;
        v19._9_7_ = v163;
        *(&mut v60[v49 * -0x11 + -7] as *mut [u8; 16]) = v156._0_16_;
        v60[v49 * -0x11 + -1] = CONCAT44(v165,v164);
        *(&mut v60[v49 * -0x11 + -3] as *mut [u8; 16]) = v19._0_16_;
        *(&mut v60[v49 * -0x11 + -5] as *mut [u8; 16]) = v17._0_16_;
// label_105072b90:
        v195._4_4_ = ((v195 as u64) >> 0x20) as u32 & 0xffffff00;
        v195 = CONCAT44(v195._4_4_,1);
        v137 = 0;
        v136 = 0;
        v35 = 0;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v32,&mut v35);
        v29 = v137;
        v62 = CONCAT62(v137,CONCAT11(v136,v35));
        if *((a0 + 0x1700) as *mut i64) == 0 {
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(a0 + 0x16f0,1,a0 + 0x1710,1);
        }
        v56 = v187;
        v31 = v184;
        v94 = v177;
        v61 = v173;
        v92 = v169;
        v12 = v166;
        v58 = v32;
        v65 = 0;
        v59 = 0;
        v49 = (v29 >> 0x2b) as u64 | v62 << 5;
        v60 = *((a0 + 0x16f0) as *mut *mut i64);
        v46 = *((a0 + 0x16f8) as *mut u64);
        v49 = ((v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0) ^ 1) * 0x517cc1b727220a95;
        v48 = (v49 >> 0x38) as u8;
        v57 = v48 >> 1;
        v27 = v193 >> 0x18;
        v79 = CONCAT17(v191,v190);
        v78 = CONCAT17(v189,v188);
        v71 = v186._8_8_;
        v95 = v186._0_8_;
        v69 = CONCAT71(v172,v171._3_1_);
        v76 = CONCAT17(v177,v176);
        v74 = CONCAT44(v175,v174);
        v62 = CONCAT71(v168,v34);
        v50 = CONCAT17(v173,v172);
        v99 = CONCAT44(v171,v170);
        v28 = v175 >> 0x18;
        v77 = CONCAT17(v181,v180);
        v120 = CONCAT44(v179,v178);
        loop {
          v49 &= v46;
          v96 = *((v60 as i64 + v49) as *mut i64);
          v93 = v96 as u8;
          v100 = ((v96 as u64) >> 8) as u8;
          v103 = ((v96 as u64) >> 0x10) as u8;
          v105 = ((v96 as u64) >> 0x18) as u8;
          v107 = ((v96 as u64) >> 0x20) as u8;
          v109 = ((v96 as u64) >> 0x28) as u8;
          v111 = ((v96 as u64) >> 0x30) as u8;
          v113 = ((v96 as u64) >> 0x38) as u8;
          v66 = CONCAT17(-(v113 == v57),CONCAT16(-(v111 == v57),CONCAT15(-(v109 == v57),CONCAT14(-(v107 == v57),CONCAT13(-(v105 == v57),CONCAT12(-(v103 == v57),CONCAT11(-(v100 == v57),-(v93 == v57)))))))) & 0x8080808080808080;
          if v66 != 0 {
            break;
          }
// label_105072290:
          v66 = v118;
          if v65 {
// label_1050722b8:
            if NEON_umaxv(CONCAT17(-(v113 == 0xff),CONCAT16(-(v111 == 0xff),CONCAT15(-(v109 == 0xff),CONCAT14(-(v107 == 0xff),CONCAT13(-(v105 == 0xff),CONCAT12(-(v103 == 0xff),CONCAT11(-(v100 == 0xff),-(v93 == 0xff)))))))),1) & 1 != 0 {
              v49 = *((v60 as i64 + v66) as *mut u8) as u64;
              if b'\0' <= *((v60 as i64 + v66) as *mut u8) {
                v62 = *v60;
                v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
                v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
                v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
                v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
                v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
                v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
                v66 = (LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3;
                v49 = *((v60 as i64 + v66) as *mut u8) as u64;
              }
              v48 >>= 1;
              *((v60 as i64 + v66) as *mut u8) = v48;
              *((v60 as i64 + (v66 - 8 & v46) + 8) as *mut u8) = v48;
              *((a0 + 0x1700) as *mut u64) = *((a0 + 0x1700) as *mut i64) - (v49 & 1);
              *((a0 + 0x1708) as *mut i64) = *((a0 + 0x1708) as *mut i64) + 1;
              v60[v66 * -0x11 + -0x11] = CONCAT62(v167,CONCAT11(v166,v32));
              v60[v66 * -0x11 + -0x10] = CONCAT71(v168,v34);
              v60[v66 * -0x11 + -0xf] = CONCAT35(v171 as [u8; 3],CONCAT41(v170,v169));
              v60[v66 * -0x11 + -0xe] = CONCAT71(v172,v171._3_1_);
              v60[v66 * -0x11 + -9] = CONCAT35(v183,CONCAT41(v182,v181));
              v60[v66 * -0x11 + -8] = CONCAT44(v185,v184);
              v60[v66 * -0x11 + -0xb] = CONCAT35(v179 as [u8; 3],CONCAT41(v178,v177));
              v60[v66 * -0x11 + -10] = CONCAT71(v180,v179._3_1_);
              v60[v66 * -0x11 + -0xd] = CONCAT35(v175 as [u8; 3],CONCAT41(v174,v173));
              v60[v66 * -0x11 + -0xc] = CONCAT71(v176,v175._3_1_);
              v21._1_7_ = v188;
              v21[0] = v187;
              v21[8] = v189;
              v21._9_7_ = v190;
              v23._1_4_ = v192;
              v23[0] = v191;
              v23._5_4_ = v193;
              v23._9_7_ = v194;
              *(&mut v60[v66 * -0x11 + -7] as *mut [u8; 16]) = v186._0_16_;
              v60[v66 * -0x11 + -1] = v195;
              *(&mut v60[v66 * -0x11 + -3] as *mut [u8; 16]) = v23._0_16_;
              *(&mut v60[v66 * -0x11 + -5] as *mut [u8; 16]) = v21._0_16_;
              /* kuna: unstructured goto to label_1050725ec */ panic!("kuna: unstructured goto to label_1050725ec");
            }
            v65 = 1;
            v118 = v66;
          }
          else {
            v66 = CONCAT17(-(v96 < 0),CONCAT16(-((v111 as u8) < b'\0'),CONCAT15(-((v109 as u8) < b'\0'),CONCAT14(-((v107 as u8) < b'\0'),CONCAT13(-((v105 as u8) < b'\0'),CONCAT12(-((v103 as u8) < b'\0'),CONCAT11(-((v100 as u8) < b'\0'),-((v93 as u8) < b'\0'))))))));
            if v66 != 0 {
              v66 = (v66 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v66 & 0x5555555555555555) << 1;
              v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
              v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
              v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
              v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
              v66 = v49 + ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) & v46;
              /* kuna: unstructured goto to label_1050722b8 */ panic!("kuna: unstructured goto to label_1050722b8");
            }
            v65 = 0;
          }
          v59 += 8;
          v49 = v59 + v49;
        }
        if v58 == 2 {
          loop {
            v67 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
            v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
            v67 = v49 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46;
            if ((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) & 1 == 0 && (*(&mut v60[v67 * -0x11 + -1] as *mut i32) == 1)) && ((*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) == 0x2 && ((v92 != 2) != (*(&mut v60[v67 * -0x11 + -0xf] as *mut u8) == 2))))) {
              if v92 != 2 { // branch-flip
                if v62 == v60[v67 * -0x11 + -0x10] && v92 == *(&mut v60[v67 * -0x11 + -0xf] as *mut u8) {
                  if v92 & 1 != 0 { // branch-flip
                    if v50 == *((v60 as i64 + v67 * -0x88 + -0x6f) as *mut i64) && v99 == *((v60 as i64 + v67 * -0x88 + -0x77) as *mut i64) {
// label_105072474:
                      if ((v31 == *(&mut v60[v67 * -0x11 + -8] as *mut i32) && (v60[v67 * -0x11 + -0xc] == v28 as u64 | v76 << 8)) && (*(&mut v60[v67 * -0x11 + -0xb] as *mut u8) == v94)) {
                        if v94 & 1 != 0 { // branch-flip
                          if v77 == *((v60 as i64 + v67 * -0x88 + -0x4f) as *mut i64) && v120 == *((v60 as i64 + v67 * -0x88 + -0x57) as *mut u64) {
                            /* kuna: unstructured goto to label_105072388 */ panic!("kuna: unstructured goto to label_105072388");
                          }
                        }
                        else if (CONCAT44(v179,v178) == *((v60 as i64 + v67 * -0x88 + -0x57) as *mut i64) && CONCAT17(v181,v180) == *((v60 as i64 + v67 * -0x88 + -0x4f) as *mut i64)) && v182 == *((v60 as i64 + v67 * -0x88 + -0x47) as *mut i32) {
                          /* kuna: unstructured goto to label_105072388 */ panic!("kuna: unstructured goto to label_105072388");
                        }
                      }
                    }
                  }
                  else if (CONCAT44(v171,v170) == *((v60 as i64 + v67 * -0x88 + -0x77) as *mut i64) && CONCAT17(v173,v172) == *((v60 as i64 + v67 * -0x88 + -0x6f) as *mut i64)) && v174 == *((v60 as i64 + v67 * -0x88 + -0x67) as *mut i32) {
                    /* kuna: unstructured goto to label_105072474 */ panic!("kuna: unstructured goto to label_105072474");
                  }
                }
              }
              else if (v61 == 2) == (*(&mut v60[v67 * -0x11 + -0xd] as *mut u8) == 2) {
                if v61 != 2 { // branch-flip
                  if v69 == v60[v67 * -0x11 + -0xe] && v61 == *(&mut v60[v67 * -0x11 + -0xd] as *mut u8) & 1 {
                    if v61 & 1 != 0 {
                      /* kuna: unstructured goto to label_105072374 */ panic!("kuna: unstructured goto to label_105072374");
                    }
                    if (CONCAT44(v175,v174) != *((v60 as i64 + v67 * -0x88 + -0x67) as *mut i64) || CONCAT17(v177,v176) != *((v60 as i64 + v67 * -0x88 + -0x5f) as *mut i64)) || v178 != *((v60 as i64 + v67 * -0x88 + -0x57) as *mut i32) {
                      /* kuna: unstructured goto to label_1050722e8 */ panic!("kuna: unstructured goto to label_1050722e8");
                    }
                    /* kuna: unstructured goto to label_105072388 */ panic!("kuna: unstructured goto to label_105072388");
                  }
                }
                else {
// label_105072374:
                  if v76 == *((v60 as i64 + v67 * -0x88 + -0x5f) as *mut i64) && v74 == *((v60 as i64 + v67 * -0x88 + -0x67) as *mut i64) {
// label_105072388:
                    if ((v27 == *(&mut v60[v67 * -0x11 + -2] as *mut u8) && (v71 == v60[v67 * -0x11 + -6])) && (v56 == *(&mut v60[v67 * -0x11 + -5] as *mut u8))) {
                      if v56 & 1 != 0 { // branch-flip
                        if v79 == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64) && v78 == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut i64) {
// label_105072508:
                          if (v95 == v60[v67 * -0x11 + -7] && (v12 == *((v60 as i64 + v67 * -0x88 + -0x87) as *mut u8))) {
                            /* kuna: unstructured goto to label_1050725ec */ panic!("kuna: unstructured goto to label_1050725ec");
                          }
                        }
                      }
                      else if (CONCAT17(v189,v188) == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut i64) && CONCAT17(v191,v190) == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64)) && v192 == *((v60 as i64 + v67 * -0x88 + -0x17) as *mut i32) {
                        /* kuna: unstructured goto to label_105072508 */ panic!("kuna: unstructured goto to label_105072508");
                      }
                    }
                  }
                }
              }
            }
// label_1050722e8:
            v66 = v66 - 1 & v66;
            if !(v66 != 0) {
              break;
            }
          }
          /* kuna: unstructured goto to label_105072290 */ panic!("kuna: unstructured goto to label_105072290");
        }
        while  {
          v67 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
          v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
          v67 = v49 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46;
          ((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) & 1 != 0 || (*(&mut v60[v67 * -0x11 + -1] as *mut i32) != 1)) || (*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) != v58))
        } {
// label_105072284:
          v66 = v66 - 1 & v66;
          if v66 == 0 {
            /* kuna: unstructured goto to label_105072290 */ panic!("kuna: unstructured goto to label_105072290");
          }
        }
        v119 = CONCAT44(v119._4_4_,v27);
        if __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v34,&mut v60[v67 * -0x11 + -0x10]) & 1 == 0 {
          /* kuna: unstructured goto to label_105072284 */ panic!("kuna: unstructured goto to label_105072284");
        }
// label_1050725ec:
        if v121 == &mut v68[v73 * 0x10] {
          break;
        }
      }
    }
    if v64 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v64 << 7,8);
    }
    if v98 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v98 * 0x98,8);
    }
// label_105072d1c:
    if v44 == 2 {
      if v39 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v39,1);
      }
      /* kuna: unstructured goto to label_1050718d4 */ panic!("kuna: unstructured goto to label_1050718d4");
    }
    v132 = v126;
    v133 = v127;
    v135 = v129;
    v134 = v128;
    v130 = v124;
    v131 = v125;
    v121 = &mut v5[v9 * 0x10];
    if v44 != 1 {
      /* kuna: unstructured goto to label_105073358 */ panic!("kuna: unstructured goto to label_105073358");
    }
    if v9 == 0 {
      /* kuna: unstructured goto to label_105073144 */ panic!("kuna: unstructured goto to label_105073144");
    }
    v68 = v5;
// label_105072e5c:
    v95 = *v68;
    v71 = v68[2];
    v84 = v68[4];
    v85 = v68[6];
    v175._0_3_ = ((v84 as u64) >> 0x28) as [u8; 3];
    v174 = ((v84 as u64) >> 8) as i32;
    v173 = v84 as u8;
    v176 = ((v68[5] as u64) >> 8) as [u8; 7];
    v175._3_1_ = v68[5] as u8;
    v179._0_3_ = ((v85 as u64) >> 0x28) as [u8; 3];
    v178 = ((v85 as u64) >> 8) as i32;
    v177 = v85 as u8;
    v180 = ((v68[7] as u64) >> 8) as [u8; 7];
    v179._3_1_ = v68[7] as u8;
    v167 = ((v95 as u64) >> 0x10) as [u8; 6];
    v166 = ((v95 as u64) >> 8) as u8;
    v32 = v95 as u8;
    v168 = ((v68[1] as u64) >> 8) as [u8; 7];
    v34 = v68[1] as u8;
    v171._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
    v170 = ((v71 as u64) >> 8) as i32;
    v169 = v71 as u8;
    v172 = ((v68[3] as u64) >> 8) as [u8; 7];
    v171._3_1_ = v68[3] as u8;
    v75._0_16_ = *(&mut v68[8] as *mut [u8; 16]);
    v186._0_16_ = *(&mut v68[10] as *mut [u8; 16]);
    v17._0_16_ = *(&mut v68[0xc] as *mut [u8; 16]);
    v19._0_16_ = *(&mut v68[0xe] as *mut [u8; 16]);
    v190 = SUB167(v17._0_16_,9);
    v189 = SUB161(v17._0_16_,8);
    v188 = SUB167(v17._0_16_,1);
    v187 = SUB161(v17._0_16_,0);
    v194 = SUB167(v19._0_16_,9);
    v193 = SUB164(v19._0_16_,5);
    v192 = SUB164(v19._0_16_,1);
    v191 = SUB161(v19._0_16_,0);
    v185 = SUB164(v75._0_16_,0xc);
    v184 = SUB164(v75._0_16_,8);
    v183 = SUB163(v75._0_16_,5);
    v182 = SUB164(v75._0_16_,1);
    v181 = SUB161(v75._0_16_,0);
    v137 = 0;
    v136 = 0;
    v35 = 0;
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v32,&mut v35);
    v29 = v137;
    v49 = CONCAT62(v137,CONCAT11(v136,v35));
    if *((a0 + 0x1640) as *mut i64) == 0 {
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorjEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_jINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECsd3o7nXBhynO_6thread(a0 + 0x1630,1,a0 + 0x1650,1);
    }
    v92 = v187;
    v12 = v166;
    v58 = v32;
    v60 = *((a0 + 0x1630) as *mut *mut i64);
    v46 = *((a0 + 0x1638) as *mut u64);
    v48 = (v29 >> 0x28) as u8;
    v61 = v48 >> 1;
    if v32 != 2 {
      v65 = 0;
      v62 = 0;
      loop {
        v49 &= v46;
        v59 = *((v60 as i64 + v49) as *mut i64);
        v92 = v59 as u8;
        v94 = ((v59 as u64) >> 8) as u8;
        v56 = ((v59 as u64) >> 0x10) as u8;
        v57 = ((v59 as u64) >> 0x18) as u8;
        v93 = ((v59 as u64) >> 0x20) as u8;
        v100 = ((v59 as u64) >> 0x28) as u8;
        v103 = ((v59 as u64) >> 0x30) as u8;
        v105 = ((v59 as u64) >> 0x38) as u8;
        v66 = CONCAT17(-(v105 == v61),CONCAT16(-(v103 == v61),CONCAT15(-(v100 == v61),CONCAT14(-(v93 == v61),CONCAT13(-(v57 == v61),CONCAT12(-(v56 == v61),CONCAT11(-(v94 == v61),-(v92 == v61)))))))) & 0x8080808080808080;
        while v66 != 0 {
          v67 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
          v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
          v63 = &mut v60[(v49 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46) * -0x11];
          if (*(&mut v63[-0x11] as *mut u8) == v58 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v34,&mut v63[-0x10]) & 1 != 0)) {
            /* kuna: unstructured goto to label_105073108 */ panic!("kuna: unstructured goto to label_105073108");
          }
          v66 = v66 - 1 & v66;
        }
        v66 = v120;
        if v65 {
// label_105072e2c:
          if NEON_umaxv(CONCAT17(-(v105 == 0xff),CONCAT16(-(v103 == 0xff),CONCAT15(-(v100 == 0xff),CONCAT14(-(v93 == 0xff),CONCAT13(-(v57 == 0xff),CONCAT12(-(v56 == 0xff),CONCAT11(-(v94 == 0xff),-(v92 == 0xff)))))))),1) & 1 != 0 {
            /* kuna: unstructured goto to label_10507309c */ panic!("kuna: unstructured goto to label_10507309c");
          }
          v65 = 1;
          v120 = v66;
        }
        else {
          v66 = CONCAT17(-(v59 < 0),CONCAT16(-((v103 as u8) < b'\0'),CONCAT15(-((v100 as u8) < b'\0'),CONCAT14(-((v93 as u8) < b'\0'),CONCAT13(-((v57 as u8) < b'\0'),CONCAT12(-((v56 as u8) < b'\0'),CONCAT11(-((v94 as u8) < b'\0'),-((v92 as u8) < b'\0'))))))));
          if v66 != 0 {
            v66 = (v66 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v66 & 0x5555555555555555) << 1;
            v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
            v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
            v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
            v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
            v66 = v49 + ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) & v46;
            /* kuna: unstructured goto to label_105072e2c */ panic!("kuna: unstructured goto to label_105072e2c");
          }
          v65 = 0;
        }
        v62 += 8;
        v49 = v62 + v49;
      }
    }
    v65 = 0;
    v62 = 0;
    v27 = v193 >> 0x18;
    v99 = CONCAT17(v191,v190);
    v59 = CONCAT17(v189,v188);
    v71 = v186._8_8_;
    v95 = v186._0_8_;
    v49 &= v46;
    v98 = *((v60 as i64 + v49) as *mut i64);
    v66 = CONCAT17(-(((v98 as u64) >> 0x38) as u8 == v61),CONCAT16(-(((v98 as u64) >> 0x30) as u8 == v61),CONCAT15(-(((v98 as u64) >> 0x28) as u8 == v61),CONCAT14(-(((v98 as u64) >> 0x20) as u8 == v61),CONCAT13(-(((v98 as u64) >> 0x18) as u8 == v61),CONCAT12(-(((v98 as u64) >> 0x10) as u8 == v61),CONCAT11(-(((v98 as u64) >> 8) as u8 == v61),-(v98 as u8 == v61))))))));
    loop {
      v66 &= 0x8080808080808080;
      while v66 != 0 {
        v67 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
        v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
        v63 = &mut v60[(v49 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46) * -0x11];
        if (((*(&mut v63[-0x11] as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v34,&mut v63[-0x10]) != 0)) && (v27 == *(&mut v63[-2] as *mut u8))) && ((v71 == v63[-6] && (v92 == *(&mut v63[-5] as *mut u8))))) {
          if v92 & 1 != 0 { // branch-flip
            if v99 == *((v63 as i64 + -0x1f) as *mut i64) && v59 == *((v63 as i64 + -0x27) as *mut i64) {
// label_105073034:
              if (v95 == v63[-7] && (v12 == *((v63 as i64 + -0x87) as *mut u8))) {
                /* kuna: unstructured goto to label_105073108 */ panic!("kuna: unstructured goto to label_105073108");
              }
            }
          }
          else if (CONCAT17(v189,v188) == *((v63 as i64 + -0x27) as *mut i64) && CONCAT17(v191,v190) == *((v63 as i64 + -0x1f) as *mut i64)) && v192 == *((v63 as i64 + -0x17) as *mut i32) {
            /* kuna: unstructured goto to label_105073034 */ panic!("kuna: unstructured goto to label_105073034");
          }
        }
        v66 = v66 - 1 & v66;
      }
      v102 = ((v98 as u64) >> 8) as u8;
      v101 = ((v98 as u64) >> 0x10) as u8;
      v104 = ((v98 as u64) >> 0x18) as u8;
      v106 = ((v98 as u64) >> 0x20) as u8;
      v108 = ((v98 as u64) >> 0x28) as u8;
      v110 = ((v98 as u64) >> 0x30) as u8;
      if v65 {
// label_105073080:
        if NEON_umaxv(CONCAT17(-(((v98 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(v110 == 0xff),CONCAT15(-(v108 == 0xff),CONCAT14(-(v106 == 0xff),CONCAT13(-(v104 == 0xff),CONCAT12(-(v101 == 0xff),CONCAT11(-(v102 == 0xff),-(v98 as u8 == 0xff)))))))),1) & 1 != 0 {
          /* kuna: unstructured goto to label_105073094 */ panic!("kuna: unstructured goto to label_105073094");
        }
        v65 = 1;
      }
      else {
        v66 = CONCAT17(-(v98 < 0),CONCAT16(-(v110 < b'\0'),CONCAT15(-(v108 < b'\0'),CONCAT14(-(v106 < b'\0'),CONCAT13(-(v104 < b'\0'),CONCAT12(-(v101 < b'\0'),CONCAT11(-(v102 < b'\0'),-((v98 as u8) < b'\0'))))))));
        if v66 != 0 {
          v66 = (v66 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v66 & 0x5555555555555555) << 1;
          v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
          v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
          v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
          v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
          v120 = v49 + ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) & v46;
          /* kuna: unstructured goto to label_105073080 */ panic!("kuna: unstructured goto to label_105073080");
        }
        v65 = 0;
      }
      v62 += 8;
      v49 = v62 + v49 & v46;
      v98 = *((v60 as i64 + v49) as *mut i64);
      v66 = CONCAT17(-(((v98 as u64) >> 0x38) as u8 == v61),CONCAT16(-(((v98 as u64) >> 0x30) as u8 == v61),CONCAT15(-(((v98 as u64) >> 0x28) as u8 == v61),CONCAT14(-(((v98 as u64) >> 0x20) as u8 == v61),CONCAT13(-(((v98 as u64) >> 0x18) as u8 == v61),CONCAT12(-(((v98 as u64) >> 0x10) as u8 == v61),CONCAT11(-(((v98 as u64) >> 8) as u8 == v61),-(v98 as u8 == v61))))))));
    }
  }
  /* kuna: unstructured goto to label_105073cd8 */ panic!("kuna: unstructured goto to label_105073cd8");
// label_105071a30:
  if NEON_umaxv(CONCAT17(-(((v95 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v95 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v95 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v95 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v95 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v95 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v95 as u64) >> 8) as u8 == 0xff),-(v95 as u8 == 0xff)))))))),1) & 1 == 0 {
    v62 += 8;
    v46 = v46 + v62 & v66;
    v95 = *((v59 + v46) as *mut u64);
    v49 = CONCAT17(-(((v95 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v95 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v95 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v95 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v95 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v95 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v95 as u64) >> 8) as u8 == v48),-(v95 as u8 == v48)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_1050719e4 */ panic!("kuna: unstructured goto to label_1050719e4");
  }
  /* kuna: unstructured goto to label_105072d1c */ panic!("kuna: unstructured goto to label_105072d1c");
// label_105071c30:
  if NEON_umaxv(CONCAT17(-(SUB161(v75._0_16_,7) == 0xff),CONCAT16(-(SUB161(v75._0_16_,6) == 0xff),CONCAT15(-(SUB161(v75._0_16_,5) == 0xff),CONCAT14(-(SUB161(v75._0_16_,4) == 0xff),CONCAT13(-(SUB161(v75._0_16_,3) == 0xff),CONCAT12(-(SUB161(v75._0_16_,2) == 0xff),CONCAT11(-(SUB161(v75._0_16_,1) == 0xff),-(SUB161(v75._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
    v62 += 8;
    v46 = v46 + v62 & v67;
    v75._0_8_ = *((v99 + v46) as *mut u64);
    v75._8_8_ = 0;
    v49 = CONCAT17(-((v75._0_8_ >> 0x38) as u8 == v48),CONCAT16(-((v75._0_8_ >> 0x30) as u8 == v48),CONCAT15(-((v75._0_8_ >> 0x28) as u8 == v48),CONCAT14(-((v75._0_8_ >> 0x20) as u8 == v48),CONCAT13(-((v75._0_8_ >> 0x18) as u8 == v48),CONCAT12(-((v75._0_8_ >> 0x10) as u8 == v48),CONCAT11(-((v75._0_8_ >> 8) as u8 == v48),-(v75._0_8_ as u8 == v48)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_105071c00 */ panic!("kuna: unstructured goto to label_105071c00");
  }
  /* kuna: unstructured goto to label_105072158 */ panic!("kuna: unstructured goto to label_105072158");
// label_105073094:
  v66 = v120;
// label_10507309c:
  v49 = *((v60 as i64 + v66) as *mut u8) as u64;
  if b'\0' <= *((v60 as i64 + v66) as *mut u8) {
    v62 = *v60;
    v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
    v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
    v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
    v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
    v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
    v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
    v66 = (LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3;
    v49 = *((v60 as i64 + v66) as *mut u8) as u64;
  }
  *((v60 as i64 + v66) as *mut u8) = v48 >> 1;
  *((v60 as i64 + (v66 - 8 & v46) + 8) as *mut u8) = v48 >> 1;
  *((a0 + 0x1640) as *mut u64) = *((a0 + 0x1640) as *mut i64) - (v49 & 1);
  *((a0 + 0x1648) as *mut i64) = *((a0 + 0x1648) as *mut i64) + 1;
  v63 = &mut v60[v66 * -0x11];
  v63[-0x11] = CONCAT62(v167,CONCAT11(v166,v32));
  v63[-0x10] = CONCAT71(v168,v34);
  v63[-0xb] = CONCAT35(v179 as [u8; 3],CONCAT41(v178,v177));
  v63[-10] = CONCAT71(v180,v179._3_1_);
  v63[-0xd] = CONCAT35(v175 as [u8; 3],CONCAT41(v174,v173));
  v63[-0xc] = CONCAT71(v176,v175._3_1_);
  v63[-0xf] = CONCAT35(v171 as [u8; 3],CONCAT41(v170,v169));
  v63[-0xe] = CONCAT71(v172,v171._3_1_);
  v24._1_4_ = v192;
  v24[0] = v191;
  v24._5_4_ = v193;
  v24._9_7_ = v194;
  v63[-9] = CONCAT35(v183,CONCAT41(v182,v181));
  v63[-8] = CONCAT44(v185,v184);
  *(&mut v63[-3] as *mut [u8; 16]) = v24._0_16_;
  v63[-5] = CONCAT71(v188,v187);
  v63[-4] = CONCAT71(v190,v189);
  *(&mut v63[-7] as *mut [u8; 16]) = v186._0_16_;
// label_105073108:
  v68 = &mut v68[0x10];
  v63[-1] = v4;
  if v68 == v121 {
    /* kuna: unstructured goto to label_105073144 */ panic!("kuna: unstructured goto to label_105073144");
  }
  /* kuna: unstructured goto to label_105072e5c */ panic!("kuna: unstructured goto to label_105072e5c");
// label_105073144:
  if v45 != 0 {
    v62 = 0;
    v67 = v4 * 0x517cc1b727220a95;
    v66 = *((a0 + 0x1658) as *mut u64);
    v60 = *((a0 + 0x1650) as *mut *mut i64);
    v48 = (v67 >> 0x38) as u8;
    v58 = v48 >> 1;
    v46 = v67 & v66;
    v83._0_8_ = *((v60 as i64 + v46) as *mut u64);
    v83._8_8_ = 0;
    v49 = CONCAT17(-((v83._0_8_ >> 0x38) as u8 == v58),CONCAT16(-((v83._0_8_ >> 0x30) as u8 == v58),CONCAT15(-((v83._0_8_ >> 0x28) as u8 == v58),CONCAT14(-((v83._0_8_ >> 0x20) as u8 == v58),CONCAT13(-((v83._0_8_ >> 0x18) as u8 == v58),CONCAT12(-((v83._0_8_ >> 0x10) as u8 == v58),CONCAT11(-((v83._0_8_ >> 8) as u8 == v58),-(v83._0_8_ as u8 == v58)))))))) & 0x8080808080808080;
    loop {
      if v49 == 0 {
// label_1050731c0:
        if NEON_umaxv(CONCAT17(-(SUB161(v83._0_16_,7) == 0xff),CONCAT16(-(SUB161(v83._0_16_,6) == 0xff),CONCAT15(-(SUB161(v83._0_16_,5) == 0xff),CONCAT14(-(SUB161(v83._0_16_,4) == 0xff),CONCAT13(-(SUB161(v83._0_16_,3) == 0xff),CONCAT12(-(SUB161(v83._0_16_,2) == 0xff),CONCAT11(-(SUB161(v83._0_16_,1) == 0xff),-(SUB161(v83._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          /* kuna: unstructured goto to label_1050731d4 */ panic!("kuna: unstructured goto to label_1050731d4");
        }
        if *((a0 + 0x1660) as *mut i64) != 0 { // branch-flip
          v67 = v66 & v67;
          v62 = *((v60 as i64 + v67) as *mut i64);
          v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
        }
        else {
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTjINtNtCshxvaOLs88l5_5alloc3vec3VecNtCs4f27QHmVCtk_11comment_set9CommentIdEEE14reserve_rehashNCINvNtB8_3map11make_hasherjBR_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECsd3o7nXBhynO_6thread(a0 + 0x1650,1,a0 + 0x1670,1);
          v60 = *((a0 + 0x1650) as *mut *mut i64);
          v66 = *((a0 + 0x1658) as *mut u64);
          v67 = v66 & v67;
          v62 = *((v60 as i64 + v67) as *mut i64);
          v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
        }
        if v49 == 0 {
          v62 = 8;
          loop {
            v67 = v67 + v62 & v66;
            v59 = *((v60 as i64 + v67) as *mut i64);
            v49 = CONCAT17(-(v59 < 0),CONCAT16(-((((v59 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v59 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v59 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v59 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v59 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v59 as u64) >> 8) as u8) < b'\0'),-((v59 as u8) < b'\0'))))))));
            v62 += 8;
            if !(v49 == 0) {
              break;
            }
          }
        }
        v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
        v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
        v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
        v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
        v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
        v46 = v67 + ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) & v66;
        v49 = *((v60 as i64 + v46) as *mut u8) as u64;
        if b'\0' <= *((v60 as i64 + v46) as *mut u8) {
          v62 = *v60;
          v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
          v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
          v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
          v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
          v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
          v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
          v46 = (LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3;
          v49 = *((v60 as i64 + v46) as *mut u8) as u64;
        }
        *((v60 as i64 + v46) as *mut u8) = v48 >> 1;
        *((v60 as i64 + (v46 - 8 & v66) + 8) as *mut u8) = v48 >> 1;
        v63 = &mut v60[v46 * -4];
        v63[-4] = v4;
        v63[-3] = 0;
        v63[-2] = 8;
        v63[-1] = 0;
        v72._0_8_ = *((a0 + 0x1660) as *mut i64) - (v49 & 1);
        v72._8_8_ = *((a0 + 0x1668) as *mut i64) + 1;
        *((a0 + 0x1660) as *mut [u8; 16]) = v72._0_16_;
        /* kuna: unstructured goto to label_10507326c */ panic!("kuna: unstructured goto to label_10507326c");
      }
// label_105073190:
      v13 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v63 = &mut v60[(v46 + ((LZCOUNT(v13 >> 0x20 | v13 << 0x20) as u64) >> 3) & v66) * -4];
      if v63[-4] == v4 {
        /* kuna: unstructured goto to label_10507326c */ panic!("kuna: unstructured goto to label_10507326c");
      }
      v49 = v49 - 1 & v49;
    }
  }
// label_105073358:
  v138 = ((v133 as [u8; 5]) >> 8) as u32;
  v37 = v133 as u8;
  v137 = ((v132 as u64) >> 0x10) as [u8; 6];
  v136 = ((v132 as u64) >> 8) as u8;
  v35 = v132 as u8;
  v140 = ((v135 as [u8; 5]) >> 8) as i32;
  v139 = CONCAT53(v135,v134) as u32;
  v48 = *((a0 + 0x1812) as *mut u8);
  if v48 <= 1 {
    v62 = *((a0 + 0x1813) as *mut i64);
    v59 = *((a0 + 0x181b) as *mut i64);
    v170 = *((a0 + 0x1823) as *mut i32);
    v169 = ((v59 as u64) >> 0x38) as u8;
    v168 = v59 as [u8; 7];
    v34 = ((v62 as u64) >> 0x38) as u8;
    v167 = ((v62 as u64) >> 8) as [u8; 6];
    v166 = v62 as u8;
    v32 = v48;
    if v35 == v48 {
      v26 = ((v132 as u64) >> 8) as [u8; 7]; // branch-flip
      if v48 & 1 != 0 {
        if CONCAT44(v139,v138) == v59 && CONCAT17(v37,v26) == v62 {
// label_1050733dc:
          __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector17set_segments_held(a0,v5,v9,1);
          /* kuna: unstructured goto to label_105073444 */ panic!("kuna: unstructured goto to label_105073444");
        }
      }
      else if (CONCAT17(v37,v26) == v62 && CONCAT44(v139,v138) == v59) && v140 == v170 {
        /* kuna: unstructured goto to label_1050733dc */ panic!("kuna: unstructured goto to label_1050733dc");
      }
    }
  }
  __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector17set_segments_held(a0,v5,v9,0);
// label_105073444:
  if (v42 != core::ptr::null_mut__ && (v9 != 0)) {
    v68 = v5;
    loop {
      v95 = *v68;
      v71 = v68[2];
      v84 = v68[4];
      v85 = v68[6];
      v175._0_3_ = ((v84 as u64) >> 0x28) as [u8; 3];
      v174 = ((v84 as u64) >> 8) as i32;
      v173 = v84 as u8;
      v176 = ((v68[5] as u64) >> 8) as [u8; 7];
      v175._3_1_ = v68[5] as u8;
      v179._0_3_ = ((v85 as u64) >> 0x28) as [u8; 3];
      v178 = ((v85 as u64) >> 8) as i32;
      v177 = v85 as u8;
      v180 = ((v68[7] as u64) >> 8) as [u8; 7];
      v179._3_1_ = v68[7] as u8;
      v167 = ((v95 as u64) >> 0x10) as [u8; 6];
      v166 = ((v95 as u64) >> 8) as u8;
      v32 = v95 as u8;
      v168 = ((v68[1] as u64) >> 8) as [u8; 7];
      v34 = v68[1] as u8;
      v171._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
      v170 = ((v71 as u64) >> 8) as i32;
      v169 = v71 as u8;
      v172 = ((v68[3] as u64) >> 8) as [u8; 7];
      v171._3_1_ = v68[3] as u8;
      v95 = v68[8];
      v186._0_16_ = *(&mut v68[10] as *mut [u8; 16]);
      v71 = v68[0xe];
      v188 = ((v68[0xc] as u64) >> 8) as [u8; 7];
      v187 = v68[0xc] as u8;
      v190 = ((v68[0xd] as u64) >> 8) as [u8; 7];
      v189 = v68[0xd] as u8;
      v193._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
      v192 = ((v71 as u64) >> 8) as i32;
      v191 = v71 as u8;
      v194 = ((v68[0xf] as u64) >> 8) as [u8; 7];
      v193._3_1_ = v68[0xf] as u8;
      v183 = ((v95 as u64) >> 0x28) as [u8; 3];
      v182 = ((v95 as u64) >> 8) as i32;
      v181 = v95 as u8;
      v185 = ((v68[9] as u64) >> 0x20) as u32;
      v184 = v68[9] as i32;
      v95 = v68[4];
      v71 = v68[6];
      v85 = *v68;
      v86 = v68[1];
      v84 = v68[2];
      v145._0_3_ = ((v95 as u64) >> 0x28) as [u8; 3];
      v144 = ((v95 as u64) >> 8) as i32;
      v143 = v95 as u8;
      v146 = ((v68[5] as u64) >> 8) as [u8; 7];
      v145._3_1_ = v68[5] as u8;
      v149._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
      v148 = ((v71 as u64) >> 8) as i32;
      v147 = v71 as u8;
      v150 = ((v68[7] as u64) >> 8) as [u8; 7];
      v149._3_1_ = v68[7] as u8;
      v137 = ((v85 as u64) >> 0x10) as [u8; 6];
      v136 = ((v85 as u64) >> 8) as u8;
      v35 = v85 as u8;
      v139._0_3_ = ((v86 as u64) >> 0x28) as [u8; 3];
      v138 = ((v86 as u64) >> 8) as u32;
      v37 = v86 as u8;
      v141._0_3_ = ((v84 as u64) >> 0x28) as [u8; 3];
      v140 = ((v84 as u64) >> 8) as i32;
      v139._3_1_ = v84 as u8;
      v142 = ((v68[3] as u64) >> 8) as [u8; 7];
      v141._3_1_ = v68[3] as u8;
      v75._0_16_ = *(&mut v68[8] as *mut [u8; 16]);
      v156._0_16_ = *(&mut v68[10] as *mut [u8; 16]);
      v17._0_16_ = *(&mut v68[0xc] as *mut [u8; 16]);
      v19._0_16_ = *(&mut v68[0xe] as *mut [u8; 16]);
      v159 = SUB167(v17._0_16_,9);
      v158 = SUB168(v17._0_16_,1);
      v157 = SUB161(v17._0_16_,0);
      v163 = SUB167(v19._0_16_,9);
      v162 = SUB164(v19._0_16_,5);
      v161 = SUB164(v19._0_16_,1);
      v160 = SUB161(v19._0_16_,0);
      v155 = SUB164(v75._0_16_,0xc);
      v154 = SUB164(v75._0_16_,8);
      v153 = SUB163(v75._0_16_,5);
      v152 = SUB164(v75._0_16_,1);
      v151 = SUB161(v75._0_16_,0);
      v165 = CONCAT31(v165._1_3_,1);
      v164 = 1;
      v36[0] = 0;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v35,v36);
      v49 = v36[0];
      if *((a0 + 0x1700) as *mut i64) == 0 {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(a0 + 0x16f0,1,a0 + 0x1710,1);
      }
      v99 = v158;
      v92 = v157;
      v12 = v136;
      v58 = v35;
      v65 = 0;
      v62 = 0;
      v49 = (v49 >> 0x3b | v49 << 5) ^ 1;
      v46 = ((v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0) ^ 1) * 0x517cc1b727220a95;
      v60 = *((a0 + 0x16f0) as *mut *mut i64);
      v66 = *((a0 + 0x16f8) as *mut u64);
      v48 = (v46 >> 0x38) as u8;
      v61 = v48 >> 1;
      v68 = &mut v68[0x10];
      v27 = v162 >> 0x18;
      v59 = CONCAT17(v160,v159);
      v71 = v156._8_8_;
      v95 = v156._0_8_;
      v46 &= v66;
      v98 = *((v60 as i64 + v46) as *mut i64);
      v49 = CONCAT17(-(((v98 as u64) >> 0x38) as u8 == v61),CONCAT16(-(((v98 as u64) >> 0x30) as u8 == v61),CONCAT15(-(((v98 as u64) >> 0x28) as u8 == v61),CONCAT14(-(((v98 as u64) >> 0x20) as u8 == v61),CONCAT13(-(((v98 as u64) >> 0x18) as u8 == v61),CONCAT12(-(((v98 as u64) >> 0x10) as u8 == v61),CONCAT11(-(((v98 as u64) >> 8) as u8 == v61),-(v98 as u8 == v61)))))))) & 0x8080808080808080;
      if v49 == 0 {
        /* kuna: unstructured goto to label_105073938 */ panic!("kuna: unstructured goto to label_105073938");
      }
// label_1050737bc:
      if v58 != 2 { // branch-flip
        loop {
          v67 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
          v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
          v67 = v46 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v66;
          if (((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) != b'\0' && (*(&mut v60[v67 * -0x11 + -1] as *mut i32) == 1)) && (*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) == v58)) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v37,&mut v60[v67 * -0x11 + -0x10]) & 1 != 0)) {
            /* kuna: unstructured goto to label_105073a24 */ panic!("kuna: unstructured goto to label_105073a24");
          }
          v49 = v49 - 1 & v49;
          if !(v49 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          v67 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
          v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
          v67 = v46 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v66;
          if ((((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) != b'\0' && (*(&mut v60[v67 * -0x11 + -1] as *mut i32) == 1)) && ((*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) == 0x2 && ((__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v37,&mut v60[v67 * -0x11 + -0x10]) != 0 && (v27 == *(&mut v60[v67 * -0x11 + -2] as *mut u8))))))) && (v71 == v60[v67 * -0x11 + -6])) && (v92 == *(&mut v60[v67 * -0x11 + -5] as *mut u8))) {
            if v92 & 1 != 0 { // branch-flip
              if v59 == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64) && v99 == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut i64) {
// label_10507389c:
                if (v95 == v60[v67 * -0x11 + -7] && (v12 == *((v60 as i64 + v67 * -0x88 + -0x87) as *mut u8))) {
                  /* kuna: unstructured goto to label_105073a24 */ panic!("kuna: unstructured goto to label_105073a24");
                }
              }
            }
            else if (v158 == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut i64) && CONCAT17(v160,v159) == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64)) && v161 == *((v60 as i64 + v67 * -0x88 + -0x17) as *mut i32) {
              /* kuna: unstructured goto to label_10507389c */ panic!("kuna: unstructured goto to label_10507389c");
            }
          }
          v49 = v49 - 1 & v49;
          if !(v49 != 0) {
            break;
          }
        }
      }
// label_105073938:
      loop {
        v102 = ((v98 as u64) >> 8) as u8;
        v101 = ((v98 as u64) >> 0x10) as u8;
        v104 = ((v98 as u64) >> 0x18) as u8;
        v106 = ((v98 as u64) >> 0x20) as u8;
        v108 = ((v98 as u64) >> 0x28) as u8;
        v110 = ((v98 as u64) >> 0x30) as u8;
        if v65 {
          break;
        }
        v49 = CONCAT17(-(v98 < 0),CONCAT16(-(v110 < b'\0'),CONCAT15(-(v108 < b'\0'),CONCAT14(-(v106 < b'\0'),CONCAT13(-(v104 < b'\0'),CONCAT12(-(v101 < b'\0'),CONCAT11(-(v102 < b'\0'),-((v98 as u8) < b'\0'))))))));
        if v49 != 0 {
          v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
          v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
          v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
          v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
          v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
          v119 = v46 + ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) & v66;
          /* kuna: unstructured goto to label_105073960 */ panic!("kuna: unstructured goto to label_105073960");
        }
        v65 = 0;
// label_105073980:
        v62 += 8;
        v46 = v62 + v46 & v66;
        v98 = *((v60 as i64 + v46) as *mut i64);
        v49 = CONCAT17(-(((v98 as u64) >> 0x38) as u8 == v61),CONCAT16(-(((v98 as u64) >> 0x30) as u8 == v61),CONCAT15(-(((v98 as u64) >> 0x28) as u8 == v61),CONCAT14(-(((v98 as u64) >> 0x20) as u8 == v61),CONCAT13(-(((v98 as u64) >> 0x18) as u8 == v61),CONCAT12(-(((v98 as u64) >> 0x10) as u8 == v61),CONCAT11(-(((v98 as u64) >> 8) as u8 == v61),-(v98 as u8 == v61)))))))) & 0x8080808080808080;
        if v49 != 0 {
          /* kuna: unstructured goto to label_1050737bc */ panic!("kuna: unstructured goto to label_1050737bc");
        }
      }
// label_105073960:
      if NEON_umaxv(CONCAT17(-(((v98 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(v110 == 0xff),CONCAT15(-(v108 == 0xff),CONCAT14(-(v106 == 0xff),CONCAT13(-(v104 == 0xff),CONCAT12(-(v101 == 0xff),CONCAT11(-(v102 == 0xff),-(v98 as u8 == 0xff)))))))),1) & 1 == 0 {
        v65 = 1;
        /* kuna: unstructured goto to label_105073980 */ panic!("kuna: unstructured goto to label_105073980");
      }
      v46 = *((v60 as i64 + v119) as *mut u8) as u64;
      v49 = v119;
      if b'\0' <= *((v60 as i64 + v119) as *mut u8) {
        v62 = *v60;
        v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
        v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
        v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
        v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
        v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
        v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
        v49 = (LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3;
        v46 = *((v60 as i64 + v49) as *mut u8) as u64;
      }
      *((v60 as i64 + v49) as *mut u8) = v48 >> 1;
      *((v60 as i64 + (v49 - 8 & v66) + 8) as *mut u8) = v48 >> 1;
      *((a0 + 0x1700) as *mut u64) = *((a0 + 0x1700) as *mut i64) - (v46 & 1);
      *((a0 + 0x1708) as *mut i64) = *((a0 + 0x1708) as *mut i64) + 1;
      v60[v49 * -0x11 + -0x11] = CONCAT62(v137,CONCAT11(v136,v35));
      v60[v49 * -0x11 + -0x10] = CONCAT35(v139 as [u8; 3],CONCAT41(v138,v37));
      v60[v49 * -0x11 + -0xf] = CONCAT35(v141 as [u8; 3],CONCAT41(v140,v139._3_1_));
      v60[v49 * -0x11 + -0xe] = CONCAT71(v142,v141._3_1_);
      v60[v49 * -0x11 + -9] = CONCAT35(v153,CONCAT41(v152,v151));
      v60[v49 * -0x11 + -8] = CONCAT44(v155,v154);
      v60[v49 * -0x11 + -0xb] = CONCAT35(v149 as [u8; 3],CONCAT41(v148,v147));
      v60[v49 * -0x11 + -10] = CONCAT71(v150,v149._3_1_);
      v60[v49 * -0x11 + -0xd] = CONCAT35(v145 as [u8; 3],CONCAT41(v144,v143));
      v60[v49 * -0x11 + -0xc] = CONCAT71(v146,v145._3_1_);
      v18._1_8_ = v158;
      v18[0] = v157;
      v18._9_7_ = v159;
      v20._1_4_ = v161;
      v20[0] = v160;
      v20._5_4_ = v162;
      v20._9_7_ = v163;
      *(&mut v60[v49 * -0x11 + -7] as *mut [u8; 16]) = v156._0_16_;
      v60[v49 * -0x11 + -1] = CONCAT44(v165,v164);
      *(&mut v60[v49 * -0x11 + -3] as *mut [u8; 16]) = v20._0_16_;
      *(&mut v60[v49 * -0x11 + -5] as *mut [u8; 16]) = v18._0_16_;
// label_105073a24:
      v195._4_4_ = ((v195 as u64) >> 0x20) as u32 & 0xffffff00;
      v195 = CONCAT44(v195._4_4_,1);
      v137 = 0;
      v136 = 0;
      v35 = 0;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v32,&mut v35);
      v29 = v137;
      v62 = CONCAT62(v137,CONCAT11(v136,v35));
      if *((a0 + 0x1700) as *mut i64) == 0 {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(a0 + 0x16f0,1,a0 + 0x1710,1);
      }
      v92 = v187;
      v12 = v166;
      v58 = v32;
      v65 = 0;
      v59 = 0;
      v49 = (v29 >> 0x2b) as u64 | v62 << 5;
      v49 = ((v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0) ^ 1) * 0x517cc1b727220a95;
      v60 = *((a0 + 0x16f0) as *mut *mut i64);
      v46 = *((a0 + 0x16f8) as *mut u64);
      v48 = (v49 >> 0x38) as u8;
      v61 = v48 >> 1;
      v27 = v193 >> 0x18;
      v62 = CONCAT17(v191,v190);
      v120 = CONCAT17(v189,v188);
      v71 = v186._8_8_;
      v95 = v186._0_8_;
      loop {
        v49 &= v46;
        v99 = *((v60 as i64 + v49) as *mut i64);
        v94 = v99 as u8;
        v56 = ((v99 as u64) >> 8) as u8;
        v57 = ((v99 as u64) >> 0x10) as u8;
        v93 = ((v99 as u64) >> 0x18) as u8;
        v100 = ((v99 as u64) >> 0x20) as u8;
        v103 = ((v99 as u64) >> 0x28) as u8;
        v105 = ((v99 as u64) >> 0x30) as u8;
        v107 = ((v99 as u64) >> 0x38) as u8;
        v66 = CONCAT17(-(v107 == v61),CONCAT16(-(v105 == v61),CONCAT15(-(v103 == v61),CONCAT14(-(v100 == v61),CONCAT13(-(v93 == v61),CONCAT12(-(v57 == v61),CONCAT11(-(v56 == v61),-(v94 == v61)))))))) & 0x8080808080808080;
        if v66 != 0 {
          break;
        }
// label_10507357c:
        if v65 {
// label_1050735a4:
          if NEON_umaxv(CONCAT17(-(v107 == 0xff),CONCAT16(-(v105 == 0xff),CONCAT15(-(v103 == 0xff),CONCAT14(-(v100 == 0xff),CONCAT13(-(v93 == 0xff),CONCAT12(-(v57 == 0xff),CONCAT11(-(v56 == 0xff),-(v94 == 0xff)))))))),1) & 1 != 0 {
            v66 = *((v60 as i64 + v119) as *mut u8) as u64;
            v49 = v119;
            if b'\0' <= *((v60 as i64 + v119) as *mut u8) {
              v62 = *v60;
              v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
              v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
              v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
              v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
              v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
              v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
              v49 = (LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3;
              v66 = *((v60 as i64 + v49) as *mut u8) as u64;
            }
            *((v60 as i64 + v49) as *mut u8) = v48 >> 1;
            *((v60 as i64 + (v49 - 8 & v46) + 8) as *mut u8) = v48 >> 1;
            *((a0 + 0x1700) as *mut u64) = *((a0 + 0x1700) as *mut i64) - (v66 & 1);
            *((a0 + 0x1708) as *mut i64) = *((a0 + 0x1708) as *mut i64) + 1;
            v60[v49 * -0x11 + -0x11] = CONCAT62(v167,CONCAT11(v166,v32));
            v60[v49 * -0x11 + -0x10] = CONCAT71(v168,v34);
            v60[v49 * -0x11 + -0xf] = CONCAT35(v171 as [u8; 3],CONCAT41(v170,v169));
            v60[v49 * -0x11 + -0xe] = CONCAT71(v172,v171._3_1_);
            v60[v49 * -0x11 + -9] = CONCAT35(v183,CONCAT41(v182,v181));
            v60[v49 * -0x11 + -8] = CONCAT44(v185,v184);
            v60[v49 * -0x11 + -0xb] = CONCAT35(v179 as [u8; 3],CONCAT41(v178,v177));
            v60[v49 * -0x11 + -10] = CONCAT71(v180,v179._3_1_);
            v60[v49 * -0x11 + -0xd] = CONCAT35(v175 as [u8; 3],CONCAT41(v174,v173));
            v60[v49 * -0x11 + -0xc] = CONCAT71(v176,v175._3_1_);
            v22._1_7_ = v188;
            v22[0] = v187;
            v22[8] = v189;
            v22._9_7_ = v190;
            v25._1_4_ = v192;
            v25[0] = v191;
            v25._5_4_ = v193;
            v25._9_7_ = v194;
            *(&mut v60[v49 * -0x11 + -7] as *mut [u8; 16]) = v186._0_16_;
            v60[v49 * -0x11 + -1] = v195;
            *(&mut v60[v49 * -0x11 + -3] as *mut [u8; 16]) = v25._0_16_;
            *(&mut v60[v49 * -0x11 + -5] as *mut [u8; 16]) = v22._0_16_;
            /* kuna: unstructured goto to label_1050736b0 */ panic!("kuna: unstructured goto to label_1050736b0");
          }
          v65 = 1;
        }
        else {
          v66 = CONCAT17(-(v99 < 0),CONCAT16(-((v105 as u8) < b'\0'),CONCAT15(-((v103 as u8) < b'\0'),CONCAT14(-((v100 as u8) < b'\0'),CONCAT13(-((v93 as u8) < b'\0'),CONCAT12(-((v57 as u8) < b'\0'),CONCAT11(-((v56 as u8) < b'\0'),-((v94 as u8) < b'\0'))))))));
          if v66 != 0 {
            v66 = (v66 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v66 & 0x5555555555555555) << 1;
            v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
            v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
            v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
            v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
            v119 = v49 + ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) & v46;
            /* kuna: unstructured goto to label_1050735a4 */ panic!("kuna: unstructured goto to label_1050735a4");
          }
          v65 = 0;
        }
        v59 += 8;
        v49 = v59 + v49;
      }
      if v58 == 2 {
        loop {
          v67 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
          v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
          v67 = v49 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46;
          if (((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) & 1 == 0 && (*(&mut v60[v67 * -0x11 + -1] as *mut i32) == 1)) && (*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) == 0x2)) && (((__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v34,&mut v60[v67 * -0x11 + -0x10]) != 0 && (v27 == *(&mut v60[v67 * -0x11 + -2] as *mut u8))) && ((v71 == v60[v67 * -0x11 + -6] && (v92 == *(&mut v60[v67 * -0x11 + -5] as *mut u8))))))) {
            if v92 & 1 != 0 { // branch-flip
              if v62 == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64) && v120 == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut u64) {
// label_10507354c:
                if (v95 == v60[v67 * -0x11 + -7] && (v12 == *((v60 as i64 + v67 * -0x88 + -0x87) as *mut u8))) {
                  /* kuna: unstructured goto to label_1050736b0 */ panic!("kuna: unstructured goto to label_1050736b0");
                }
              }
            }
            else if (CONCAT17(v189,v188) == *((v60 as i64 + v67 * -0x88 + -0x27) as *mut i64) && CONCAT17(v191,v190) == *((v60 as i64 + v67 * -0x88 + -0x1f) as *mut i64)) && v192 == *((v60 as i64 + v67 * -0x88 + -0x17) as *mut i32) {
              /* kuna: unstructured goto to label_10507354c */ panic!("kuna: unstructured goto to label_10507354c");
            }
          }
          v66 = v66 - 1 & v66;
          if !(v66 != 0) {
            break;
          }
        }
        /* kuna: unstructured goto to label_10507357c */ panic!("kuna: unstructured goto to label_10507357c");
      }
      while  {
        v67 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
        v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
        v67 = v49 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46;
        (((*((v60 as i64 + v67 * -0x88 + -4) as *mut u8) & 1 != 0 || (*(&mut v60[v67 * -0x11 + -1] as *mut i32) != 1)) || (*(&mut v60[v67 * -0x11 + -0x11] as *mut u8) != v58)) || (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v34,&mut v60[v67 * -0x11 + -0x10]) & 1 == 0))
      } {
        v66 = v66 - 1 & v66;
        if v66 == 0 {
          /* kuna: unstructured goto to label_10507357c */ panic!("kuna: unstructured goto to label_10507357c");
        }
      }
// label_1050736b0:
      if v68 == v121 {
        break;
      }
    }
  }
  v49 = v41;
  if 8 <= v41 { // branch-flip
    v46 = 0;
    v52 = v7;
    loop {
      v53 = &mut v52[1];
      v46 = (*v52 ^ (v46 >> 0x3b | v46 << 5)) * 0x517cc1b727220a95;
      v49 -= 8;
      v52 = v53;
      if !(7 < v49) {
        break;
      }
    }
  }
  else {
    v46 = 0;
    v53 = v7;
  }
  v52 = v53;
  if 4 <= v49 {
    v52 = (v53 as i64 + 4) as *mut u64;
    v46 = (*(v53 as *mut u32) as u64 ^ (v46 >> 0x3b | v46 << 5)) * 0x517cc1b727220a95;
    v49 -= 4;
  }
  while v49 != 0 {
    v53 = (v52 as i64 + 1) as *mut u64;
    v46 = (*(v52 as *mut u8) as u64 ^ (v46 >> 0x3b | v46 << 5)) * 0x517cc1b727220a95;
    v49 -= 1;
    v52 = v53;
  }
  if *((a0 + 0x1600) as *mut i64) == 0 {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsd3o7nXBhynO_6thread14item_projector17RecordedAggregateEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1s_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1w_(a0 + 0x15f0,1,a0 + 0x1610,1);
  }
  v65 = 0;
  v62 = 0;
  v49 = ((v46 >> 0x3b | v46 << 5) ^ 0xff) * 0x517cc1b727220a95;
  v60 = *((a0 + 0x15f0) as *mut *mut i64);
  v46 = *((a0 + 0x15f8) as *mut u64);
  v48 = (v49 >> 0x38) as u8;
  v58 = v48 >> 1;
  loop {
    v49 &= v46;
    v59 = *((v60 as i64 + v49) as *mut i64);
    v92 = v59 as u8;
    v61 = ((v59 as u64) >> 8) as u8;
    v94 = ((v59 as u64) >> 0x10) as u8;
    v56 = ((v59 as u64) >> 0x18) as u8;
    v57 = ((v59 as u64) >> 0x20) as u8;
    v93 = ((v59 as u64) >> 0x28) as u8;
    v100 = ((v59 as u64) >> 0x30) as u8;
    v103 = ((v59 as u64) >> 0x38) as u8;
    v66 = CONCAT17(-(v103 == v58),CONCAT16(-(v100 == v58),CONCAT15(-(v93 == v58),CONCAT14(-(v57 == v58),CONCAT13(-(v56 == v58),CONCAT12(-(v94 == v58),CONCAT11(-(v61 == v58),-(v92 == v58)))))))) & 0x8080808080808080;
    while v66 != 0 {
      v67 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
      v67 = (v67 & 0xffff0000ffff0000) >> 0x10 | (v67 & 0xffff0000ffff) << 0x10;
      v67 = v49 + ((LZCOUNT(v67 >> 0x20 | v67 << 0x20) as u64) >> 3) & v46;
      if (v41 == v60[v67 * -0xe + -0xc] && (v40 = v60[v67 * -0xe + -0xd] as *mut (), memcmp(v7,v40,v41) == 0)) {
        v64 = v60[v67 * -0xe + -0xb];
        v62 = v60[v67 * -0xe + -9];
        v99 = v60[v67 * -0xe + -8];
        v59 = v60[v67 * -0xe + -6];
        v98 = v60[v67 * -0xe + -5];
        v60[v67 * -0xe + -0xb] = v44;
        v60[v67 * -0xe + -10] = v4;
        v60[v67 * -0xe + -9] = v8;
        v60[v67 * -0xe + -8] = v5 as i64;
        v60[v67 * -0xe + -7] = v9;
        v60[v67 * -0xe + -6] = v6;
        v60[v67 * -0xe + -5] = v10;
        v60[v67 * -0xe + -4] = v45;
        v15._8_5_ = v133;
        v15._0_8_ = v132;
        v15._13_3_ = v134;
        *(&mut v60[v67 * -0xe + -3] as *mut [u8; 16]) = v15._0_16_;
        *((v60 as i64 + v67 * -0x70 + -0xb) as *mut u64) = CONCAT53(v135,v134);
        *((v60 as i64 + v67 * -0x70 + -1) as *mut u8) = v131;
        *((v60 as i64 + v67 * -0x70 + -3) as *mut u16) = v130;
        if v39 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v39,1);
        }
        if v64 != 2 {
          if v62 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v62 << 7,8);
          }
          if v59 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,v59 * 0x98,8);
          }
        }
        /* kuna: unstructured goto to label_1050718d4 */ panic!("kuna: unstructured goto to label_1050718d4");
      }
      v66 = v66 - 1 & v66;
    }
    if v65 {
// label_105071750:
      if NEON_umaxv(CONCAT17(-(v103 == 0xff),CONCAT16(-(v100 == 0xff),CONCAT15(-(v93 == 0xff),CONCAT14(-(v57 == 0xff),CONCAT13(-(v56 == 0xff),CONCAT12(-(v94 == 0xff),CONCAT11(-(v61 == 0xff),-(v92 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_105071824 */ panic!("kuna: unstructured goto to label_105071824");
      }
      v65 = 1;
    }
    else {
      v66 = CONCAT17(-(v59 < 0),CONCAT16(-((v100 as u8) < b'\0'),CONCAT15(-((v93 as u8) < b'\0'),CONCAT14(-((v57 as u8) < b'\0'),CONCAT13(-((v56 as u8) < b'\0'),CONCAT12(-((v94 as u8) < b'\0'),CONCAT11(-((v61 as u8) < b'\0'),-((v92 as u8) < b'\0'))))))));
      if v66 != 0 {
        v66 = (v66 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v66 & 0x5555555555555555) << 1;
        v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
        v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
        v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
        v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
        v121 = (v49 + ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) & v46) as *mut u64;
        /* kuna: unstructured goto to label_105071750 */ panic!("kuna: unstructured goto to label_105071750");
      }
      v65 = 0;
    }
    v62 += 8;
    v49 = v62 + v49;
  }
// label_1050731d4:
  v62 += 8;
  v46 = v46 + v62 & v66;
  v83._0_8_ = *((v60 as i64 + v46) as *mut u64);
  v83._8_8_ = 0;
  v49 = CONCAT17(-((v83._0_8_ >> 0x38) as u8 == v58),CONCAT16(-((v83._0_8_ >> 0x30) as u8 == v58),CONCAT15(-((v83._0_8_ >> 0x28) as u8 == v58),CONCAT14(-((v83._0_8_ >> 0x20) as u8 == v58),CONCAT13(-((v83._0_8_ >> 0x18) as u8 == v58),CONCAT12(-((v83._0_8_ >> 0x10) as u8 == v58),CONCAT11(-((v83._0_8_ >> 8) as u8 == v58),-(v83._0_8_ as u8 == v58)))))))) & 0x8080808080808080;
  if v49 != 0 {
    /* kuna: unstructured goto to label_105073190 */ panic!("kuna: unstructured goto to label_105073190");
  }
  /* kuna: unstructured goto to label_1050731c0 */ panic!("kuna: unstructured goto to label_1050731c0");
// label_10507326c:
  v62 = v63[-1];
  if ((v63[-3] - v62) as u64) < v45 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v63[-3],v62,v45,8,0x98);
    v62 = v63[-1];
  }
  v47 = (v63[-2] + v62 * 0x98) as *mut i64;
  v60 = (v10 + 0x80) as *mut i64;
  v49 = v45;
  loop {
    v59 = v60[-8];
    v76 = v60[-7];
    v183 = ((v59 as u64) >> 0x28) as [u8; 3];
    v182 = ((v59 as u64) >> 8) as i32;
    v181 = v59 as u8;
    v185 = ((v76 as u64) >> 0x20) as u32;
    v184 = v76 as i32;
    v99 = *(*(&mut v60[-6] as *mut [u8; 16]) as *mut i64);
    v77 = v60[-5];
    v186._0_16_ = *(&mut v60[-6] as *mut [u8; 16]);
    v98 = v60[-4];
    v78 = v60[-3];
    v188 = ((v98 as u64) >> 8) as [u8; 7];
    v187 = v98 as u8;
    v190 = (v78 >> 8) as [u8; 7];
    v189 = v78 as u8;
    v64 = v60[-2];
    v79 = v60[-1];
    v193._0_3_ = (v64 >> 0x28) as [u8; 3];
    v192 = (v64 >> 8) as i32;
    v191 = v64 as u8;
    v194 = (v79 >> 8) as [u8; 7];
    v193._3_1_ = v79 as u8;
    v73 = v60[-0x10];
    v96 = v60[-0xf];
    v167 = ((v73 as u64) >> 0x10) as [u8; 6];
    v166 = ((v73 as u64) >> 8) as u8;
    v32 = v73 as u8;
    v168 = ((v96 as u64) >> 8) as [u8; 7];
    v34 = v96 as u8;
    v69 = v60[-0xe];
    v97 = v60[-0xd];
    v171._0_3_ = ((v69 as u64) >> 0x28) as [u8; 3];
    v170 = ((v69 as u64) >> 8) as i32;
    v169 = v69 as u8;
    v172 = ((v97 as u64) >> 8) as [u8; 7];
    v171._3_1_ = v97 as u8;
    v50 = v60[-0xc];
    v80 = v60[-0xb];
    v175._0_3_ = ((v50 as u64) >> 0x28) as [u8; 3];
    v174 = ((v50 as u64) >> 8) as i32;
    v173 = v50 as u8;
    v176 = (v80 >> 8) as [u8; 7];
    v175._3_1_ = v80 as u8;
    v74 = v60[-10];
    v81 = v60[-9];
    v179._0_3_ = ((v74 as u64) >> 0x28) as [u8; 3];
    v178 = ((v74 as u64) >> 8) as i32;
    v177 = v74 as u8;
    v180 = (v81 >> 8) as [u8; 7];
    v179._3_1_ = v81 as u8;
    v195 = *v60;
    v82 = v60[1];
    v198 = ((*((v60 as i64 + 0xd) as *mut u64) as u64) >> 0x18) as [u8; 5];
    v197 = (v82 >> 0x28) as [u8; 3];
    v196 = v82 as [u8; 5];
    v47[0xc] = v98;
    v47[0xd] = v78;
    v47[0xe] = v64;
    v47[0xf] = v79;
    v47[4] = v50;
    v47[5] = v80;
    v47[6] = v74;
    v47[7] = v81;
    v47[8] = v59;
    v47[9] = v76;
    v47[10] = v99;
    v47[0xb] = v77;
    *v47 = v73;
    v47[1] = v96;
    v47[2] = v69;
    v47[3] = v97;
    v47[0x10] = v195;
    v47[0x11] = v82;
    v47[0x12] = CONCAT35(v199,v198);
    v62 += 1;
    v47 = &mut v47[0x13];
    v60 = &mut v60[0x13];
    v49 -= 1;
    if !(v49 != 0) {
      break;
    }
  }
  v63[-1] = v62;
  /* kuna: unstructured goto to label_105073358 */ panic!("kuna: unstructured goto to label_105073358");
// label_105071824:
  v49 = *((v60 as i64 + v121 as i64) as *mut u8) as u64;
  if b'\0' <= *((v60 as i64 + v121 as i64) as *mut u8) {
    v62 = *v60;
    v49 = CONCAT17(-(v62 < 0),CONCAT16(-((((v62 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v62 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v62 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v62 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v62 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v62 as u64) >> 8) as u8) < b'\0'),-((v62 as u8) < b'\0'))))))));
    v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
    v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
    v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
    v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
    v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
    v121 = ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) as *mut u64;
    v49 = *((v60 as i64 + v121 as i64) as *mut u8) as u64;
  }
  *((v60 as i64 + v121 as i64) as *mut u8) = v48 >> 1;
  *((v60 as i64 + (&mut v121[-1] as u64 & v46) + 8) as *mut u8) = v48 >> 1;
  v75._0_16_ = *((a0 + 0x1600) as *mut [u8; 16]);
  *((a0 + 0x1600) as *mut u64) = SUB168(v75._0_16_,0) - (v49 & 1);
  *((a0 + 0x1608) as *mut i64) = SUB168(v75._0_16_,8) + 1;
  v60[v121 as i64 * -0xe + -0xe] = v39;
  v60[v121 as i64 * -0xe + -0xd] = v7 as i64;
  v60[v121 as i64 * -0xe + -0xc] = v41;
  v60[v121 as i64 * -0xe + -0xb] = v44;
  v60[v121 as i64 * -0xe + -10] = v4;
  v60[v121 as i64 * -0xe + -9] = v8;
  v60[v121 as i64 * -0xe + -8] = v5 as i64;
  v60[v121 as i64 * -0xe + -7] = v9;
  v60[v121 as i64 * -0xe + -6] = v6;
  v60[v121 as i64 * -0xe + -5] = v10;
  v60[v121 as i64 * -0xe + -4] = v45;
  v16._8_5_ = v133;
  v16._0_8_ = v132;
  v16._13_3_ = v134;
  *(&mut v60[v121 as i64 * -0xe + -3] as *mut [u8; 16]) = v16._0_16_;
  *((v60 as i64 + v121 as i64 * -0x70 + -0xb) as *mut u64) = CONCAT53(v135,v134);
  *((v60 as i64 + v121 as i64 * -0x70 + -1) as *mut u8) = v131;
  *((v60 as i64 + v121 as i64 * -0x70 + -3) as *mut u16) = v130;
// label_1050718d4:
  v60 = v1;
  if v1 == v43 {
    /* kuna: unstructured goto to label_105073cd8 */ panic!("kuna: unstructured goto to label_105073cd8");
  }
  /* kuna: unstructured goto to label_1050718e0 */ panic!("kuna: unstructured goto to label_1050718e0");
}
// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105217e0c
// Symbol: __RNvMsA_Csd3o7nXBhynO_6threadNtB5_10ThreadData12move_segment
// Demangled: <thread::ThreadData>::move_segment

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsA_Csd3o7nXBhynO_6threadNtB5_10ThreadData12move_segment(mut a0: i64, mut a1: *mut [u8; 16], mut a2: *mut u64, mut a3: u64) -> bool
{
  let mut v1: *mut i64; // x19 | x27
  let mut v2: *mut u64; // stack - 0x12d0 | stack - 0x318 | x22 | x25
  let mut v3: i64; // x9
  let mut v4: *mut *mut [u8; 16]; // stack - 0x1300 | stack - 0xa58 | x1 | x8 | x9
  let mut v5: u8; // stack - 0x100 | stack - 0x12d0 | stack - 0x220 | w10 | w22 | w8
  let mut v6: u8; // stack - 0x1354 | stack - 0x1c0 | stack - 0x9f0 | w10 | w11 | w28
  let mut v7: u8; // w8
  let mut v8: u32; // s0 | w10
  let mut v9: [u8; 16]; // q0 | stack - 0x280 | stack - 0xae8 | stack - 0xaf0 | stack - 0xdf
  let mut v10: [u8; 16]; // q1 | stack - 0xad8 | stack - 0xae0 | stack - 0xcf
  let mut v11: [u8; 16]; // q0 | stack - 0xa60 | stack - 0xb80
  let mut v12: [u8; 16]; // q0 | stack - 0xa60 | stack - 0xb70
  let mut v13: [u8; 16]; // q0 | q3 | stack - 0x258 | stack - 0x260 | stack - 0xa20
  let mut v14: u64; // stack - 0x1330 | stack - 0x1368 | x10 | x8 | x9
  let mut v15: *mut (); // stack - 0x1318 | x8
  let mut v16: i64; // stack - 0x1360 | stack - 0x1368 | x11 | x8 | x9
  let mut v17: [u8; 16]; // q0 | q7 | stack - 0x9ef | stack - 0xa50 | stack - 0xa70 | stack - 0xe0 | stack - 0xf7
  let mut v18: [u8; 16]; // q0 | q1 | stack - 0x9ef | stack - 0xa40 | stack - 0xd0 | stack - 0xf7 | stack - 0xf8
  let mut v19: [u8; 9]; // tmp
  let mut v20: *mut u32; // x9
  let mut v21: u64; // stack - 0x208 | x10
  let mut v22: u32; // stack - 0x21f | w9
  let mut v23: u8; // stack - 0x210
  let mut v24: [u8; 7]; // stack - 0x20f
  let mut v25: i64; // stack - 0x1370 | stack - 0x1d0 | x8 | x9
  let mut v26: i64; // stack - 0x1350 | stack - 0x1c8 | x10 | x11 | x8
  let mut v27: [u8; 592]; // stack - 0x12b0
  let mut v28: u32; // stack - 0xa70 | w8
  let mut v29: *mut [u8; 16]; // stack - 0x12b8 | x1 | x23 | x8
  let mut v30: i64; // stack - 0xb58 | x19
  let mut v31: u8; // stack - 0xb3d | w8
  let mut v32: i64; // stack - 0x12c0 | stack - 0xb28 | x8 | x9
  let mut v33: i64; // stack - 0xa88 | x19
  let mut v34: u8; // stack - 0x100 | stack - 0x12d0 | stack - 0x220 | w10 | w22 | w8
  let mut v35: u64; // d0 | stack - 0x12c0 | stack - 0x190 | x22 | x8 | x9
  let mut v36: *mut [u8; 16]; // stack - 0x12b8 | stack - 0x340 | x8
  let mut v37: u64; // stack - 0x338 | x8
  let mut v38: u64; // d0 | stack - 0x300 | w8
  let mut v39: u8; // stack - 0x220 | w22
  let mut v40: *mut u64; // stack - 0x320 | stack - 0x330 | x22
  let mut v41: u32; // stack - 0xa70 | w0 | w8
  let mut v42: i64; // stack - 0x1378 | x0 | x8
  let mut v43: i64; // stack - 0x1308 | stack - 0xa60 | x0 | x10 | x19 | x22 | x23 | x24 | x26 | x8
  let mut v44: *mut i64; // stack - 0x12d8 | stack - 0xa68 | x0 | x10 | x19 | x23 | x24 | x26 | x9
  let mut v45: *mut u8; // stack - 0xa80 | x0 | x23 | x25
  let mut v46: u64; // d0 | q0 | stack - 0x100 | stack - 0x12f0 | stack - 0x168 | stack - 0xa48 | x0 | x8 | x9
  let mut v47: u64; // stack - 0x12f8 | stack - 0x158 | stack - 0xa38 | x1 | x8 | x9
  let mut v48: *mut i64; // x19 | x24 | x26 | x27 | x8
  let mut v49: u32; // w8 | w9
  let mut v50: *mut u32; // x9
  let mut v51: i64; // x8 | x9
  let mut v52: i64; // stack - 0x1360 | x11 | x8 | x9
  let mut v53: i64; // x0 | x10 | x12 | x23 | x26 | x8 | x9
  let mut v54: u64; // stack - 0x12c0 | stack - 0x208 | x10 | x8
  let mut v55: i64; // stack - 0x1328 | x10 | x12 | x8 | x9
  let mut v56: i64; // stack - 0x1330 | x10 | x19 | x9
  let mut v57: u64; // stack - 0x12e0 | stack - 0x190 | stack - 0xa70 | x10 | x11 | x22 | x8
  let mut v58: i64; // stack - 0x12e8 | stack - 0xa50 | stack - 0xa60 | x10 | x2 | x22 | x24 | x26 | x28 | x8
  let mut v59: u64; // x22 | x8 | x9
  let mut v60: *mut [u8; 16]; // stack - 0x12b8 | x23
  let mut v61: *mut u64; // stack - 0xb50 | x23 | x24
  let mut v62: *mut u64; // x24
  let mut v63: *mut u64; // stack - 0x1338 | stack - 0x308 | x10 | x24 | x8
  let mut v64: *mut u8; // stack - 0xb20 | x23 | x26
  let mut v65: i64; // x12 | x26 | x27
  let mut v66: i64; // x12 | x19 | x27
  let mut v67: u8; // h0 | stack - 0x133c | stack - 0x1a8 | w10 | w11
  let mut v68: u8; // s0
  let mut v69: u8; // s0
  let mut v70: u64; // d0 | d1 | q0 | stack - 0x1b0 | stack - 0x220 | stack - 0x280 | stack - 0xf8 | x23
  let mut v71: u64; // q0 | q1 | stack - 0x218 | stack - 0x278 | x24
  let mut v72: u64; // stack - 0x1348 | x11 | x8
  let mut v73: u64; // stack - 0x1318
  let mut v74: u64; // stack - 0x12c0 | x8
  let mut v75: u64; // stack - 0x1060
  let mut v76: *mut u64; // stack - 0xb50 | x23 | x24
  let mut v77: i64; // stack - 0xb48 | x8
  let mut v78: [u8; 7]; // stack - 0xb3c
  let mut v79: [u8; 5]; // stack - 0xb35
  let mut v80: [u8; 3]; // stack - 0xb30
  let mut v81: [u8; 5]; // stack - 0xb2d
  let mut v82: *mut u8; // stack - 0xb20 | x23 | x26
  let mut v83: i64; // stack - 0xb18 | x8
  let mut v84: [u8; 16]; // q0 | stack - 0xb10
  let mut v85: u64; // d1 | stack - 0xb00 | stack - 0xef
  let mut v86: u64; // q1 | stack - 0xaf8 | stack - 0xe7
  let mut v87: u64; // d2 | stack - 0xaf0
  let mut v88: u64; // q2 | stack - 0xae8
  let mut v89: u64; // d3 | stack - 0xae0
  let mut v90: u64; // q3 | stack - 0xad8
  let mut v91: u64; // d0 | d4 | stack - 0xad0 | stack - 0xbf
  let mut v92: u64; // q0 | q4 | stack - 0xac8 | stack - 0xb7
  let mut v93: u64; // d1 | d5 | stack - 0xac0 | stack - 0xaf
  let mut v94: u64; // q1 | q5 | stack - 0xa7 | stack - 0xab8
  let mut v95: u64; // d0 | d6 | stack - 0x9f | stack - 0xab0
  let mut v96: [u8; 7]; // stack - 0xaa8
  let mut v97: u8; // stack - 0xaa1
  let mut v98: [u8; 7]; // stack - 0xaa0
  let mut v99: u8; // stack - 0xa99
  let mut v100: u32; // stack - 0xa98 | w9
  let mut v101: u16; // stack - 0xa94 | w10
  let mut v102: u8; // stack - 0xa92 | w11
  let mut v103: *mut u8; // stack - 0xa80 | x23 | x25
  let mut v104: i64; // stack - 0xa78 | x8
  let mut v105: u32; // stack - 0xa6c
  let mut v106: *mut i64; // q0 | stack - 0x12d8 | stack - 0xa68 | x0 | x10 | x23 | x24 | x8 | x9
  let mut v107: i64; // d1 | stack - 0x1308 | stack - 0xa60 | x10 | x26 | x28 | x8
  let mut v108: *mut *mut [u8; 16]; // q1 | stack - 0x1300 | stack - 0xa58 | x1 | x8 | x9
  let mut v109: [u8; 16]; // d0 | q0 | stack - 0xa48 | stack - 0xa50 | x8
  let mut v110: [u8; 16]; // q1 | stack - 0xa40 | x1
  let mut v111: [u8; 16]; // q1 | q2 | stack - 0x270 | stack - 0xa30
  let mut v112: [u8; 16]; // d1 | q1 | q4 | stack - 0x248 | stack - 0x250 | stack - 0xa08 | stack - 0xa10
  let mut v113: [u8; 16]; // q2 | q5 | stack - 0x240 | stack - 0xa00
  let mut v114: u8; // stack - 0x9f0 | w28
  let mut v115: [u8; 7]; // stack - 0x9ef
  let mut v116: u64; // q1 | stack - 0x228 | stack - 0x9e8
  let mut v117: u8; // stack - 0x9e0
  let mut v118: u32; // stack - 0x9df | stack - 0xf0 | w8
  let mut v119: *mut u64; // stack - 0x12d0 | stack - 0x318 | stack - 0x330 | x22 | x25
  let mut v120: i64; // stack - 0x328 | x9
  let mut v121: *mut u64; // stack - 0x12d0 | stack - 0x318 | stack - 0x330 | x22 | x25
  let mut v122: u64; // stack - 0x310 | stack - 0x338 | x8
  let mut v123: *mut u64; // stack - 0x1338 | stack - 0x308 | x10 | x8
  let mut v124: i64; // q0 | stack - 0x2f8 | x8
  let mut v125: u64; // d0 | stack - 0x2f0
  let mut v126: u64; // q0 | stack - 0x2e8
  let mut v127: u64; // d1 | stack - 0x2e0
  let mut v128: u64; // q1 | stack - 0x2d8
  let mut v129: u64; // d2 | stack - 0x2d0
  let mut v130: u64; // q2 | stack - 0x2c8
  let mut v131: u64; // d3 | stack - 0x2c0
  let mut v132: u64; // q3 | stack - 0x2b8
  let mut v133: u64; // d0 | stack - 0x2b0
  let mut v134: u64; // q0 | stack - 0x2a8
  let mut v135: u64; // d1 | stack - 0x2a0
  let mut v136: u64; // q1 | stack - 0x298
  let mut v137: u64; // d2 | stack - 0x290
  let mut v138: u64; // q2 | stack - 0x288
  let mut v139: [u8; 16]; // q3 | stack - 0x280 | x23 | x24
  let mut v140: [u8; 16]; // q1 | stack - 0x270
  let mut v141: u64; // d0 | stack - 0x260
  let mut v142: u64; // q0 | stack - 0x258
  let mut v143: u64; // d0 | d1 | stack - 0x250 | stack - 0xa10
  let mut v144: u64; // q0 | q1 | stack - 0x248 | stack - 0xa08
  let mut v145: [u8; 16]; // q2 | stack - 0x240
  let mut v146: [u8; 16]; // q0 | q1 | stack - 0x230
  let mut v147: u32; // stack - 0x21f | w9
  let mut v148: u32; // stack - 0x21b | w9
  let mut v149: u32; // stack - 0x217 | w9
  let mut v150: u32; // stack - 0x210 | stack - 0x213 | w9
  let mut v151: [u8; 7]; // stack - 0x20f
  let mut v152: u64; // q0 | q1 | stack - 0x12c0 | stack - 0x208 | stack - 0xe8 | x10 | x8
  let mut v153: [u8; 16]; // q0 | stack - 0x200
  let mut v154: [u8; 16]; // q1 | stack - 0x1f0
  let mut v155: u64; // d0 | d1 | stack - 0x1e0 | stack - 0xc0
  let mut v156: u64; // q0 | q1 | stack - 0x1d8 | stack - 0xb8
  let mut v157: i64; // d0 | d1 | stack - 0x1370 | stack - 0x1d0 | stack - 0xb0 | x8 | x9
  let mut v158: i64; // q0 | q1 | stack - 0x1350 | stack - 0x1c8 | stack - 0xa8 | x10 | x11 | x8
  let mut v159: u8; // stack - 0x1354 | stack - 0x1c0 | w10 | w11
  let mut v160: [u8; 7]; // stack - 0x1bf
  let mut v161: u8; // stack - 0x1b8
  let mut v162: [u8; 7]; // stack - 0x1b7
  let mut v163: u8; // stack - 0x1b0
  let mut v164: i32; // stack - 0x1af | w14
  let mut v165: [u8; 3]; // stack - 0x1ab
  let mut v166: u64; // q1 | stack - 0x133c | stack - 0x1a8 | w10 | w11
  let mut v167: i64; // d0 | stack - 0x1a0 | stack - 0x280 | x23
  let mut v168: i64; // q0 | stack - 0x198 | stack - 0x278 | x24
  let mut v169: [u8; 5]; // stack - 0x188 | stack - 0xb35
  let mut v170: [u8; 3]; // stack - 0x183 | stack - 0xb30
  let mut v171: [u8; 5]; // stack - 0x180 | stack - 0xb2d
  let mut v172: [u8; 3]; // stack - 0x17b
  let mut v173: u64; // stack - 0x178
  let mut v174: i64; // stack - 0x170 | x8
  let mut v175: u64; // stack - 0x168 | x0
  let mut v176: u64; // stack - 0x158 | x1
  let mut v177: [u8; 7]; // stack - 0xff
  let mut v178: u8; // stack - 0x218 | stack - 0xf8
  let mut v179: [u8; 7]; // stack - 0xf7
  let mut v180: u32; // stack - 0x9df | stack - 0xf0 | w8
  let mut v181: u32; // stack - 0xec
  let mut v182: u8; // stack - 0xe8
  let mut v183: [u8; 7]; // stack - 0xe7
  let mut v184: u8; // stack - 0xe0
  let mut v185: [u8; 7]; // stack - 0xdf
  let mut v186: u64; // q0 | stack - 0x1f8 | stack - 0xd8
  let mut v187: u8; // stack - 0xd0
  let mut v188: [u8; 7]; // stack - 0xcf
  let mut v189: u64; // q1 | stack - 0x1e8 | stack - 0xc8
  let mut v190: u8; // stack - 0xc0
  let mut v191: [u8; 7]; // stack - 0xbf
  let mut v192: u8; // stack - 0xb8
  let mut v193: [u8; 7]; // stack - 0xb7
  let mut v194: u8; // stack - 0xb0
  let mut v195: [u8; 7]; // stack - 0xaf
  let mut v196: u8; // stack - 0xa8
  let mut v197: [u8; 7]; // stack - 0xa7
  let mut v198: u8; // stack - 0x1354 | stack - 0x1c0 | stack - 0xa0 | w10 | w11
  let mut v199: [u8; 7]; // stack - 0x1bf | stack - 0x9f
  let mut v200: u8; // stack - 0x1b8 | stack - 0x98
  let mut v201: [u8; 7]; // stack - 0x1b7 | stack - 0x97 | stack - 0xaa8
  let mut v202: u8; // stack - 0x1b0 | stack - 0x90 | stack - 0xaa1
  let mut v203: [u8; 7]; // stack - 0x8f | stack - 0xaa0
  let mut v204: u64; // q0 | q1 | stack - 0x1a8 | stack - 0x88
  let mut v205: i64; // d0 | stack - 0x1a0 | stack - 0x80
  let mut v206: i64; // q0 | stack - 0x198 | stack - 0x78
  
  v75 = 0;
  v29 = a1;
  v42 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE3getB1C_(a0 + 0x50,a1,a3);
  if v42 == 0 {
    return v42 != 0; // return-dupe
  }
  __RNvXsp_NtCsd3o7nXBhynO_6thread15message_segmentNtB5_14MessageSegmentNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v27,v42);
  v43 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEINtB5_9HashStoreBU_B1u_EE7adapterB2B_(a0 + 0x2d0,a3);
  v60 = v29;
  v43 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB1f_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEENtNtB8_9allocator12ArcAllocatorE3getB1b_EB3c_(*((v43 + 0x20) as *mut u64),v29);
  if v43 != 0 { // branch-flip
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB1y_(&mut v28,v43);
    v57 = CONCAT44(v105,v28);
    v11._8_8_ = v107;
    v11._0_8_ = v106 as u64;
    v60 = v29;
  }
  else {
    v57 = 0xffffffffffffffff;
  }
  v43 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB1f_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEENtNtB8_9allocator12ArcAllocatorE3getB1b_EB3c_(*((__RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEINtB5_9HashStoreBU_B1u_EE7adapterB2B_(a0 + 0x3d0,a3) + 0x20) as *mut u64),v60);
  if v43 != 0 { // branch-flip
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB1y_(&mut v28,v43);
    v74 = CONCAT44(v105,v28);
    v12._8_8_ = v107;
    v12._0_8_ = v106 as u64;
  }
  else {
    v74 = 0xffffffffffffffff;
  }
  v43 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtB9_13buffer_anchor12BufferAnchorINtB5_9HashStoreBU_B1x_EE7adapterCsd3o7nXBhynO_6thread(a0 + 0x498,a3);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
  if v44 != core::ptr::null_mut__ {
    *v44 = *((v43 + 0x20) as *mut i64) + 0x10;
    v44[1] = 0;
    v105 = 0;
    v28 = 1;
    v106 = v44;
    v108 = &mut v29;
    v107 = 1;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs4f27QHmVCtk_11comment_set9CommentIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2e_6filter6FilterINtNtNtB2g_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB40_10CowHashMapB11_NtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB42_9allocator12ArcAllocatorE4iter0ENCNvMsA_Csd3o7nXBhynO_6threadNtB6P_10ThreadData12move_segment0ENCB6J_s_0EE9from_iterB6P_(&mut v30,&mut v28);
    __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread19UserMessageBookmarkE6removeB1s_(&mut v31,a0 + 0x7f8,v29,a3);
    v106 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBU_B1b_uNtNtB8_9allocator12ArcAllocatorEB2d_E3getB1b_ECsd3o7nXBhynO_6thread(*((__RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtCsd3o7nXBhynO_6thread16DraftAuthorClaimuNtBW_22DraftAuthorClaimsIndexE7adapterBW_(a0 + 0x638,a3) + 0x20) as *mut u64),v29) as u64;
    v105 = 0;
    v28 = 1;
    v107 = 0xffffffffffffffff;
    v109._8_8_ = 0xffffffffffffffff;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB2j_6option8IntoIterRINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapB11_uNtNtB3B_9allocator12ArcAllocatorEEINtNtB2f_3map3MapINtNtNtB2h_7sources7from_fn6FromFnNCNvMsk_B3z_B3w_4iter0ENCNCNvMss_Csd3o7nXBhynO_6threadNtB6x_22DraftAuthorClaimsIndex18actors_for_message00ENCB6r_0EE9from_iterB6x_(&mut v32,&mut v28);
    v45 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1b_NtNtB8_9allocator12ArcAllocatorE3getB1b_ECsd3o7nXBhynO_6thread(*((__RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorBU_NtCsd3o7nXBhynO_6thread25DraftGroupMembershipIndexE7adapterB1z_(a0 + 0x658,a3) + 0x20) as *mut u64),v29) as *mut u8;
    if v45 != core::ptr::null_mut__ { // branch-flip
      v5 = *v45;
      v84._0_16_ = *(&mut v45[1] as *mut [u8; 16]);
      v85 = *(&mut v45[0x11] as *mut u64);
      v86 = *(&mut v45[0x19] as *mut u64);
      v87 = *(&mut v45[0x21] as *mut u64);
      v88 = *(&mut v45[0x29] as *mut u64);
      v89 = *(&mut v45[0x31] as *mut u64);
      v90 = *(&mut v45[0x39] as *mut u64);
      v91 = *(&mut v45[0x41] as *mut u64);
      v92 = *(&mut v45[0x49] as *mut u64);
      v93 = *(&mut v45[0x51] as *mut u64);
      v94 = *(&mut v45[0x59] as *mut u64);
      v95 = *(&mut v45[0x61] as *mut u64);
      v100 = *(&mut v45[0x79] as *mut u32);
      v101 = *(&mut v45[0x7d] as *mut u16);
      v102 = v45[0x7f];
      v99 = ((*(&mut v45[0x71] as *mut u64) as u64) >> 0x38) as u8;
      v98 = *(&mut v45[0x71] as *mut u64) as [u8; 7];
      v97 = ((*(&mut v45[0x69] as *mut u64) as u64) >> 0x38) as u8;
      v96 = *(&mut v45[0x69] as *mut u64) as [u8; 7];
    }
    else {
      v5 = 0xff;
    }
    v106 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBU_B1b_uNtNtB8_9allocator12ArcAllocatorEB2d_E3getB1b_ECsd3o7nXBhynO_6thread(*((__RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorBU_NtCsd3o7nXBhynO_6thread25DraftGroupMembershipIndexE7adapterB1z_(a0 + 0x658,a3) + 0x28) as *mut u64),v29) as i64;
    v105 = 0;
    v28 = 1;
    v107 = -1;
    v109._8_8_ = 0xffffffffffffffff;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2u_7flatten7FlatMapINtNtB2y_6option8IntoIterRINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapB11_uNtNtB4d_9allocator12ArcAllocatorEEINtNtB2u_3map3MapINtNtNtB2w_7sources7from_fn6FromFnNCNvMsk_B4b_B48_4iter0ENCNCNvMsu_Csd3o7nXBhynO_6threadNtB79_25DraftGroupMembershipIndex18members_for_parent00ENCB73_0EEE9from_iterB79_(&mut v33,&mut v28);
    __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6removeB1C_(&mut v28,a0 + 0x50,v29,a3);
    if CONCAT44(v105,v28) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(&mut v28);
    }
    v60 = v29;
    __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEE6removeB2x_(&mut v28,a0 + 0x2d0,v29,a3);
    v43 = CONCAT44(v105,v28);
    if v43 != -1 {
      v44 = v106;
      if v107 != 0 {
        v48 = (v106 as i64 + 0x60) as *mut i64;
        v58 = v107;
        loop {
          if 2 <= (v48[10] as u64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48[6],v48[10] << 5,8);
          }
          v1 = &mut v48[0x18];
          (**((*v48 + 0x20) as *mut *mut *const ()))(v48[3],v48[1],v48[2]);
          v58 -= 1;
          v48 = v1;
          if !(v58 != 0) {
            break;
          }
        }
      }
      if v43 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v43 * 0xc0,0x10);
      }
    }
    __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEE6removeB2x_(&mut v28,a0 + 0x3d0,v60,a3);
    v43 = CONCAT44(v105,v28);
    if v43 != -1 {
      v44 = v106;
      if v107 != 0 {
        v58 = v107;
        v48 = (v106 as i64 + 0x60) as *mut i64;
        loop {
          if 2 <= (v48[10] as u64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48[6],v48[10] << 5,8);
          }
          v1 = &mut v48[0x18];
          (**((*v48 + 0x20) as *mut *mut *const ()))(v48[3],v48[1],v48[2]);
          v58 -= 1;
          v48 = v1;
          if !(v58 != 0) {
            break;
          }
        }
      }
      if v43 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v43 * 0xc0,0x10);
      }
    }
    v191 = ((a2[8] as u64) >> 8) as [u8; 7];
    v190 = a2[8] as u8;
    v193 = ((a2[9] as u64) >> 8) as [u8; 7];
    v192 = a2[9] as u8;
    v195 = ((a2[10] as u64) >> 8) as [u8; 7];
    v194 = a2[10] as u8;
    v197 = ((a2[0xb] as u64) >> 8) as [u8; 7];
    v196 = a2[0xb] as u8;
    v204 = a2[0xf];
    v199 = ((a2[0xc] as u64) >> 8) as [u8; 7];
    v198 = a2[0xc] as u8;
    v201 = ((a2[0xd] as u64) >> 8) as [u8; 7];
    v200 = a2[0xd] as u8;
    v203 = ((a2[0xe] as u64) >> 8) as [u8; 7];
    v202 = a2[0xe] as u8;
    v177 = ((*a2 as u64) >> 8) as [u8; 7];
    v34 = *a2 as u8;
    v179 = ((a2[1] as u64) >> 8) as [u8; 7];
    v178 = a2[1] as u8;
    v181 = ((a2[2] as u64) >> 0x20) as u32;
    v180 = a2[2] as u32;
    v183 = ((a2[3] as u64) >> 8) as [u8; 7];
    v182 = a2[3] as u8;
    v17._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
    v18._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
    v186 = SUB168(v17._0_16_,8);
    v185 = SUB167(v17._0_16_,1);
    v184 = SUB161(v17._0_16_,0);
    v189 = SUB168(v18._0_16_,8);
    v188 = SUB167(v18._0_16_,1);
    v187 = SUB161(v18._0_16_,0);
    __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertB1C_(&mut v28,a0 + 0x50,&mut v34,v27,a3);
    if CONCAT44(v105,v28) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(&mut v28);
    }
    if v57 != 0xffffffffffffffff {
      v170 = SUB163(v11._0_16_,5);
      v169 = SUB165(v11._0_16_,0);
      v172 = SUB163(v11._0_16_,0xd);
      v171 = SUB165(v11._0_16_,8);
      v111._0_16_ = *(&mut a2[8] as *mut [u8; 16]);
      v13._0_16_ = *(&mut a2[10] as *mut [u8; 16]);
      v112._0_16_ = *(&mut a2[0xc] as *mut [u8; 16]);
      v113._0_16_ = *(&mut a2[0xe] as *mut [u8; 16]);
      v106 = a2[1] as i64;
      v107 = a2[2];
      v108 = a2[3] as *mut *mut [u8; 16];
      v105 = ((*a2 as u64) >> 0x20) as u32;
      v28 = *a2 as u32;
      v109._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
      v110._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      v35 = v57;
      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEE6insertB2x_(&mut v34,a0 + 0x2d0,&mut v28,&mut v35,a3);
      v43 = CONCAT71(v177,v34);
      if v43 != -1 {
        v53 = CONCAT71(v179,v178);
        v58 = CONCAT44(v181,v180);
        if v58 != 0 {
          v44 = (v53 + 0x60) as *mut i64;
          loop {
            if 2 <= (v44[10] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44[6],v44[10] << 5,8);
            }
            v48 = &mut v44[0x18];
            (**((*v44 + 0x20) as *mut *mut *const ()))(v44[3],v44[1],v44[2]);
            v58 -= 1;
            v44 = v48;
            if !(v58 != 0) {
              break;
            }
          }
        }
        if v43 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v43 * 0xc0,0x10);
        }
      }
    }
    if v74 != 0xffffffffffffffff {
      v35 = v74;
      v170 = SUB163(v12._0_16_,5);
      v169 = SUB165(v12._0_16_,0);
      v172 = SUB163(v12._0_16_,0xd);
      v171 = SUB165(v12._0_16_,8);
      v111._0_16_ = *(&mut a2[8] as *mut [u8; 16]);
      v13._0_16_ = *(&mut a2[10] as *mut [u8; 16]);
      v112._0_16_ = *(&mut a2[0xc] as *mut [u8; 16]);
      v113._0_16_ = *(&mut a2[0xe] as *mut [u8; 16]);
      v106 = a2[1] as i64;
      v107 = a2[2];
      v108 = a2[3] as *mut *mut [u8; 16];
      v105 = ((*a2 as u64) >> 0x20) as u32;
      v28 = *a2 as u32;
      v109._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
      v110._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEE6insertB2x_(&mut v34,a0 + 0x3d0,&mut v28,&mut v35,a3);
      v43 = CONCAT71(v177,v34);
      if v43 != -1 {
        v53 = CONCAT71(v179,v178);
        v58 = CONCAT44(v181,v180);
        if v58 != 0 {
          v44 = (v53 + 0x60) as *mut i64;
          loop {
            if 2 <= (v44[10] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44[6],v44[10] << 5,8);
            }
            v48 = &mut v44[0x18];
            (**((*v44 + 0x20) as *mut *mut *const ()))(v44[3],v44[1],v44[2]);
            v58 -= 1;
            v44 = v48;
            if !(v58 != 0) {
              break;
            }
          }
        }
        if v43 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v43 * 0xc0,0x10);
        }
      }
    }
    if v77 != 0 {
      v43 = v77 << 4;
      v61 = v76;
      loop {
        v62 = &mut v61[2];
        v35 = *v61;
        v170 = (v61[1] >> 0x28) as [u8; 3];
        v169 = v61[1] as [u8; 5];
        v111._0_16_ = *(&mut a2[8] as *mut [u8; 16]);
        v13._0_16_ = *(&mut a2[10] as *mut [u8; 16]);
        v112._0_16_ = *(&mut a2[0xc] as *mut [u8; 16]);
        v113._0_16_ = *(&mut a2[0xe] as *mut [u8; 16]);
        v106 = a2[1] as i64;
        v107 = a2[2];
        v108 = a2[3] as *mut *mut [u8; 16];
        v105 = ((*a2 as u64) >> 0x20) as u32;
        v28 = *a2 as u32;
        v109._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
        v110._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtB9_13buffer_anchor12BufferAnchorE6insertCsd3o7nXBhynO_6thread(&mut v34,a0 + 0x498,&mut v35,&mut v28,a3);
        v43 -= 0x10;
        v61 = v62;
        if !(v43 != 0) {
          break;
        }
      }
    }
    if v30 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v30 << 4,1);
    }
    if v31 != 0x2 {
      v35 = CONCAT71(v78,v31);
      v169 = v79;
      v171 = v81;
      v170 = v80;
      v111._0_16_ = *(&mut a2[8] as *mut [u8; 16]);
      v13._0_16_ = *(&mut a2[10] as *mut [u8; 16]);
      v112._0_16_ = *(&mut a2[0xc] as *mut [u8; 16]);
      v113._0_16_ = *(&mut a2[0xe] as *mut [u8; 16]);
      v106 = a2[1] as i64;
      v107 = a2[2];
      v108 = a2[3] as *mut *mut [u8; 16];
      v105 = ((*a2 as u64) >> 0x20) as u32;
      v28 = *a2 as u32;
      v109._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
      v110._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread19UserMessageBookmarkE6insertB1s_(&mut v34,a0 + 0x7f8,&mut v28,&mut v35,a3);
    }
    if v83 != 0 {
      v64 = v82;
      loop {
        v6 = *v64;
        if v6 == 0x2 {
          break;
        }
        v46 = *(&mut v64[1] as *mut u64);
        v70 = *(&mut v64[9] as *mut u64);
        v19 = *(&mut v64[1] as *mut [u8; 9]);
        v177 = ((v46 as u64) >> 8) as [u8; 7];
        v34 = v46 as u8;
        v179 = ((v70 as u64) >> 8) as [u8; 7];
        v178 = v70 as u8;
        v118 = *(&mut v64[0x11] as *mut u32);
        v109._0_8_ = *(v29[2] as *mut u64);
        v109._8_8_ = *(&mut v29[2][8] as *mut u64);
        v110._0_16_ = v29[3];
        v111._0_16_ = v29[4];
        v13._0_16_ = v29[5];
        v112._0_16_ = v29[6];
        v113._0_16_ = v29[7];
        v17._0_16_ = *v29;
        v106 = SUB168(v17._0_16_,8);
        v105 = SUB164(v17._0_16_,4);
        v28 = SUB164(v17._0_16_,0);
        v108 = SUB168(v29[1],8);
        v107 = SUB168(v29[1],0);
        v17._9_7_ = v179;
        v17._0_9_ = v19;
        v117 = ((v70 as u64) >> 0x38) as u8;
        v116 = SUB168(v17._0_16_,7);
        v115 = v19 as [u8; 7];
        v114 = v6;
        v180 = v118;
        __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtCsd3o7nXBhynO_6thread16DraftAuthorClaimuNtB12_22DraftAuthorClaimsIndexE6removeB12_(a0 + 0x638,&mut v28,a3);
        v111._0_16_ = *(&mut a2[8] as *mut [u8; 16]);
        v13._0_16_ = *(&mut a2[10] as *mut [u8; 16]);
        v112._0_16_ = *(&mut a2[0xc] as *mut [u8; 16]);
        v113._0_16_ = *(&mut a2[0xe] as *mut [u8; 16]);
        v106 = a2[1] as i64;
        v107 = a2[2];
        v108 = a2[3] as *mut *mut [u8; 16];
        v105 = ((*a2 as u64) >> 0x20) as u32;
        v28 = *a2 as u32;
        v109._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
        v110._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
        v18[8] = v178;
        v18._0_8_ = CONCAT71(v177,v34);
        v18._9_7_ = v179;
        v117 = ((v179 as [u8; 7]) >> 0x30) as u8;
        v116 = SUB168(v18._0_16_,7);
        v115 = CONCAT71(v177,v34) as [u8; 7];
        v118 = v180;
        v114 = v6;
        __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtCsd3o7nXBhynO_6thread16DraftAuthorClaimuNtB12_22DraftAuthorClaimsIndexE6insertB12_(a0 + 0x638,&mut v28,a3);
        v64 = &mut v64[0x15];
        if !(v64 != &mut v82[v83 * 0x15]) {
          break;
        }
      }
    }
    if v32 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v32 * 0x15,1);
    }
    if v5 != 0xff {
      v192 = ((v91 as u64) >> 0x38) as u8;
      v191 = v91 as [u8; 7];
      v194 = ((v92 as u64) >> 0x38) as u8;
      v193 = v92 as [u8; 7];
      v196 = ((v93 as u64) >> 0x38) as u8;
      v195 = v93 as [u8; 7];
      v198 = ((v94 as u64) >> 0x38) as u8;
      v197 = v94 as [u8; 7];
      v200 = ((v95 as u64) >> 0x38) as u8;
      v199 = v95 as [u8; 7];
      v201 = v96;
      v204 = CONCAT17(v102,CONCAT25(v101,CONCAT41(v100,v99)));
      v203 = v98;
      v202 = v97;
      v178 = SUB161(v84._0_16_,7);
      v177 = SUB167(v84._0_16_,0);
      v180._0_1_ = SUB161(v84._0_16_,0xf);
      v179 = SUB167(v84._0_16_,8);
      v182 = ((v85 as u64) >> 0x38) as u8;
      v181 = ((v85 as u64) >> 0x18) as u32;
      v180._1_3_ = v85 as [u8; 3];
      v184 = ((v86 as u64) >> 0x38) as u8;
      v183 = v86 as [u8; 7];
      v9._8_8_ = v88;
      v9._0_8_ = v87;
      v10._8_8_ = v90;
      v10._0_8_ = v89;
      v187 = ((v88 as u64) >> 0x38) as u8;
      v186 = SUB168(v9._0_16_,7);
      v185 = v87 as [u8; 7];
      v190 = ((v90 as u64) >> 0x38) as u8;
      v189 = SUB168(v10._0_16_,7);
      v188 = v89 as [u8; 7];
      v34 = v5;
      __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtNtB9_13buffer_anchor12BufferAnchorB10_NtCsd3o7nXBhynO_6thread25DraftGroupMembershipIndexE6removeB1G_(a0 + 0x658,v29,a3);
      v111._0_16_ = *(&mut a2[8] as *mut [u8; 16]);
      v13._0_16_ = *(&mut a2[10] as *mut [u8; 16]);
      v112._0_16_ = *(&mut a2[0xc] as *mut [u8; 16]);
      v113._0_16_ = *(&mut a2[0xe] as *mut [u8; 16]);
      v106 = a2[1] as i64;
      v107 = a2[2];
      v108 = a2[3] as *mut *mut [u8; 16];
      v105 = ((*a2 as u64) >> 0x20) as u32;
      v28 = *a2 as u32;
      v109._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
      v110._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtNtB9_13buffer_anchor12BufferAnchorB10_NtCsd3o7nXBhynO_6thread25DraftGroupMembershipIndexE6insertB1G_(a0 + 0x658,&mut v28,&mut v34,a3);
    }
    if v104 != 0 {
      v63 = (&mut v34 as u64 | 1) as *mut u64;
      v45 = v103;
      loop {
        v5 = *v45;
        if v5 == 0xff {
          break;
        }
        v46 = *(&mut v45[0x49] as *mut u64);
        v70 = *(&mut v45[0x51] as *mut u64);
        v71 = *(&mut v45[0x59] as *mut u64);
        v63[8] = *(&mut v45[0x41] as *mut u64);
        v63[9] = v46;
        v63[10] = v70;
        v63[0xb] = v71;
        v46 = *(&mut v45[0x69] as *mut u64);
        v63[0xc] = *(&mut v45[0x61] as *mut u64);
        v63[0xd] = v46;
        v46 = *(&mut v45[0x78] as *mut u64);
        *((v63 as i64 + 0x6f) as *mut u64) = *(&mut v45[0x70] as *mut u64);
        *((v63 as i64 + 0x77) as *mut u64) = v46;
        v46 = *(&mut v45[9] as *mut u64);
        v70 = *(&mut v45[0x11] as *mut u64);
        v71 = *(&mut v45[0x19] as *mut u64);
        *v63 = *(&mut v45[1] as *mut u64);
        v63[1] = v46;
        v63[2] = v70;
        v63[3] = v71;
        v46 = *(&mut v45[0x29] as *mut u64);
        v70 = *(&mut v45[0x31] as *mut u64);
        v71 = *(&mut v45[0x39] as *mut u64);
        v63[4] = *(&mut v45[0x21] as *mut u64);
        v63[5] = v46;
        v63[6] = v70;
        v63[7] = v71;
        v111._0_16_ = *(&mut a2[8] as *mut [u8; 16]);
        v13._0_16_ = *(&mut a2[10] as *mut [u8; 16]);
        v112._0_16_ = *(&mut a2[0xc] as *mut [u8; 16]);
        v113._0_16_ = *(&mut a2[0xe] as *mut [u8; 16]);
        v106 = a2[1] as i64;
        v107 = a2[2];
        v108 = a2[3] as *mut *mut [u8; 16];
        v105 = ((*a2 as u64) >> 0x20) as u32;
        v28 = *a2 as u32;
        v109._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
        v110._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
        v34 = v5;
        __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtNtB9_13buffer_anchor12BufferAnchorB10_NtCsd3o7nXBhynO_6thread25DraftGroupMembershipIndexE6insertB1G_(a0 + 0x658,&mut v34,&mut v28,a3);
        v45 = &mut v45[0x80];
        if !(v45 != &mut v103[v104 * 0x80]) {
          break;
        }
      }
    }
    if v33 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v103,v33 << 7,8);
    }
    v36 = v29;
    v43 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtBX_24MentionNotificationStateINtB5_9HashStoreBU_B2D_EE7adapterBZ_(a0 + 0x918,a3);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v44 != core::ptr::null_mut__ {
      *v44 = *((v43 + 0x20) as *mut i64) + 0x10;
      v44[1] = 0;
      v105 = 0;
      v28 = 1;
      v106 = v44;
      v108 = &mut v36;
      v107 = 1;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtB15_24MentionNotificationStateEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB3S_6filter6FilterINtNtNtB3U_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5E_10CowHashMapB12_B2L_NtNtB5G_9allocator12ArcAllocatorE4iter0ENCNvMs0_B15_NtB17_10ThreadData26move_mention_notifications0ENCB7y_s_0EE9from_iterB17_(&mut v37,&mut v28);
      v63 = &mut v119[v120 * 0x24];
      v40 = v119;
      v121 = v119;
      v122 = v37;
      v123 = v63;
      if v120 != 0 {
// label_10521875c:
        v2 = &mut v119[0x24];
        v57 = v119[0x12];
        v44 = v119[0x13] as *mut i64;
        v121 = v2;
        if v57 & v44 as u64 != 0xffffffffffffffff {
          v38 = *v119;
          v124 = v119[1];
          v125 = v119[2];
          v126 = v119[3];
          v127 = v119[4];
          v128 = v119[5];
          v129 = v119[6];
          v130 = v119[7];
          v131 = v119[8];
          v132 = v119[9];
          v133 = v119[10];
          v134 = v119[0xb];
          v135 = v119[0xc];
          v136 = v119[0xd];
          v137 = v119[0xe];
          v138 = v119[0xf];
          v139._0_16_ = *(&mut v119[0x10] as *mut [u8; 16]);
          v43 = v119[0x14];
          v4 = v119[0x15] as *mut *mut [u8; 16];
          v58 = *(*(&mut v119[0x16] as *mut [u8; 16]) as *mut i64);
          v46 = v119[0x17];
          v17._0_16_ = *(&mut v119[0x16] as *mut [u8; 16]);
          v47 = v119[0x19];
          v18._0_16_ = *(&mut v119[0x18] as *mut [u8; 16]);
          v140._0_16_ = *(&mut v119[0x1a] as *mut [u8; 16]);
          v141 = v119[0x1c];
          v142 = v119[0x1d];
          v143 = v119[0x1e];
          v144 = v119[0x1f];
          v145._0_16_ = *(&mut v119[0x20] as *mut [u8; 16]);
          v146._0_16_ = *(&mut v119[0x22] as *mut [u8; 16]);
          __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtBT_24MentionNotificationStateE6removeBV_(&mut v28,a0 + 0x918,&mut v38,a3);
          v59 = CONCAT44(v105,v28);
          if v59 & v106 as u64 != 0xffffffffffffffff {
            v53 = v59 - 1;
            if CARRY8(!(v106 as i64 + (v59 > 1) as u64),(v59 <= 1) as u64) {
              v53 = 0;
            }
            if v53 != 0 { // branch-flip
              if v53 != 1 {
                (**((v107 + 0x20) as *mut *mut *const ()))(v109._8_8_,v108,v109._0_8_);
              }
            }
            else if (v109._0_8_ != 0 && (0xd <= (v110._8_8_ as u64))) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109._8_8_,v110._8_8_,1);
            }
          }
          v9._0_16_ = v139._0_16_;
          v155 = a2[8];
          v156 = a2[9];
          v157 = a2[10];
          v158 = a2[0xb];
          v70 = a2[0xe];
          v166 = a2[0xf];
          v160 = ((a2[0xc] as u64) >> 8) as [u8; 7];
          v159 = a2[0xc] as u8;
          v162 = ((a2[0xd] as u64) >> 8) as [u8; 7];
          v161 = a2[0xd] as u8;
          v165 = ((v70 as u64) >> 0x28) as [u8; 3];
          v164 = ((v70 as u64) >> 8) as i32;
          v163 = v70 as u8;
          v70 = *a2;
          v71 = a2[1];
          v152 = a2[3];
          v148._0_3_ = ((v70 as u64) >> 0x28) as [u8; 3];
          v147 = ((v70 as u64) >> 8) as u32;
          v39 = v70 as u8;
          v150._0_3_ = ((v71 as u64) >> 0x28) as [u8; 3];
          v149 = ((v71 as u64) >> 8) as u32;
          v148._3_1_ = v71 as u8;
          v151 = ((a2[2] as u64) >> 8) as [u8; 7];
          v150._3_1_ = a2[2] as u8;
          v153._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
          v154._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
          v71 = v139._8_8_;
          v70 = v139._0_8_;
          v168 = v139._8_8_;
          v167 = v139._0_8_;
          v53 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtBX_24MentionNotificationStateINtB5_9HashStoreBU_B2D_EE7adapterBZ_(a0 + 0x918,a3);
          v5 = v39;
          v66 = *((v53 + 0x20) as *mut i64);
          v59 = v39 as u64;
          v53 = v59 - 2;
          if v39 <= 2 {
            v53 = 0;
          }
          v41 = ((v53 as i32 * 0x27220a95) as u32) >> 0x1b | v53 as i32 * -0x1bbead60;
          v28 = v41 * 0x27220a95;
          if v53 != 0 { // branch-flip
            if v53 != 1 { // branch-flip
              v41 = v152 as u32 ^ (v28 >> 0x1b | v41 * -0x1bbead60);
              v49 = (v152 >> 0x20) as u32 ^ (v41 * 0x27220a95 >> 0x1b | v41 * -0x1bbead60);
              v20 = CONCAT71(v151,v150._3_1_) as *mut u32;
              v54 = v152;
              while  {
                v41 = v49 * 0x27220a95;
                4 <= v54
              } {
                v50 = &mut v20[1];
                v49 = *v20 ^ (v41 >> 0x1b | v49 * -0x1bbead60);
                v54 -= 4;
                v20 = v50;
              }
              v21 = v54;
              while v21 != 0 {
                v50 = (v20 as i64 + 1) as *mut u32;
                v41 = (*(v20 as *mut u8) as u32 ^ (v41 >> 0x1b | v41 << 5)) * 0x27220a95;
                v54 -= 1;
                v20 = v50;
                v21 = v54;
              }
            }
            else {
              v41 = v147 ^ (v28 >> 0x1b | v41 * -0x1bbead60);
              v41 = v148 ^ (v41 * 0x27220a95 >> 0x1b | v41 * -0x1bbead60);
              v41 = v149 ^ (v41 * 0x27220a95 >> 0x1b | v41 * -0x1bbead60);
              v41 = (v150 ^ (v41 * 0x27220a95 >> 0x1b | v41 * -0x1bbead60)) * 0x27220a95;
            }
          }
          else {
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher32ECsd3o7nXBhynO_6thread(&mut v39,&mut v28);
            v41 = v28;
          }
          v6 = v159;
          v26 = v158;
          v25 = v157;
          v54 = v152;
          v24 = v151;
          v22 = v147;
          v55 = v59 - 2;
          v49 = 0;
          v41 = SUB164(v9._0_16_,0) ^ (v41 >> 0x1b | v41 << 5);
          v41 = SUB164(v9._0_16_,4) ^ (v41 * 0x27220a95 >> 0x1b | v41 * -0x1bbead60);
          v41 = SUB164(v9._0_16_,8) ^ (v41 * 0x27220a95 >> 0x1b | v41 * -0x1bbead60);
          v53 = *((v66 + 0x10) as *mut i64);
          while v53 == 0 {
            v8 = 1 << (((SUB164(v9._0_16_,0xc) ^ (v41 * 0x27220a95 >> 0x1b | v41 * -0x1bbead60)) * 0x27220a95 >> ((v49 & 0x1f) as u64) & 0x1f) as u64);
            if *((v66 + 0x120) as *mut u32) & v8 == 0 {
              /* kuna: unstructured goto to label_105218ed4 */ panic!("kuna: unstructured goto to label_105218ed4");
            }
            v8 = *((v66 + 0x120) as *mut u32) & v8 - 1;
            v67 = POPCOUNT((v8 >> 8) as u8);
            v68 = POPCOUNT((v8 >> 0x10) as u8);
            v69 = POPCOUNT((v8 >> 0x18) as u8);
            v66 = *((v66 + CONCAT41(CONCAT13(v69,CONCAT12(v68,CONCAT11(v67,POPCOUNT(v8 as u8)))) >> 8,POPCOUNT(v8 as u8) + v67 + v68 + v69) as u64 * 8 + 0x20) as *mut i64);
            v49 += 5;
            v53 = *((v66 + 0x10) as *mut i64);
          }
          v23 = v150._3_1_;
          v67 = v166 as u8;
          if v53 != 1 { // branch-flip
            v53 = *((v66 + 0x28) as *mut i64);
            if v53 != 0 {
              v65 = 0;
              v56 = *((v66 + 0x20) as *mut i64);
              v66 = 0;
              if 3 <= v5 {
                v66 = v55;
              }
              v15 = CONCAT71(v151,v150._3_1_) as *mut ();
              v14 = CONCAT44(v150,v149);
              v55 = CONCAT44(v148,v147);
              v52 = CONCAT17(v163,v162);
              v16 = CONCAT17(v161,v160);
              v72 = (v148 >> 0x18) as u64 | v14 << 8;
              loop {
                v7 = *((v56 + v65 + 0x90) as *mut u8);
                v51 = v7 as u64 - 2;
                if v7 <= 2 {
                  v51 = 0;
                }
                if v51 == v66 {
                  if v66 != 0 { // branch-flip
                    v51 = v56 + v65;
                    if v66 != 1 { // branch-flip
                      if *((v51 + 0xa8) as *mut u64) == v54 {
                        v41 = memcmp(*((v51 + 0xa0) as *mut *mut ()),v15,v54);
// label_105218bec:
                        if v41 == 0 {
                          /* kuna: unstructured goto to label_105218ab4 */ panic!("kuna: unstructured goto to label_105218ab4");
                        }
                      }
                    }
                    else if *((v51 + 0x99) as *mut i64) == v14 && *((v51 + 0x91) as *mut i64) == v55 {
// label_105218ab4:
                      v48 = (v56 + v65) as *mut i64;
                      if v48[0x23] == v71 && v48[0x22] == v70 {
                        /* kuna: unstructured goto to label_105218e50 */ panic!("kuna: unstructured goto to label_105218e50");
                      }
                    }
                  }
                  else if v7 == v5 {
                    v41 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v56 + v65 + 0x98,&mut v39 as u64 | 8);
                    if (v5 != 2 || (v41 == 0)) {
                      v41 ^= 1;
                      if v5 == 2 {
                        v41 = 1;
                      }
                      v41 &= 1;
                      /* kuna: unstructured goto to label_105218bec */ panic!("kuna: unstructured goto to label_105218bec");
                    }
                    v51 = v56 + v65;
                    if ((*((v51 + 0x108) as *mut u8) == v67 && (*((v51 + 0xe8) as *mut i64) == v26)) && (v3 = v56 + v65, *((v3 + 0xf0) as *mut u8) == v6)) {
                      if v6 != b'\0' { // branch-flip
                        if *((v3 + 0xf9) as *mut i64) == v52 && *((v3 + 0xf1) as *mut i64) == v16 {
// label_105218c20:
                          if (*((v51 + 0xe0) as *mut i64) == v25 && (*((v56 + v65 + 0x91) as *mut u8) as u32 == v22 & 0xff)) {
                            /* kuna: unstructured goto to label_105218ab4 */ panic!("kuna: unstructured goto to label_105218ab4");
                          }
                        }
                      }
                      else if (*((v3 + 0xf1) as *mut i64) == CONCAT17(v161,v160) && *((v3 + 0xf9) as *mut i64) == CONCAT17(v163,v162)) && *((v3 + 0x101) as *mut i32) == v164 {
                        /* kuna: unstructured goto to label_105218c20 */ panic!("kuna: unstructured goto to label_105218c20");
                      }
                    }
                  }
                }
                v65 += 0x130;
                if !(v53 * 0x130 - v65 != 0) {
                  break;
                }
              }
            }
          }
          else {
            v59 = *((v66 + 0x4e0) as *mut u64);
            if 5 <= v59 { // branch-flip
              v53 = *((v66 + 0x20) as *mut i64);
              v59 = *((v66 + 0x28) as *mut u64);
            }
            else {
              v53 = v66 + 0x20;
            }
            if v59 != 0 {
              v66 = 0;
              v65 = 0;
              if 3 <= v5 {
                v65 = v55;
              }
              v15 = CONCAT71(v151,v150._3_1_) as *mut ();
              v56 = CONCAT44(v150,v149);
              v55 = CONCAT44(v148,v147);
              v16 = CONCAT17(v163,v162);
              v14 = CONCAT17(v161,v160);
              v72 = (v148 >> 0x18) as u64 | v56 << 8;
              loop {
                v7 = *((v53 + v66 + 0x90) as *mut u8);
                v52 = v7 as u64 - 2;
                if v7 <= 2 {
                  v52 = 0;
                }
                if v52 == v65 {
                  if v65 != 0 { // branch-flip
                    v52 = v53 + v66;
                    if v65 != 1 { // branch-flip
                      if *((v52 + 0xa8) as *mut u64) == v54 {
                        v41 = memcmp(*((v52 + 0xa0) as *mut *mut ()),v15,v54);
// label_105218df4:
                        if v41 == 0 {
                          /* kuna: unstructured goto to label_105218cbc */ panic!("kuna: unstructured goto to label_105218cbc");
                        }
                      }
                    }
                    else if *((v52 + 0x99) as *mut i64) == v56 && *((v52 + 0x91) as *mut i64) == v55 {
// label_105218cbc:
                      v48 = (v53 + v66) as *mut i64;
                      if v48[0x23] == v71 && v48[0x22] == v70 {
                        /* kuna: unstructured goto to label_105218e50 */ panic!("kuna: unstructured goto to label_105218e50");
                      }
                    }
                  }
                  else if v7 == v5 {
                    v41 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v53 + v66 + 0x98,&mut v39 as u64 | 8);
                    if (v5 != 2 || (v41 == 0)) {
                      v41 ^= 1;
                      if v5 == 2 {
                        v41 = 1;
                      }
                      v41 &= 1;
                      /* kuna: unstructured goto to label_105218df4 */ panic!("kuna: unstructured goto to label_105218df4");
                    }
                    v52 = v53 + v66;
                    if ((*((v52 + 0x108) as *mut u8) == v67 && (*((v52 + 0xe8) as *mut i64) == v26)) && (v51 = v53 + v66, *((v51 + 0xf0) as *mut u8) == v6)) {
                      if v6 != b'\0' { // branch-flip
                        if *((v51 + 0xf9) as *mut i64) == v16 && *((v51 + 0xf1) as *mut i64) == v14 {
// label_105218e28:
                          if (*((v52 + 0xe0) as *mut i64) == v25 && (*((v53 + v66 + 0x91) as *mut u8) as u32 == v22 & 0xff)) {
                            /* kuna: unstructured goto to label_105218cbc */ panic!("kuna: unstructured goto to label_105218cbc");
                          }
                        }
                      }
                      else if (*((v51 + 0xf1) as *mut i64) == CONCAT17(v161,v160) && *((v51 + 0xf9) as *mut i64) == CONCAT17(v163,v162)) && *((v51 + 0x101) as *mut i32) == v164 {
                        /* kuna: unstructured goto to label_105218e28 */ panic!("kuna: unstructured goto to label_105218e28");
                      }
                    }
                  }
                }
                v66 += 0x130;
                if !(v59 * 0x130 - v66 != 0) {
                  break;
                }
              }
            }
          }
          /* kuna: unstructured goto to label_105218ed4 */ panic!("kuna: unstructured goto to label_105218ed4");
        }
        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtB10_24MentionNotificationStateEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&mut v40); // return-dupe
        return v42 != 0;
      }
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtB10_24MentionNotificationStateEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&mut v40);
      return v42 != 0;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
// label_105218e50:
  v73 = CONCAT71(v24,v23);
  if *v48 != 2 || v48[1] != 0 { // branch-flip
// label_105218ed4:
    v199 = v160;
    v198 = v159;
    v201 = v162;
    v200 = v161;
    v203 = (CONCAT35(v165,CONCAT41(v164,v163)) >> 8) as [u8; 7];
    v202 = v163;
    v204 = v166;
    v205 = v167;
    v206 = v168;
    v185 = SUB167(v153._0_16_,1);
    v184 = SUB161(v153._0_16_,0);
    v186 = v153._8_8_;
    v188 = SUB167(v154._0_16_,1);
    v187 = SUB161(v154._0_16_,0);
    v189 = v154._8_8_;
    v191 = ((v155 as u64) >> 8) as [u8; 7];
    v190 = v155 as u8;
    v193 = ((v156 as u64) >> 8) as [u8; 7];
    v192 = v156 as u8;
    v195 = ((v157 as u64) >> 8) as [u8; 7];
    v194 = v157 as u8;
    v197 = ((v158 as u64) >> 8) as [u8; 7];
    v196 = v158 as u8;
    v177 = (CONCAT35(v148 as [u8; 3],CONCAT41(v147,v39)) >> 8) as [u8; 7];
    v34 = v39;
    v179 = (CONCAT35(v150 as [u8; 3],CONCAT41(v149,v148._3_1_)) >> 8) as [u8; 7];
    v178 = v148._3_1_;
    v181 = ((v151 as [u8; 7]) >> 0x18) as u32;
    v180 = CONCAT71(v151,v150._3_1_) as u32;
    v183 = (v152 >> 8) as [u8; 7];
    v182 = v152 as u8;
    v105 = (v57 >> 0x20) as u32;
    v28 = v57 as u32;
    v13._8_8_ = v142;
    v13._0_8_ = v141;
    v112._8_8_ = v144;
    v112._0_8_ = v143;
    v113._0_16_ = v145._0_16_;
    v115 = SUB167(v146._0_16_,1);
    v114 = SUB161(v146._0_16_,0);
    v116 = v146._8_8_;
    v111._0_16_ = v140._0_16_;
    v106 = v44;
    v107 = v43;
    v108 = v4;
    v109._0_16_ = v17._0_16_;
    v110._0_16_ = v18._0_16_;
    __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtBT_24MentionNotificationStateE6insertBV_(&mut v35,a0 + 0x918,&mut v34,&mut v28,a3);
    if v35 & CONCAT35(v170,v169) == 0xffffffffffffffff {
      /* kuna: unstructured goto to label_105218ff8 */ panic!("kuna: unstructured goto to label_105218ff8");
    }
    v43 = v35 - 1;
    if CARRY8(!(CONCAT35(v170,v169) + (v35 > 1) as u64),(v35 <= 1) as u64) {
      v43 = 0;
    }
    if v43 != 0 {
      if v43 != 1 {
        (**((CONCAT35(v172,v171) + 0x20) as *mut *mut *const ()))(v175,v173,v174);
      }
      /* kuna: unstructured goto to label_105218ff8 */ panic!("kuna: unstructured goto to label_105218ff8");
    }
    if (v174 == 0 || (v176 <= 0xc)) {
      /* kuna: unstructured goto to label_105218ff8 */ panic!("kuna: unstructured goto to label_105218ff8");
    }
    v46 = v175;
    v47 = v176;
  }
  else {
    if (3 <= v5 && (v5 & 6 != 2)) {
      (**((v72 + 0x20) as *mut *mut *const ()))(v153._0_8_,v73,v54);
    }
    v53 = v57 - 1;
    if CARRY8(!(v44 as i64 + (v57 > 1) as u64),(v57 <= 1) as u64) {
      v53 = 0;
    }
    if v53 != 0 {
      if v53 != 1 {
        (**((v43 + 0x20) as *mut *mut *const ()))(v46,v4,v58);
      }
      /* kuna: unstructured goto to label_105218ff8 */ panic!("kuna: unstructured goto to label_105218ff8");
    }
    if (v58 == 0 || (v47 <= 0xc)) {
      /* kuna: unstructured goto to label_105218ff8 */ panic!("kuna: unstructured goto to label_105218ff8");
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v47,1);
// label_105218ff8:
  if (3 <= (v38 as u8) && (v38 as u8 & 6 != 2)) {
    (**((v124 + 0x20) as *mut *mut *const ()))(v127,v125,v126);
  }
  v119 = v2;
  if v2 == v63 {
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtB10_24MentionNotificationStateEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&mut v40);
    return v42 != 0;
  }
  /* kuna: unstructured goto to label_10521875c */ panic!("kuna: unstructured goto to label_10521875c");
}
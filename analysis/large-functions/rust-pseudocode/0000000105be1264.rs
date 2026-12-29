// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105be1264
// Symbol: __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_sealNtNtB8_7storage16StorageAllocatorEB8_
// Demangled: <deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, delta_collections::allocator::ArcAllocator>>::apply_seal::<deltadb::storage::StorageAllocator>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_sealNtNtB8_7storage16StorageAllocatorEB8_(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u64, mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut u8, mut a6: u32) // return-dupe x2
{
  let mut v1: *mut *const (); // x22 | x8
  let mut v2: u64; // x20 | x8
  let mut v3: u64; // stack - 0xc30 | stack - 0xf60 | x10 | x8
  let mut v4: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xc28 | stack - 0xf58 | x10 | x8
  let mut v5: *mut u8; // stack - 0xf18 | x5 | x8
  let mut v6: u32; // stack - 0xf00 | w20 | w8
  let mut v7: u8; // w8
  let mut v8: u8; // w19 | w22 | w26 | w9
  let mut v9: u8; // stack - 0x2d0 | stack - 0xee8 | w19 | w27 | w8
  let mut v10: [u8; 16]; // q0 | stack - 0x9f4 | stack - 0x9f8 | stack - 0xc40 | stack - 0xc70
  let mut v11: [u8; 16]; // q0 | stack - 0x130 | stack - 0x280 | stack - 0xc0 | stack - 0xc7 | stack - 0xc8 | stack - 0xce | stack - 0xcf | stack - 0xd0
  let mut v12: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x87 | stack - 0x88 | stack - 0x90 | stack - 0xc0
  let mut v13: [u8; 16]; // d1 | q1 | stack - 0x120 | stack - 0x73 | stack - 0x77 | stack - 0x78 | stack - 0x7f | stack - 0x80
  let mut v14: [u8; 16]; // q1 | stack - 0x80 | stack - 0xa8 | stack - 0xc0 | x1:x0
  let mut v15: [u8; 8]; // stack - 0xeb8
  let mut v16: [u8; 40]; // stack - 0xe90
  let mut v17: [u8; 40]; // stack - 0xe68
  let mut v18: [u8; 40]; // stack - 0xe40
  let mut v19: u64; // d0 | stack - 0xa10 | stack - 0xc30 | x27 | x9
  let mut v20: [u8; 40]; // stack - 0xe18
  let mut v21: [u8; 40]; // stack - 0xdc8
  let mut v22: [u8; 40]; // stack - 0xda0
  let mut v23: [u8; 40]; // stack - 0xd78
  let mut v24: [u8; 40]; // stack - 0xd50
  let mut v25: [u8; 40]; // stack - 0xd28
  let mut v26: [u8; 32]; // stack - 0xdf0
  let mut v27: [u8; 40]; // stack - 0xd00
  let mut v28: [u8; 40]; // stack - 0xcb0
  let mut v29: [u8; 8]; // stack - 0xcd8
  let mut v30: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0xa08 | stack - 0xcd0 | x9
  let mut v31: [u8; 16]; // q1 | stack - 0x208 | stack - 0x210 | stack - 0xe98 | x8 | x9
  let mut v32: u8; // stack - 0xd0 | w26 | w8
  let mut v33: u64; // d0 | stack - 0xa10 | stack - 0xc30 | stack - 0xf60 | x10 | x8
  let mut v34: u64; // d0 | stack - 0x240
  let mut v35: [i64; 3]; // stack - 0xeb0 | x9
  let mut v36: u64; // stack - 0xa10 | stack - 0xc88 | x27
  let mut v37: u64; // stack - 0x1f0 | x8
  let mut v38: u64; // d0 | stack - 0x160
  let mut v39: u64; // stack - 0x288 | stack - 0xc8 | stack - 0xee0 | x10 | x25 | x8 | x9
  let mut v40: u8; // stack - 0x88 | stack - 0xc8 | w9
  let mut v41: u64; // q0 | stack - 0x2e8 | stack - 0xe8 | w28
  let mut v42: u64; // stack - 0x258
  let mut v43: *mut i64; // stack - 0xec8 | x2 | x26
  let mut v44: *mut u8; // d1 | stack - 0xa00 | stack - 0xc20 | stack - 0xf28 | x4 | x8
  let mut v45: u64; // q1 | stack - 0x9f8 | stack - 0xc18 | w8 | w9
  let mut v46: *mut u8; // d1 | q0 | stack - 0xa00 | stack - 0xc20 | stack - 0xc48 | stack - 0xf68 | x10 | x11
  let mut v47: u32; // stack - 0x9f8 | w8
  let mut v48: bool; // tmpzr | w27 | zr
  let mut v49: i64; // stack - 0xf30 | tmp_ldxn | x20 | x24 | x8
  let mut v50: i32; // w0 | w8
  let mut v51: i64; // x0 | x10 | x11 | x8
  let mut v52: *mut u64; // x0 | x10 | x20 | x8 | x9
  let mut v53: u64; // stack - 0xc8 | stack - 0xee0 | x0 | x10 | x25 | x8
  let mut v54: u64; // x0
  let mut v55: u64; // d0 | q0 | stack - 0x2e8 | stack - 0xd0 | stack - 0xe8 | x0 | x1 | x10 | x11 | x12 | x2
  let mut v56: u64; // x1
  let mut v57: *mut i64; // stack - 0xf08 | x10 | x2 | x23 | x8 | x9
  let mut v58: u32; // stack - 0x1f8 | stack - 0xed4 | w26 | w8
  let mut v59: *mut i64; // x10 | x12 | x14 | x19 | x8 | x9
  let mut v60: u64; // d0 | q1 | stack - 0x78 | stack - 0xd0 | stack - 0xf30 | x0 | x11 | x20 | x24 | x8 | x9
  let mut v61: u64; // q0 | stack - 0x88 | stack - 0xef8 | x0 | x19 | x28 | x8
  let mut v62: *mut *const (); // x22 | x8
  let mut v63: u64; // x8
  let mut v64: u8; // stack - 0xee8 | w27 | w8 | w9
  let mut v65: *mut *mut *mut *mut *mut *mut i64; // x9
  let mut v66: u64; // stack - 0xf20 | x9
  let mut v67: u64; // d0 | stack - 0x288 | stack - 0xa10 | stack - 0xd0 | stack - 0xee0 | x0 | x27 | x28 | x9
  let mut v68: u64; // x9
  let mut v69: *mut u64; // x10 | x9
  let mut v70: *mut i64; // x0 | x8 | x9
  let mut v71: *mut *mut *mut *mut *mut *mut *mut i64; // x10
  let mut v72: *mut i64; // x10
  let mut v73: *mut i64; // x12
  let mut v74: *mut i64; // x10 | x12 | x19 | x2
  let mut v75: *mut u64; // stack - 0xf78 | x21 | x8
  let mut v76: *mut i64; // stack - 0xec0 | stack - 0xf38 | x22 | x3 | x8
  let mut v77: *mut i64; // x12 | x13 | x2 | x23
  let mut v78: u8; // stack - 0x260 | stack - 0xa0 | w21 | w24
  let mut v79: u8; // stack - 0x260 | stack - 0xa0 | w21 | w24
  let mut v80: *mut i64; // stack - 0xf48 | x23 | x27 | x8 | x9
  let mut v81: *mut i64; // x11 | x27 | x9
  let mut v82: u32; // stack - 0x298 | stack - 0xf00 | w10 | w20 | w8
  let mut v83: u32; // stack - 0xefc | w22 | w8
  let mut v84: u64; // stack - 0xef8 | x28 | x8
  let mut v85: u32; // stack - 0xeec | w19 | w8
  let mut v86: u32; // stack - 0xee4 | w21 | w23 | w8
  let mut v87: u64; // stack - 0x288 | stack - 0xc8 | stack - 0xee0 | x10 | x25 | x8 | x9
  let mut v88: u32; // stack - 0xed4 | w25 | w26 | w8
  let mut v89: *mut i64; // stack - 0xec0 | stack - 0xf38 | x22 | x3 | x8
  let mut v90: *mut i64; // stack - 0xe98 | x8
  let mut v91: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x9f0 | stack - 0xdd0 | x8
  let mut v92: *mut u8; // d1 | stack - 0xa00 | stack - 0xcc8
  let mut v93: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x9f0 | stack - 0xcb8 | x8
  let mut v94: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0xa08 | stack - 0xc50 | stack - 0xc80
  let mut v95: *mut u8; // q0 | stack - 0xa00 | stack - 0xc48 | stack - 0xc78
  let mut v96: [u8; 16]; // q0 | stack - 0xc40 | stack - 0xc70
  let mut v97: u8; // stack - 0x9e8 | stack - 0xc60 | w8
  let mut v98: u32; // stack - 0xc5f
  let mut v99: [u8; 3]; // stack - 0xc54 | stack - 0xc5b
  let mut v100: u32; // stack - 0xc55 | stack - 0xc58 | stack - 0xc5c | stack - 0xc5f | w8
  let mut v101: [u8; 3]; // stack - 0xc54
  let mut v102: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0xa08 | stack - 0xc50
  let mut v103: *mut u8; // q0 | stack - 0xa00 | stack - 0xc48
  let mut v104: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0xa08 | stack - 0xc28 | stack - 0xf58 | x10 | x8
  let mut v105: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x9f0 | stack - 0xc10
  let mut v106: i64; // q0 | stack - 0xc08
  let mut v107: u64; // d0 | stack - 0xc00
  let mut v108: i64; // q0 | stack - 0xbf8
  let mut v109: u64; // d0 | stack - 0xbf0
  let mut v110: i64; // q0 | stack - 0xbe8
  let mut v111: i64; // stack - 0x9c0 | stack - 0xbe0 | x10 | x9
  let mut v112: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0xa08 | stack - 0xc28 | stack - 0xc50 | stack - 0xcb8 | x8
  let mut v113: u32; // stack - 0x9f4
  let mut v114: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x9f0 | stack - 0xc10 | x8
  let mut v115: u32; // stack - 0x9e8 | w8
  let mut v116: u32; // stack - 0x9e4 | stack - 0xc55 | w9
  let mut v117: [u8; 16]; // q1 | stack - 0x9e0
  let mut v118: [u8; 16]; // q2 | stack - 0x9d0
  let mut v119: i64; // stack - 0x9c0 | stack - 0xbe0 | x10 | x9
  let mut v120: u32; // stack - 0x9b8 | w8
  let mut v121: i64; // d2 | stack - 0x9b0
  let mut v122: i64; // q2 | stack - 0x9a8
  let mut v123: i64; // d1 | stack - 0x9a0
  let mut v124: i64; // q1 | stack - 0x998
  let mut v125: i64; // d0 | stack - 0x990
  let mut v126: i64; // q0 | stack - 0x988
  let mut v127: i64; // stack - 0x980 | x10
  let mut v128: u64; // stack - 0x950 | x8
  let mut v129: u64; // d0 | stack - 0x2f0 | stack - 0xf0 | x8
  let mut v130: u64; // d1 | stack - 0x2e0 | stack - 0xe0
  let mut v131: u64; // q1 | stack - 0x2d8 | stack - 0xd8
  let mut v132: u8; // stack - 0x2d0 | stack - 0xee8 | w27 | w8
  let mut v133: u8; // stack - 0x2cf
  let mut v134: u64; // stack - 0x2c8 | stack - 0xef8 | x28 | x8
  let mut v135: u64; // d0 | stack - 0x110 | stack - 0x240 | stack - 0x2c0
  let mut v136: u64; // q0 | stack - 0x108 | stack - 0x2b8
  let mut v137: u64; // d1 | stack - 0x100 | stack - 0x2b0
  let mut v138: u64; // q1 | stack - 0x2a8 | stack - 0xf8
  let mut v139: u8; // stack - 0x2a0
  let mut v140: u32; // stack - 0x298 | stack - 0xf00 | w10 | w20 | w8
  let mut v141: u8; // stack - 0x290 | w26 | w8
  let mut v142: u8; // stack - 0x28f
  let mut v143: u64; // d1 | stack - 0x120 | stack - 0x270 | stack - 0xc0
  let mut v144: u64; // q1 | stack - 0x118 | stack - 0x268
  let mut v145: u8; // stack - 0x260 | stack - 0xa0 | w21 | w24
  let mut v146: u64; // stack - 0x250
  let mut v147: u64; // stack - 0x248 | x8
  let mut v148: u8; // stack - 0x238
  let mut v149: [u8; 7]; // stack - 0x237
  let mut v150: u8; // stack - 0x230
  let mut v151: [u8; 7]; // stack - 0x22f
  let mut v152: u8; // stack - 0x228
  let mut v153: [u8; 7]; // stack - 0x227
  let mut v154: i64; // d0 | stack - 0x220
  let mut v155: i64; // q0 | stack - 0x218
  let mut v156: [u8; 16]; // q0 | stack - 0x200 | w28 | w8 | x10 | x8
  let mut v157: u32; // stack - 0x1e8
  let mut v158: u16; // stack - 0x168
  let mut v159: u64; // q0 | stack - 0x158
  let mut v160: [u8; 16]; // q1 | stack - 0x150
  let mut v161: [u8; 16]; // q0 | stack - 0x140
  let mut v162: u64; // d0 | stack - 0x110
  let mut v163: u64; // q0 | stack - 0x108
  let mut v164: u64; // d1 | stack - 0x100 | stack - 0xc0
  let mut v165: u64; // q1 | stack - 0xf8
  let mut v166: u64; // d0 | stack - 0xf0
  let mut v167: u64; // q0 | stack - 0x2e8 | stack - 0xe8
  let mut v168: u64; // d1 | stack - 0xe0
  let mut v169: u64; // q1 | stack - 0xd8
  let mut v170: u8; // stack - 0xcf | w20
  let mut v171: [u8; 6]; // stack - 0xce
  let mut v172: [u8; 7]; // stack - 0xc7
  let mut v173: u64; // d0 | d1 | stack - 0x248 | stack - 0x90 | stack - 0xc0 | x8
  let mut v174: u8; // stack - 0x88 | stack - 0xb8
  let mut v175: [u8; 7]; // stack - 0x87 | stack - 0xb7
  let mut v176: [u8; 16]; // q0 | q1 | stack - 0x120 | stack - 0xb0
  let mut v177: i64; // stack - 0xa0 | x8
  let mut v178: u64; // d0 | stack - 0x90 | stack - 0xc0 | stack - 0xd0 | x10
  let mut v179: u8; // stack - 0x88 | stack - 0xb8 | w9
  let mut v180: [u8; 7]; // stack - 0x87 | stack - 0xb7
  let mut v181: u8; // stack - 0x80
  let mut v182: [u8; 7]; // stack - 0x7f
  let mut v183: u8; // stack - 0x78
  let mut v184: i32; // stack - 0x77 | w1
  let mut v185: [u8; 3]; // stack - 0x73
  
  v43 = a3;
  v89 = a4;
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v15,a1);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v16,a1 as i64 + 0x28);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v17,a1 as i64 + 0x50);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v18,a1 as i64 + 0x78);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v19,a1 as i64 + 200);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v20,a1 as i64 + 0xa0);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v21,a1 as i64 + 0xf0);
  v91 = v114;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE26ensure_effective_seal_runsB7_(v15);
  v57 = &mut a3[2];
  v49 = a4 as i64 * 0x70;
  v75 = a0;
  if a4 != core::ptr::null_mut__ {
    v80 = &mut a3[2];
    v60 = v49;
    loop {
      v51 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE32split_sealed_interval_boundariesB7_(v15,v80);
      if v51 != 0 {
        /* kuna: unstructured goto to label_105be2130 */ panic!("kuna: unstructured goto to label_105be2130");
      }
      v80 = &mut v80[0xe];
      v60 -= 0x70;
      if !(v60 != 0) {
        break;
      }
    }
  }
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v22,v15);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v23,v16);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v24,v17);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v25,v18);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v19,v26);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v27,v20);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v28,v21);
  v30 = v112;
  v92 = v46;
  v93 = v114;
  if a4 != core::ptr::null_mut__ {
    v88 = 0;
    v80 = &mut v57[a4 as i64 * 0xe];
    v65 = *(&mut a5[8] as *mut *mut *mut *mut *mut *mut *mut i64);
    v71 = *(&mut a5[0x20] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    v4 = v71;
    if v65 != core::ptr::null_mut__ {
      v4 = &mut a5[8] as *mut *mut *mut *mut *mut *mut *mut i64;
    }
    v3 = 1;
    if v71 == core::ptr::null_mut__ {
      v3 = 2;
    }
    if v65 != core::ptr::null_mut__ {
      v3 = 0;
    }
    v66 = *a2;
    v7 = *(&mut a2[1] as *mut u8);
    v76 = a4;
    v77 = v57;
// label_105be14a8:
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE33first_fragment_in_sealed_intervalB7_(&mut v19,v22,v57);
    v67 = v19;
    if v115 & 0xff != 0xff {
      v102 = v112;
      v103 = v46;
      v10._4_4_ = v113;
      v10._0_4_ = v47;
      v10._8_8_ = v114 as u64;
      v101 = ((v116 as u32) >> 8) as [u8; 3];
      v100._0_3_ = (v115 >> 8) as [u8; 3];
      v100._3_1_ = v116 as u8;
      if v115 & 0xff == 2 {
        /* kuna: unstructured goto to label_105be1494 */ panic!("kuna: unstructured goto to label_105be1494");
      }
      v36 = v19;
      v94 = v112;
      v95 = v46;
      v97 = v115 as u8;
      v99 = v101;
      v98 = CONCAT13(v100._3_1_,v100 as [u8; 3]);
      v96._0_16_ = v10._0_16_;
      if v71 != core::ptr::null_mut__ && v65 != core::ptr::null_mut__ {
// label_105be22ec:
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105be2304:
        v14._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992c5c0);
        v55 = SUB168(v14._0_16_,8);
        v67 = SUB168(v14._0_16_,0);
// label_105be231c:
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v67,v55,0x1099301d0);
        v55 = v56;
        v61 = v63;
// label_105be2328:
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v61,v55,0x1099301d0);
// label_105be2338:
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v34);
        v67 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(_seal_start_boundary_fragment_is_missing_from_its_baseline_,0x39,&mut v34);
        if 5 <= v128 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v128 * 0x30,8);
        }
        /* kuna: unstructured goto to label_105be2378 */ panic!("kuna: unstructured goto to label_105be2378");
      }
      v45 &= 0xffffffff00000000;
      v33 = v3;
      v104 = v4;
      v44 = a5;
      if *(v57 as *mut u8) != b'\0' {
        if *(v57 as *mut u8) != 0x1 {
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE11seek_to_endB18_(&mut v33);
          /* kuna: unstructured goto to label_105be15fc */ panic!("kuna: unstructured goto to label_105be15fc");
        }
        v8 = *((v57 as i64 + 1) as *mut u8);
        v128 = 0;
        v14._0_16_ = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE18locate_fragment_idB7_(a5,&mut v57[1],&mut v33,&mut v19);
        if SUB168(v14._0_16_,0) & 1 != 0 {
          if 5 <= v128 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v128 * 0x30,8);
          }
          if v8 & 1 == 0 {
            if (((v45 as i32 != 0 && (v59 = (&mut v44)[(v45 & 0xffffffff) * 4] as *mut i64, *v59 == 1)) && (v67 = (&mut v45)[(v45 & 0xffffffff) * 4], v67 < *(&mut v59[0x43] as *mut u32))) && (v59[v67 * 0xd + 0x44] == 0 && v59[v67 * 0xd + 0x45] == SUB168(v14._0_16_,8) + 1)) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v33);
            }
          }
          /* kuna: unstructured goto to label_105be15fc */ panic!("kuna: unstructured goto to label_105be15fc");
        }
        /* kuna: unstructured goto to label_105be2338 */ panic!("kuna: unstructured goto to label_105be2338");
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v33);
// label_105be15fc:
      if v30 != core::ptr::null_mut__ { // branch-flip
        if v93 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105be22ec */ panic!("kuna: unstructured goto to label_105be22ec");
        }
        v19 = 0;
        v112 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
      }
      else {
        v19 = 1;
        if v93 == core::ptr::null_mut__ {
          v19 = 2;
        }
        v112 = v93;
      }
      v47 = 0;
      v154 = *v57;
      v155 = v57[1];
      v31._0_16_ = *(&mut v57[2] as *mut [u8; 16]);
      v156._0_16_ = *(&mut v57[4] as *mut [u8; 16]);
      v37 = v57[6];
      v34 = 0;
      v148 = 1;
      v152 = 0;
      v151 = 0;
      v150 = 0;
      v149 = 0;
      v157 = 0;
      v46 = v29;
      __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB19_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB17_17SealedIntervalKeyB1X_EENtNtB8_9allocator12ArcAllocatorE17seek_forward_withB2W_DINtB17_19SealedBoundaryOrderB1X_EEL_EB19_(&mut v19,&mut v34,0,v22,0x1099310b8);
      v52 = __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB7_9allocator12ArcAllocatorE9prev_itemB18_(&mut v19) as *mut u64;
      if v52 != core::ptr::null_mut__ { // branch-flip
        v8 = *(&mut v52[0xc] as *mut u8);
        v67 = v8 as u64;
        if v8 == 0 {
          /* kuna: unstructured goto to label_105be173c */ panic!("kuna: unstructured goto to label_105be173c");
        }
        v9 = *(v57 as *mut u8);
        if v8 != 1 { // branch-flip
          if v9 == 0x2 {
            /* kuna: unstructured goto to label_105be173c */ panic!("kuna: unstructured goto to label_105be173c");
          }
        }
        else if v9 != b'\0' {
          if v9 == 0x2 {
            /* kuna: unstructured goto to label_105be173c */ panic!("kuna: unstructured goto to label_105be173c");
          }
          v8 = *((v52 as i64 + 0x61) as *mut u8);
          v76 = (v8 as u64) as *mut i64;
          v9 = *((v57 as i64 + 1) as *mut u8);
          v53 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(v22,&mut v52[0xd],&mut v57[1]);
          if v53 & 0xff != 0 { // branch-flip
            if v53 as u32 & 0xff == 0xfe {
              __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            if (v53 as u8) <= b'\0' {
              /* kuna: unstructured goto to label_105be173c */ panic!("kuna: unstructured goto to label_105be173c");
            }
          }
          else if (v8 & 1 != 0 || (v9 == b'\0')) {
            /* kuna: unstructured goto to label_105be173c */ panic!("kuna: unstructured goto to label_105be173c");
          }
        }
        v132 = *(&mut v52[4] as *mut u8);
        if v132 == 0x1 {
          v34 = v52[6];
          v149 = (v52[7] >> 8) as [u8; 7];
          v148 = v52[7] as u8;
          v151 = (v52[8] >> 8) as [u8; 7];
          v150 = v52[8] as u8;
          v153 = (v52[9] >> 8) as [u8; 7];
          v152 = v52[9] as u8;
          v85 = *(&mut v52[10] as *mut u8) as u32;
          v84 = v52[5];
          v83 = *((v52 as i64 + 0x21) as *mut u8) as u32;
        }
        v141 = *(&mut v52[0xc] as *mut u8);
        v88 = v141 as u32;
        v145 = v78;
        if v88 == 1 {
          v67 = v52[0xe];
          v173 = v52[0x10];
          v171 = (v67 >> 0x10) as [u8; 6];
          v170 = (v67 >> 8) as u8;
          v32 = v67 as u8;
          v172 = (v52[0xf] >> 8) as [u8; 7];
          v40 = v52[0xf] as u8;
          v175 = (v52[0x11] >> 8) as [u8; 7];
          v174 = v52[0x11] as u8;
          v145 = *(&mut v52[0x12] as *mut u8);
          v67 = v52[0xd];
          v75 = (*((v52 as i64 + 0x61) as *mut u8) as u64) as *mut u64;
        }
        v82 = *(&mut v52[0xb] as *mut u32);
        v129 = *v52;
        v41 = v52[1];
        v130 = v52[2];
        v131 = v52[3];
        v136 = CONCAT71(v149,v148);
        v137 = CONCAT71(v151,v150);
        v138 = CONCAT71(v153,v152);
        v135 = v34;
        v11[1] = v170;
        v11[0] = v32;
        v11._2_6_ = v171;
        v11[8] = v40;
        v11._9_7_ = v172;
        v144 = CONCAT71(v175,v174);
        v143 = v173;
        v133 = v83 as u8;
        v134 = v84;
        v139 = v85 as u8;
        v53 = v88 as u64;
        v142 = SUB81(v75,0);
        v87 = v67;
        v140 = v82;
        v39 = v67;
        v78 = v145;
        v9 = v132;
      }
      else {
// label_105be173c:
        v53 = 0;
        v41 = CONCAT71(v41._1_7_,2);
        v9 = b'\0';
      }
      v42 = 0;
      v146 = 8;
      v147 = 0;
      if v35[0] != 0 { // branch-flip
        if v90 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105be2304 */ panic!("kuna: unstructured goto to label_105be2304");
        }
        v31._0_8_ = 0;
        v31._8_8_ = v35;
      }
      else {
        v31._0_8_ = 1;
        if v90 == core::ptr::null_mut__ {
          v31._0_8_ = 2;
        }
        v31._8_8_ = v90;
      }
      v156._8_4_ = 0;
      v149 = 0;
      v148 = 0;
      v34 = 0;
      v153 = 0;
      v152 = 0;
      v151 = 0;
      v150 = 0;
      v154 = 2;
      v156._0_8_ = v15 as u64;
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemB1b_(&mut v34,&mut v36);
      if v156._8_4_ != 0 {
        v86 = v75 as u32;
        v58 = v156._8_4_;
        loop {
          v60 = (v58 as u64) << 3;
          v52 = &mut v37;
          v59 = v156._0_8_ as *mut i64;
          loop {
            v51 = *v59;
            v69 = &mut v52[1];
            v67 = *v52;
            v55 = *((v51 + 0x228) as *mut u32) as u64;
            if *((v51 + 0x10) as *mut u32) & 1 != 0 {
              break;
            }
            if v55 <= v67 {
              /* kuna: unstructured goto to label_105be231c */ panic!("kuna: unstructured goto to label_105be231c");
            }
            v59 = (v51 + v67 * 8 + 0x230) as *mut i64;
            v60 -= 8;
            v52 = v69;
            if v60 == 0 {
              /* kuna: unstructured goto to label_105be2118 */ panic!("kuna: unstructured goto to label_105be2118");
            }
          }
          if v55 <= v67 {
            break;
          }
          v51 += v67 * 0x68;
          v38 = *((v51 + 0x240) as *mut u64);
          v159 = *((v51 + 0x248) as *mut u64);
          v160._0_16_ = *((v51 + 0x250) as *mut [u8; 16]);
          v161._0_16_ = *((v51 + 0x260) as *mut [u8; 16]);
          v158 = 0x101;
          if *(&mut v57[7] as *mut u8) != 0x1 { // branch-flip
            if *(&mut v57[7] as *mut u8) != 0x2 {
              break;
            }
          }
          else {
            v8 = *((v57 as i64 + 0x39) as *mut u8);
            v67 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(v22,&mut v38,&mut v57[8]);
            if v67 & 0xff != 0 { // branch-flip
              if v67 as u32 & 0xff == 0xfe {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
              }
              if b'\0' <= (v67 as u8) {
                break;
              }
            }
            else if v8 & 1 != 0 {
              break;
            }
          }
          v67 = v41 & 0xff;
          if v41 as u8 != 0x2 { // branch-flip
            if v88 == 0 {
              /* kuna: unstructured goto to label_105be19c4 */ panic!("kuna: unstructured goto to label_105be19c4");
            }
            if v88 != 2 {
              v55 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(v22,&mut v38,&mut v39);
              if v55 & 0xff != 0 { // branch-flip
                if v55 as u32 & 0xff == 0xfe {
                  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                }
                if b'\0' <= (v55 as u8) {
// label_105be19c4:
                  v41 = CONCAT71(v41._1_7_,2);
                  /* kuna: unstructured goto to label_105be19cc */ panic!("kuna: unstructured goto to label_105be19cc");
                }
              }
              else {
                if v86 & 1 != 0 {
                  /* kuna: unstructured goto to label_105be19c4 */ panic!("kuna: unstructured goto to label_105be19c4");
                }
                v86 = 0;
              }
              v88 = 1;
            }
          }
          else {
// label_105be19cc:
            v86 = v75 as u32;
            v88 = v53 as u32;
// label_105be19ec:
            loop {
              if v47 == 0 {
// label_105be1bc8:
                v75 = (v86 as u64) as *mut u64;
                v142 = v86 as u8;
                v39 = v87;
                v145 = v78;
                v132 = v9;
                v133 = v83 as u8;
                v134 = v84;
                v139 = v85 as u8;
                v140 = v82;
                v48 = 1;
                v53 = v88 as u64;
                v141 = v88 as u8;
                /* kuna: unstructured goto to label_105be1cc0 */ panic!("kuna: unstructured goto to label_105be1cc0");
              }
              v59 = (&mut v46)[v47 as u64 * 0xe] as *mut i64;
              if (*v59 != 1 || ((*(&mut v59[0x263] as *mut u32) as u64) <= *(&mut (&mut v47)[v47 as u64 * 0x1c] as *mut u64))) {
                /* kuna: unstructured goto to label_105be1bc8 */ panic!("kuna: unstructured goto to label_105be1bc8");
              }
              v59 = &mut v59[*(&mut (&mut v47)[v47 as u64 * 0x1c] as *mut u64) * 0x13];
              v55 = v59[0x268];
              v14._0_16_ = *(&mut v59[0x26a] as *mut [u8; 16]);
              v171 = (v55 >> 0x10) as [u8; 6];
              v170 = (v55 >> 8) as u8;
              v32 = v55 as u8;
              v172 = ((v59[0x269] as u64) >> 8) as [u8; 7];
              v40 = v59[0x269] as u8;
              v175 = SUB167(v14._0_16_,9);
              v174 = SUB161(v14._0_16_,8);
              v173 = SUB168(v14._0_16_,0);
              v176._0_16_ = *(&mut v59[0x26c] as *mut [u8; 16]);
              v177 = v59[0x26e];
              if v32 == 0 {
                /* kuna: unstructured goto to label_105be1a9c */ panic!("kuna: unstructured goto to label_105be1a9c");
              }
              if v32 != 1 {
                /* kuna: unstructured goto to label_105be1bc8 */ panic!("kuna: unstructured goto to label_105be1bc8");
              }
              v61 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(v22,&mut v40,&mut v38);
              if v61 & 0xff != 0 { // branch-flip
                if v61 as u32 & 0xff == 0xfe {
                  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                }
                if 0x1 <= (v61 as u8) {
                  /* kuna: unstructured goto to label_105be1bc8 */ panic!("kuna: unstructured goto to label_105be1bc8");
                }
              }
              else if v55 & 0x100 == 0 {
                /* kuna: unstructured goto to label_105be1bc8 */ panic!("kuna: unstructured goto to label_105be1bc8");
              }
// label_105be1a9c:
              v64 = *(&mut v59[0x268] as *mut u8);
              v74 = v59;
              v61 = v67;
              if v64 == 0x1 {
                v60 = v59[0x26a];
                v173 = v59[0x26c];
                v171 = (v60 >> 0x10) as [u8; 6];
                v170 = (v60 >> 8) as u8;
                v32 = v60 as u8;
                v172 = ((v59[0x26b] as u64) >> 8) as [u8; 7];
                v40 = v59[0x26b] as u8;
                v175 = ((v59[0x26d] as u64) >> 8) as [u8; 7];
                v174 = v59[0x26d] as u8;
                v74 = (*(&mut v59[0x26e] as *mut u8) as u64) as *mut i64;
                v61 = v59[0x269];
                v76 = (*((v59 as i64 + 0x1341) as *mut u8) as u64) as *mut i64;
              }
              v8 = *(&mut v59[0x270] as *mut u8);
              a3 = (v8 as u64) as *mut i64;
              v79 = v78;
              if v8 == 1 {
                v178 = v59[0x272];
                v60 = v59[0x275];
                v180 = ((v59[0x273] as u64) >> 8) as [u8; 7];
                v179 = v59[0x273] as u8;
                v182 = ((v59[0x274] as u64) >> 8) as [u8; 7];
                v181 = v59[0x274] as u8;
                v185 = (v60 >> 0x28) as [u8; 3];
                v184 = (v60 >> 8) as i32;
                v183 = v60 as u8;
                v79 = *(&mut v59[0x276] as *mut u8);
                v53 = v59[0x271];
                v77 = (*((v59 as i64 + 0x1381) as *mut u8) as u64) as *mut i64;
              }
              v6 = *(&mut v59[0x26f] as *mut u32);
              v166 = v59[0x264];
              v167 = v59[0x265];
              v168 = v59[0x266];
              v169 = v59[0x267];
              v162 = CONCAT62(v171,CONCAT11(v170,v32));
              v163 = CONCAT71(v172,v40);
              v165 = CONCAT71(v175,v174);
              v164 = v173;
              v12[8] = v179;
              v12._0_8_ = v178;
              v12._9_7_ = v180;
              v13._1_7_ = v182;
              v13[0] = v181;
              v13[8] = v183;
              v13._9_4_ = v184;
              v13._13_3_ = v185;
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB7_9allocator12ArcAllocatorE4nextB18_(&mut v19);
              v175 = SUB167(v12._0_16_,9);
              v174 = SUB161(v12._0_16_,8);
              v173 = SUB168(v12._0_16_,0);
              v176._0_16_ = v13._0_16_;
              v32 = v8;
              v170 = v77 as u8;
              v172 = (v53 >> 8) as [u8; 7];
              v40 = v53 as u8;
              v177 = CONCAT71(v177._1_7_,v79);
              v58 = v8 as u32;
              if v58 == 0 {
                /* kuna: unstructured goto to label_105be19dc */ panic!("kuna: unstructured goto to label_105be19dc");
              }
              if v58 != 2 {
                v67 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(v22,&mut v38,&mut v40);
                if v67 & 0xff != 0 { // branch-flip
                  if v67 as u32 & 0xff == 0xfe {
                    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                  }
                  if b'\0' <= (v67 as u8) {
// label_105be19dc:
                    v67 = 2;
                    /* kuna: unstructured goto to label_105be19ec */ panic!("kuna: unstructured goto to label_105be19ec");
                  }
                }
                else if v77 as u64 & 1 != 0 {
                  /* kuna: unstructured goto to label_105be19dc */ panic!("kuna: unstructured goto to label_105be19dc");
                }
              }
              v129 = v166;
              v41 = v167;
              v55 = v41;
              v130 = v168;
              v131 = v169;
              v135 = v162;
              v136 = v163;
              v137 = v164;
              v138 = v165;
              v11._0_16_ = v12._0_16_;
              v143 = v13._0_8_;
              v144 = v13._8_8_;
              v83 = v76 as u32;
              v85 = v74 as u32;
              v41._0_1_ = v167 as u8;
              v67 = v167 & 0xff;
              v48 = v41 as u8 == 0x2;
              v82 = v6;
              v84 = v61;
              v86 = v77 as u32;
              v87 = v53;
              v88 = v58;
              v41 = v55;
              v78 = v79;
              v9 = v64;
              if !(v48) {
                break;
              }
            }
            v75 = (v77 as u64 & 0xffffffff) as *mut u64;
            v142 = v77 as u8;
            v39 = v53;
            v145 = v79;
            v132 = v64;
            v133 = v76 as u8;
            v134 = v61;
            v139 = v74 as u8;
            v140 = v6;
            v141 = v8;
            v53 = v58 as u64;
          }
          v48 = v129 <= v66;
          if v129 == v66 {
            v58 = v67 as i32 - v7 as u32;
            if v58 == 0 {
              v55 = 0x10;
              if v67 & 1 == 0 {
                v55 = 0x14;
              }
              v50 = memcmp((&mut v41 as i64 + 1) as *mut (),(a2 as i64 + 9) as *mut (),v55);
              v58 = (0 < v50) as u32;
              if v50 <= -1 {
                v58 = 0xffffffff;
              }
            }
            v48 = (v58 as u8) < 0x1;
          }
// label_105be1cc0:
          if (((v45 as i32 != 0 && (v59 = (&mut v44)[(v45 & 0xffffffff) * 4] as *mut i64, *v59 == 1)) && (v67 = (&mut v45)[(v45 & 0xffffffff) * 4], v67 < *(&mut v59[0x43] as *mut u32))) && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24converge_fragment_prefixB7_(&mut v34,&mut v59[v67 * 0xd + 0x44],v48,&mut v42) & 1 != 0)) {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v33);
          }
          else {
            v67 = ZEXT48(v156._8_4_);
            if v156._8_4_ == 0 {
              /* kuna: unstructured goto to label_105be2118 */ panic!("kuna: unstructured goto to label_105be2118");
            }
            v60 = v67 << 3;
            v59 = v156._0_8_ as *mut i64;
            v52 = &mut v37;
            loop {
              v51 = *v59;
              v69 = &mut v52[1];
              v61 = *v52;
              v55 = *((v51 + 0x228) as *mut u32) as u64;
              if *((v51 + 0x10) as *mut u32) & 1 != 0 {
                break;
              }
              if v55 <= v61 {
                /* kuna: unstructured goto to label_105be2328 */ panic!("kuna: unstructured goto to label_105be2328");
              }
              v59 = (v51 + v61 * 8 + 0x230) as *mut i64;
              v60 -= 8;
              v52 = v69;
              if v60 == 0 {
                /* kuna: unstructured goto to label_105be2118 */ panic!("kuna: unstructured goto to label_105be2118");
              }
            }
            if v55 <= v61 {
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109931138);
              /* kuna: unstructured goto to label_105be22ec */ panic!("kuna: unstructured goto to label_105be22ec");
            }
            v51 += v61 * 0x68;
            if (((v45 as i32 != 0 && (v59 = (&mut v44)[(v45 & 0xffffffff) * 4] as *mut i64, *v59 == 1)) && ((v55 = (&mut v45)[(v45 & 0xffffffff) * 4], v55 < *(&mut v59[0x43] as *mut u32) && ((*(&mut v59[v55 * 0xd + 0x4b] as *mut u8) == *((v51 + 0x268) as *mut u8) && (v59[v55 * 0xd + 0x47] == *((v51 + 0x248) as *mut i64))))))) && (*(&mut v59[v55 * 0xd + 0x48] as *mut u8) == *((v51 + 0x250) as *mut u8))) {
              a3 = *((v51 + 0x230) as *mut *mut i64);
              if *(&mut v59[v55 * 0xd + 0x48] as *mut u8) & 1 == 0 {
                if (*((v59 as i64 + v55 * 0x68 + 0x241) as *mut i64) == *((v51 + 0x251) as *mut i64) && *((v59 as i64 + v55 * 0x68 + 0x249) as *mut i64) == *((v51 + 0x259) as *mut i64)) && *((v59 as i64 + v55 * 0x68 + 0x251) as *mut i32) == *((v51 + 0x261) as *mut i32) {
                  /* kuna: unstructured goto to label_105be1e6c */ panic!("kuna: unstructured goto to label_105be1e6c");
                }
                /* kuna: unstructured goto to label_105be1eb0 */ panic!("kuna: unstructured goto to label_105be1eb0");
              }
              if *((v59 as i64 + v55 * 0x68 + 0x249) as *mut i64) != *((v51 + 0x259) as *mut i64) || *((v59 as i64 + v55 * 0x68 + 0x241) as *mut i64) != *((v51 + 0x251) as *mut i64) {
                /* kuna: unstructured goto to label_105be1eb0 */ panic!("kuna: unstructured goto to label_105be1eb0");
              }
// label_105be1e6c:
              if *((v51 + 0x240) as *mut u64) < (v59[v55 * 0xd + 0x46] as u64) {
                /* kuna: unstructured goto to label_105be1eb0 */ panic!("kuna: unstructured goto to label_105be1eb0");
              }
              v61 = *((v51 + 0x238) as *mut i64) + *((v51 + 0x240) as *mut u64);
              v76 = v59[v55 * 0xd + 0x44] as *mut i64;
              v2 = v59[v55 * 0xd + 0x45] + v59[v55 * 0xd + 0x46];
              if a3 != v76 { // branch-flip
                v64 = a3 as u8 - v76 as u8;
// label_105be1ea4:
                if 0x1 <= v64 {
                  /* kuna: unstructured goto to label_105be1eb0 */ panic!("kuna: unstructured goto to label_105be1eb0");
                }
              }
              else if a3 == core::ptr::null_mut__ {
                v64 = v2 < v61;
                if v61 < v2 {
                  v64 = 0xff;
                }
                /* kuna: unstructured goto to label_105be1ea4 */ panic!("kuna: unstructured goto to label_105be1ea4");
              }
              if v48 != 0 { // branch-flip
                v70 = &mut v59[v55 * 0xd + 0x4c];
                v72 = *((v51 + 0x290) as *mut *mut i64);
                v74 = *((v51 + 0x278) as *mut *mut i64);
                if v72 <= (0x1 as *mut i64) {
                  v74 = v72;
                }
                v73 = v59[v55 * 0xd + 0x50] as *mut i64;
                v77 = v59[v55 * 0xd + 0x4d] as *mut i64;
                if v73 <= (0x1 as *mut i64) {
                  v77 = v73;
                }
                v81 = *v70 as *mut i64;
                if v74 != v77 { // branch-flip
                  if v73 <= (0x1 as *mut i64) {
                    v81 = v70;
                  }
                }
                else {
                  if v73 <= (0x1 as *mut i64) {
                    v81 = v70;
                  }
                  v70 = *((v51 + 0x270) as *mut i64) as *mut i64;
                  if v72 <= (0x1 as *mut i64) {
                    v70 = (v51 + 0x270) as *mut i64;
                  }
                  if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v70,v81,v74) & 1 != 0 {
                    /* kuna: unstructured goto to label_105be204c */ panic!("kuna: unstructured goto to label_105be204c");
                  }
                }
                v14._8_8_ = 0;
                v14._0_8_ = v176._8_8_;
                v176._0_16_ = v14._0_16_ << 0x40;
                __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v32,v81,&mut v81[v77 as i64 * 4]);
                v178 = v173;
                v180 = v175;
                v179 = v174;
                if a3 != v59[v55 * 0xd + 0x44] as *mut i64 { // branch-flip
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinNtNtB1c_7storage16StorageAllocatorB2x_B3V_E20join_shared_fragment0EB1c_(&mut v34,1,&mut v32);
                }
                else {
                  v60 = v59[v55 * 0xd + 0x45];
                  v76 = v59[v55 * 0xd + 0x46] as *mut i64;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinNtNtB1c_7storage16StorageAllocatorB2x_B3V_E20join_shared_fragment0EB1c_(&mut v34,1,&mut v32);
                  if a3 == core::ptr::null_mut__ {
                    v2 = v76 as i64 + v60;
// label_105be205c:
                    if v2 != v61 {
                      /* kuna: unstructured goto to label_105be1fdc */ panic!("kuna: unstructured goto to label_105be1fdc");
                    }
                  }
                  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v33); // crossjump-dupe
                }
              }
              else {
// label_105be204c:
                if a3 == v76 {
                  if a3 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105be205c */ panic!("kuna: unstructured goto to label_105be205c");
                  }
                  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v33);
                }
              }
            }
            else {
// label_105be1eb0:
              if v48 != 0 {
                v178 = *((v51 + 0x248) as *mut u64);
                v61 = *((v51 + 0x250) as *mut u64);
                v14._0_16_ = *((v51 + 600) as *mut [u8; 16]);
                v180 = (v61 >> 8) as [u8; 7];
                v179 = v61 as u8;
                v185 = SUB163(v14._0_16_,0xd);
                v184 = SUB164(v14._0_16_,9);
                v183 = SUB161(v14._0_16_,8);
                v182 = SUB167(v14._0_16_,1);
                v181 = SUB161(v14._0_16_,0);
                v55 = *((v51 + 0x278) as *mut u64);
                v59 = *((v51 + 0x270) as *mut i64) as *mut i64;
                if *((v51 + 0x290) as *mut u64) <= 1 {
                  v55 = *((v51 + 0x290) as *mut u64);
                  v59 = (v51 + 0x270) as *mut i64;
                }
                if v55 != 0 {
                  v60 = v55 << 5;
                  if v61 & 1 != 0 { // branch-flip
                    v59 = (v59 as i64 + 9) as *mut i64;
                    loop {
                      if ((*((v59 as i64 + -9) as *mut u64) == v178 && (*((v59 as i64 + -1) as *mut u8) == v179)) && (v59[1] == SUB168(v14._0_16_,1) && *v59 == CONCAT17(v181,v180))) {
                        /* kuna: unstructured goto to label_105be1fdc */ panic!("kuna: unstructured goto to label_105be1fdc");
                      }
                      v59 = &mut v59[4];
                      v60 -= 0x20;
                      if !(v60 != 0) {
                        break;
                      }
                    }
                  }
                  else {
                    v59 = (v59 as i64 + 9) as *mut i64;
                    loop {
                      if ((*((v59 as i64 + -9) as *mut u64) == v178 && (*((v59 as i64 + -1) as *mut u8) == v179)) && ((*v59 == CONCAT17(v181,v180) && v59[1] == SUB168(v14._0_16_,1)) && *(&mut v59[2] as *mut i32) == v184)) {
                        /* kuna: unstructured goto to label_105be1fdc */ panic!("kuna: unstructured goto to label_105be1fdc");
                      }
                      v59 = &mut v59[4];
                      v60 -= 0x20;
                      if !(v60 != 0) {
                        break;
                      }
                    }
                  }
                }
                v173 = SUB168(*((v51 + 0x251) as *mut [u8; 16]),7);
                v172 = SUB167(*((v51 + 0x251) as *mut [u8; 16]),0);
                v175 = ((*((v51 + 0x260) as *mut u64) as u64) >> 8) as [u8; 7];
                v174 = *((v51 + 0x260) as *mut u64) as u8;
                v171 = (v178 >> 0x10) as [u8; 6];
                v170 = (v178 >> 8) as u8;
                v32 = v178 as u8;
                v40 = v179;
                v54 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1v_(v156._0_8_);
                v5 = core::ptr::null_mut__;
                if v31._0_8_ != 2 {
                  v5 = v31;
                }
                __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E28converge_resolved_visibilitys0_0EB16_(v54,&mut v37,v67,&mut v32,1,v5);
              }
            }
// label_105be1fdc:
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextB1b_(&mut v34);
          }
          v58 = v156._8_4_;
          if v156._8_4_ == 0 {
            /* kuna: unstructured goto to label_105be2118 */ panic!("kuna: unstructured goto to label_105be2118");
          }
        }
        v172 = ((v146 as u64) >> 8) as [u8; 7];
        v40 = v146 as u8;
        v171 = ((v42 as u64) >> 0x10) as [u8; 6];
        v170 = ((v42 as u64) >> 8) as u8;
        v32 = v42 as u8;
        v173 = v147;
        __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEEB8_(v15,&mut v32);
        v75 = (v86 as u64) as *mut u64;
        /* kuna: unstructured goto to label_105be1494 */ panic!("kuna: unstructured goto to label_105be1494");
      }
// label_105be2118:
      v51 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
// label_105be2130:
      *v75 = 0;
      v75[1] = v51;
      /* kuna: unstructured goto to label_105be2284 */ panic!("kuna: unstructured goto to label_105be2284");
    }
// label_105be2378:
    *a0 = 0;
    a0[1] = v67;
    a3 = v43;
    /* kuna: unstructured goto to label_105be227c */ panic!("kuna: unstructured goto to label_105be227c");
  }
// label_105be213c:
  if a6 & 1 != 0 { // branch-flip
// label_105be2148:
    v60 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20record_seal_metadataB7_(v15,a2,&mut a3[2],a4);
    if v60 == 0 {
      memcpy(&mut v19,v15,0x118);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a1);
      memcpy(a1,&mut v19,0x118);
      memcpy(a0,v22,0x118);
      v49 = *a3;
      *a3 = v49 + -1;
      LORelease();
      if v49 != 1 {
        return;
      }
      DataMemoryBarrier(2,1); // return-dupe
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSINtNtCs3D23YHuNlAj_7deltadb4seal14SealedIntervalNtNtBM_5delta7DeltaIdEE9drop_slowBM_(&mut v43);
      return;
    }
  }
  else {
    v62 = core::ptr::null_mut__;
    v57 = &mut a3[2];
    loop {
      if v49 == 0 {
        /* kuna: unstructured goto to label_105be2148 */ panic!("kuna: unstructured goto to label_105be2148");
      }
      if v62 == __mh_execute_header {
        v60 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3num5error15TryFromIntErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(2,_too_many_seal_intervals_,0x17);
        /* kuna: unstructured goto to label_105be2274 */ panic!("kuna: unstructured goto to label_105be2274");
      }
      v1 = &mut v62[1];
      v80 = &mut v57[0xe];
      v111 = v57[6];
      v109 = *(*(&mut v57[4] as *mut [u8; 16]) as *mut u64);
      v110 = v57[5];
      v118._0_16_ = *(&mut v57[4] as *mut [u8; 16]);
      v107 = *(*(&mut v57[2] as *mut [u8; 16]) as *mut u64);
      v108 = v57[3];
      v117._0_16_ = *(&mut v57[2] as *mut [u8; 16]);
      v105 = *v57 as *mut *mut *mut *mut *mut *mut *mut i64;
      v106 = v57[1];
      v33 = *a2;
      v104 = a2[1] as *mut *mut *mut *mut *mut *mut *mut i64;
      v44 = a2[2] as *mut u8;
      v45 = a2[3];
      v127 = v57[0xd];
      v125 = v57[0xb];
      v126 = v57[0xc];
      v123 = v57[9];
      v124 = v57[10];
      v121 = v57[7];
      v122 = v57[8];
      v113 = (v45 >> 0x20) as u32;
      v47 = v45 as u32;
      v116 = ((v106 as u64) >> 0x20) as u32;
      v115 = v106 as u32;
      v120 = SUB84(v62,0);
      v19 = v33;
      v112 = v104;
      v46 = v44;
      v114 = v105;
      v119 = v111;
      v60 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE35insert_indexed_legacy_seal_intervalB7_(v15,&mut v19);
      v49 -= 0x70;
      v62 = v1;
      v57 = v80;
      if !(v60 == 0) {
        break;
      }
    }
  }
// label_105be2274:
  *a0 = 0;
  a0[1] = v60;
// label_105be227c:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v22);
// label_105be2284:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v15);
  v49 = *a3;
  *a3 = v49 + -1;
  LORelease();
  if v49 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSINtNtCs3D23YHuNlAj_7deltadb4seal14SealedIntervalNtNtBM_5delta7DeltaIdEE9drop_slowBM_(&mut v43);
  return;
// label_105be1494:
  v57 = &mut v57[0xe];
  if v57 == v80 {
    /* kuna: unstructured goto to label_105be2138 */ panic!("kuna: unstructured goto to label_105be2138");
  }
  /* kuna: unstructured goto to label_105be14a8 */ panic!("kuna: unstructured goto to label_105be14a8");
// label_105be2138:
  a3 = v43;
  /* kuna: unstructured goto to label_105be213c */ panic!("kuna: unstructured goto to label_105be213c");
}
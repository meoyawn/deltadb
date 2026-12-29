// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105bd8ea8; symbol: __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE10apply_sealB1q_EB8_

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE10apply_sealB1q_EB8_(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut [u8; 16], mut a3: *mut i64, mut a4: i64, mut a5: *mut (), mut a6: u32) // return-dupe x2
{
  let mut v1: *mut *const (); // x23 | x8
  let mut v2: *mut [u8; 16]; // x24 | x9
  let mut v3: *mut u8; // stack - 0xf30 | x10 | x8
  let mut v4: u64; // x20 | x8
  let mut v5: u64; // stack - 0xc30 | stack - 0xf78 | x9
  let mut v6: *mut u8; // stack - 0xf40 | x5 | x8
  let mut v7: u64; // x10 | x12 | x2
  let mut v8: u64; // x12 | x13 | x23
  let mut v9: *mut u32; // x0 | x8 | x9
  let mut v10: *mut u32; // x10 | x22 | x9
  let mut v11: u32; // stack - 0xd0 | stack - 0xf00 | w10 | w24 | w8
  let mut v12: u8; // stack - 0xf7c | w9
  let mut v13: u8; // w19 | w22 | w27
  let mut v14: u8; // w19 | w20 | w22 | w9
  let mut v15: u8; // w19 | w8
  let mut v16: [u8; 16]; // d1 | q0 | q1 | stack - 0x227 | stack - 0x228 | stack - 0x22f | stack - 0x230 | stack - 0x2d8 | stack - 0x2e0 | stack - 0xc40 | stack - 0xd8 | stack - 0xe0
  let mut v17: [u8; 16]; // q0 | stack - 0x130 | stack - 0x280 | stack - 0xc0 | stack - 0xc7 | stack - 0xc8 | stack - 0xc9 | stack - 0xcd | stack - 0xce | stack - 0xcf | stack - 0xd0
  let mut v18: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x87 | stack - 0x88 | stack - 0x90 | stack - 0xc0
  let mut v19: [u8; 16]; // d1 | q1 | stack - 0x120 | stack - 0x73 | stack - 0x77 | stack - 0x78 | stack - 0x7f | stack - 0x80
  let mut v20: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa8 | x1:x0
  let mut v21: [u8; 8]; // stack - 0xeb8
  let mut v22: [u8; 40]; // stack - 0xe90
  let mut v23: [u8; 40]; // stack - 0xe68
  let mut v24: [u8; 40]; // stack - 0xe40
  let mut v25: [u8; 16]; // q0 | stack - 0xa08 | stack - 0xa10 | stack - 0xd80 | x8 | x9
  let mut v26: [u8; 40]; // stack - 0xe18
  let mut v27: [u8; 40]; // stack - 0xdc8
  let mut v28: [u8; 8]; // stack - 0xda0
  let mut v29: [u8; 40]; // stack - 0xd78
  let mut v30: [u8; 40]; // stack - 0xd50
  let mut v31: [u8; 40]; // stack - 0xd28
  let mut v32: [u8; 16]; // q0 | stack - 0xa10 | stack - 0xdf0
  let mut v33: [u8; 40]; // stack - 0xd00
  let mut v34: [u8; 40]; // stack - 0xcb0
  let mut v35: [u8; 16]; // q0 | stack - 0xa10 | stack - 0xcd8 | x9
  let mut v36: [u8; 16]; // q1 | stack - 0x208 | stack - 0x210 | stack - 0xe98 | x8 | x9
  let mut v37: [i64; 3]; // stack - 0xd98 | x9
  let mut v38: u64; // d0 | stack - 0xa10 | stack - 0xc30 | stack - 0xf78 | x9
  let mut v39: *mut i64; // d0 | q0 | stack - 0xa08 | stack - 0xc28 | stack - 0xf70 | x10 | x8
  let mut v40: u64; // d0 | stack - 0x240
  let mut v41: [i64; 3]; // stack - 0xeb0 | x9
  let mut v42: *mut [u8; 16]; // stack - 0xc58 | stack - 0xc5f | stack - 0xc88 | stack - 0xf10 | w8 | w9 | x1 | x26 | x8
  let mut v43: i64; // stack - 0x1f0 | x8
  let mut v44: u8; // stack - 0xd0 | w22 | w8
  let mut v45: [u8; 16]; // q0 | stack - 0x160
  let mut v46: *mut i64; // stack - 0x288 | stack - 0xc8 | stack - 0xee8 | x11 | x23 | x25 | x28 | x8 | x9
  let mut v47: u8; // stack - 0x88 | stack - 0xc8 | w9
  let mut v48: u64; // q0 | stack - 0x2e8 | stack - 0xc48 | stack - 0xe8 | w27
  let mut v49: u64; // stack - 0x258
  let mut v50: *mut i64; // stack - 0xec8 | x2 | x25
  let mut v51: [u8; 16]; // d1 | q1 | stack - 0xa00 | w8
  let mut v52: [u64; 21]; // d0 | q0 | q1 | stack - 0x9c0 | stack - 0x9f8 | stack - 0xbe0 | stack - 0xbe8 | stack - 0xbf0 | stack - 0xbf8 | stack - 0xc00 | stack - 0xc08 | stack - 0xc10 | stack - 0xc18 | w8 | w9 | x10 | x9
  let mut v53: bool; // tmpzr | zr
  let mut v54: u32; // stack - 0x1f8 | stack - 0x9f8 | stack - 0xedc | w0 | w10 | w11 | w20 | w8
  let mut v55: i32; // w0 | w8
  let mut v56: i64; // tmp_ldxn | x0 | x8 | x9
  let mut v57: *mut u64; // x0 | x20 | x8
  let mut v58: *mut [u8; 16]; // x0 | x24 | x26 | x9
  let mut v59: u64; // x0
  let mut v60: i64; // stack - 0xd0 | x0 | x22 | x8
  let mut v61: u64; // x0 | x19
  let mut v62: *mut u32; // x0 | x1 | x27
  let mut v63: *mut i64; // x1
  let mut v64: u8; // stack - 0x2d0 | stack - 0xc60 | stack - 0xeec | w26 | w8
  let mut v65: *mut i64; // stack - 0x288 | stack - 0xec8 | stack - 0xee8 | x2 | x20 | x23 | x25 | x28 | x8 | x9
  let mut v66: *mut i64; // x1 | x20 | x28 | x8 | x9
  let mut v67: *mut *const (); // x23 | x8
  let mut v68: u8; // stack - 0x2d0 | stack - 0xeec | w26 | w8 | w9
  let mut v69: u64; // d0 | q0 | stack - 0x2e8 | stack - 0xd0 | stack - 0xe8 | x0 | x10 | x11 | x12 | x2 | x9
  let mut v70: *mut i64; // x9
  let mut v71: *mut i64; // x12 | x14 | x19 | x20 | x9
  let mut v72: *mut i64; // x10
  let mut v73: u64; // stack - 0xf38 | x10 | x9
  let mut v74: u64; // x10
  let mut v75: *mut u8; // stack - 0xf08 | x10 | x11 | x22 | x8 | x9
  let mut v76: u64; // x12
  let mut v77: u64; // d0 | q1 | stack - 0x78 | stack - 0xd0 | x11 | x19 | x26
  let mut v78: u32; // stack - 0xed4 | w22 | w23 | w8
  let mut v79: *mut i64; // stack - 0xc28 | stack - 0xf70 | x10 | x22 | x26 | x8
  let mut v80: *mut u32; // stack - 0xf28 | x0 | x19 | x22 | x27
  let mut v81: *mut i64; // x19 | x23 | x8
  let mut v82: *mut i64; // stack - 0x288 | stack - 0xc8 | stack - 0xee8 | x11 | x23 | x25 | x28 | x8 | x9
  let mut v83: *mut [u8; 16]; // stack - 0xc88 | stack - 0xf10 | x0 | x1 | x26 | x8
  let mut v84: *mut i64; // x11 | x26 | x9
  let mut v85: *mut u32; // stack - 0xef8 | stack - 0xf28 | x0 | x19 | x22 | x27 | x8
  let mut v86: *mut i64; // x23 | x25 | x28 | x8 | x9
  let mut v87: [u8; 16]; // q0 | q1 | stack - 0x80 | stack - 0xc7
  let mut v88: u32; // stack - 0x298 | stack - 0xf00 | w12 | w24 | w8
  let mut v89: u32; // stack - 0xefc | w19 | w8
  let mut v90: *mut u32; // stack - 0xef8 | x27 | x8
  let mut v91: u32; // stack - 0xed8 | stack - 0xef0 | w25 | w8 | w9
  let mut v92: *mut i64; // stack - 0x288 | stack - 0xc8 | stack - 0xee8 | x11 | x23 | x25 | x28 | x8 | x9
  let mut v93: u32; // stack - 0xedc | w10 | w11 | w20 | w8
  let mut v94: u32; // stack - 0xed8 | stack - 0xef0 | w25 | w8 | w9
  let mut v95: u32; // stack - 0xed4 | w22 | w23 | w8
  let mut v96: i64; // stack - 0xec0 | stack - 0xf20 | x23 | x3 | x8
  let mut v97: *mut i64; // stack - 0xe98 | x8
  let mut v98: [u8; 16]; // q1 | stack - 0xa00 | stack - 0xde0
  let mut v99: u64; // stack - 0x9f0 | stack - 0xdd0 | x8
  let mut v100: *mut i64; // stack - 0xd80 | x8
  let mut v101: u64; // d1 | stack - 0xa00 | stack - 0xcc8
  let mut v102: u64; // q1 | stack - 0x9f8 | stack - 0xcc0
  let mut v103: *mut u8; // stack - 0xcb8 | x8
  let mut v104: u64; // d0 | stack - 0x240 | stack - 0x2f0 | stack - 0xc50 | stack - 0xc80
  let mut v105: u64; // q0 | stack - 0x2e8 | stack - 0xc48 | stack - 0xc78
  let mut v106: [u8; 16]; // q0 | stack - 0x2e0 | stack - 0xc40 | stack - 0xc70
  let mut v107: u8; // stack - 0xc60 | w8
  let mut v108: u32; // stack - 0xc58 | stack - 0xc5f | stack - 0xc88 | w8 | w9
  let mut v109: [u8; 3]; // stack - 0xc54 | stack - 0xc5b
  let mut v110: u32; // stack - 0xc58 | stack - 0xc5f | stack - 0xc88 | w8 | w9
  let mut v111: [u8; 3]; // stack - 0xc54
  let mut v112: u64; // d0 | stack - 0x240 | stack - 0x2f0 | stack - 0xc50
  let mut v113: u64; // q0 | stack - 0x2e8 | stack - 0xc48
  let mut v114: [u8; 16]; // q0 | stack - 0x2e0 | stack - 0xc40
  let mut v115: *mut (); // d1 | q0 | stack - 0xa00 | stack - 0xc20 | stack - 0xf18 | x4 | x8
  let mut v116: u64; // stack - 0xb70 | x8
  let mut v117: [u8; 16]; // q0 | stack - 0x9f0 | x8
  let mut v118: [u8; 16]; // q1 | stack - 0x9e0
  let mut v119: [u8; 16]; // q2 | stack - 0x9d0
  let mut v120: i64; // stack - 0x9c0 | stack - 0xbe0 | x10 | x9
  let mut v121: u32; // stack - 0x9b8 | w8
  let mut v122: i64; // d2 | stack - 0x9b0
  let mut v123: i64; // q2 | stack - 0x9a8
  let mut v124: i64; // d1 | stack - 0x9a0
  let mut v125: i64; // q1 | stack - 0x998
  let mut v126: i64; // d0 | stack - 0x990
  let mut v127: i64; // q0 | stack - 0x988
  let mut v128: i64; // stack - 0x980 | x10
  let mut v129: u64; // stack - 0x950 | x8
  let mut v130: u64; // d0 | stack - 0x240 | stack - 0x2f0 | stack - 0xc50 | stack - 0xf0 | x8
  let mut v131: u8; // stack - 0x2d0 | stack - 0xeec | w26 | w8
  let mut v132: u8; // stack - 0x2cf
  let mut v133: *mut u32; // stack - 0x2c8 | stack - 0xef8 | x27 | x8
  let mut v134: u64; // d0 | stack - 0x110 | stack - 0x240 | stack - 0x2c0
  let mut v135: u64; // q0 | stack - 0x108 | stack - 0x2b8
  let mut v136: u64; // d1 | stack - 0x100 | stack - 0x2b0
  let mut v137: u64; // q1 | stack - 0x2a8 | stack - 0xf8
  let mut v138: u8; // stack - 0x2a0
  let mut v139: u32; // stack - 0x298 | stack - 0xf00 | w12 | w24 | w8
  let mut v140: u8; // stack - 0x290 | w22 | w8
  let mut v141: u8; // stack - 0x28f
  let mut v142: u64; // d1 | stack - 0x120 | stack - 0x270 | stack - 0xc0
  let mut v143: u64; // q1 | stack - 0x118 | stack - 0x268
  let mut v144: u8; // stack - 0x260 | stack - 0xa0
  let mut v145: u64; // stack - 0x250
  let mut v146: u64; // stack - 0x248 | x8
  let mut v147: u8; // stack - 0x238
  let mut v148: [u8; 7]; // stack - 0x237
  let mut v149: u8; // stack - 0x230
  let mut v150: [u8; 7]; // stack - 0x22f
  let mut v151: u8; // stack - 0x228
  let mut v152: [u8; 7]; // stack - 0x227
  let mut v153: i64; // d0 | stack - 0x220
  let mut v154: i64; // q0 | stack - 0x218
  let mut v155: [u8; 16]; // q0 | stack - 0x200 | w8
  let mut v156: u32; // stack - 0x1e8
  let mut v157: u16; // stack - 0x168
  let mut v158: [u8; 16]; // q1 | stack - 0x150
  let mut v159: [u8; 16]; // q2 | stack - 0x140
  let mut v160: u64; // d0 | stack - 0x110
  let mut v161: u64; // q0 | stack - 0x108
  let mut v162: u64; // d0 | d1 | stack - 0x100 | stack - 0xc0
  let mut v163: u64; // q1 | stack - 0xf8
  let mut v164: u64; // d0 | stack - 0xf0
  let mut v165: u64; // q0 | stack - 0x2e8 | stack - 0xe8
  let mut v166: i64; // d1 | stack - 0x2e0 | stack - 0xe0
  let mut v167: i64; // q1 | stack - 0x2d8 | stack - 0xd8
  let mut v168: u8; // stack - 0xcf | w20
  let mut v169: u8; // stack - 0xce
  let mut v170: u32; // stack - 0xc85 | stack - 0xcd | w9
  let mut v171: u8; // stack - 0xc9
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
  let mut v184: i32; // stack - 0x77 | w0
  let mut v185: [u8; 3]; // stack - 0x73
  
  v50 = a3;
  v96 = a4;
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v21,a1);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v22,a1 as i64 + 0x28);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v23,a1 as i64 + 0x50);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v24,a1 as i64 + 0x78);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v25,a1 as i64 + 200);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v26,a1 as i64 + 0xa0);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v27,a1 as i64 + 0xf0);
  v32._0_16_ = v25._0_16_;
  v98._0_16_ = v51._0_16_;
  v99 = v117._0_8_;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE26ensure_effective_seal_runsB7_(v21);
  v75 = &mut a3[2] as *mut u8;
  v80 = (a4 * 0x70) as *mut u32;
  if a4 != 0 {
    v79 = &mut a3[2];
    v85 = v80;
    loop {
      v56 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE32split_sealed_interval_boundariesB7_(v21,v79);
      if v56 != 0 {
        *a0 = 0;
        a0[1] = v56;
        /* kuna: unstructured goto to label_105bda314 */ panic!("kuna: unstructured goto to label_105bda314");
      }
      v79 = &mut v79[0xe];
      v85 = &mut v85[-0x1c];
      if !(v85 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v28,v21);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v29,v22);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v30,v23);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v31,v24);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v25,v32);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v33,v26);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v34,v27);
  v35._0_16_ = v25._0_16_;
  v101 = v51._0_8_;
  v102 = v51._8_8_;
  v103 = v117._0_8_ as *mut u8;
  v83 = a2;
  v85 = v80;
  if a4 != 0 {
    v95 = 0;
    v56 = *((a5 as i64 + 8) as *mut i64);
    v3 = &mut v75[v80 as i64];
    v72 = *((a5 as i64 + 0x20) as *mut *mut i64);
    v79 = v72;
    if v56 != 0 {
      v79 = (a5 as i64 + 8) as *mut i64;
    }
    v5 = 1;
    if v72 == core::ptr::null_mut__ {
      v5 = 2;
    }
    if v56 != 0 {
      v5 = 0;
    }
    v73 = *(*a2 as *mut u64);
    v12 = (*a2)[8];
// label_105bd90b4:
    if v37[0] != 0 { // branch-flip
      if v100 == core::ptr::null_mut__ {
        v25._0_8_ = 0;
        v25._8_8_ = v37;
        /* kuna: unstructured goto to label_105bd90dc */ panic!("kuna: unstructured goto to label_105bd90dc");
      }
// label_105bda27c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105bda294:
      if 5 <= v116 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v116 * 0x30,8);
      }
      v83 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_seal_start_boundary_fragment_is_missingnon_root_path_must_follow_its_parent_directorynon_root_path_has_a_basenamesplit_prefixes_are_boundedassertion_failed__new_cap____lenassertion_failed__index___lenindex_exceeds_lengthfile_tree_should_have_a_root_directorycreated_entry_path_has_no_parentnon_root_entry_path_has_no_parentnon_root_entry_path_has_no_basenamerelocated_child_inode_not_foundrelocated_child_is_not_located_under_its_parentcoalesced_inodes_must_both_be_directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination_and_source_slices_have_different_lengthsstored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x27) as *mut [u8; 16];
    }
    else {
      v25._0_8_ = 1;
      if v100 == core::ptr::null_mut__ {
        v25._0_8_ = 2;
      }
      v25._8_8_ = v100;
// label_105bd90dc:
      v51._8_4_ = 0;
      v51._0_8_ = v28 as u64;
      v13 = *v75;
      if v13 != 0 {
        if v13 != 1 {
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE11seek_to_endB18_(v25);
// label_105bd917c:
          v54 = v51._8_4_;
          if v51._8_4_ != 0 {
            /* kuna: unstructured goto to label_105bd9190 */ panic!("kuna: unstructured goto to label_105bd9190");
          }
          /* kuna: unstructured goto to label_105bd90a4 */ panic!("kuna: unstructured goto to label_105bd90a4");
        }
        v14 = v75[1];
        v116 = 0;
        if __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE18locate_fragment_idB7_(v28,&mut v75[8],v25,&mut v38) == 1 {
          if 5 <= v116 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v116 * 0x30,8);
          }
          if v14 != 0 {
            /* kuna: unstructured goto to label_105bd918c */ panic!("kuna: unstructured goto to label_105bd918c");
          }
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(v25);
          /* kuna: unstructured goto to label_105bd917c */ panic!("kuna: unstructured goto to label_105bd917c");
        }
        /* kuna: unstructured goto to label_105bda294 */ panic!("kuna: unstructured goto to label_105bda294");
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(v25);
// label_105bd918c:
      v54 = v51._8_4_;
      if v51._8_4_ == 0 {
// label_105bd90a4:
        v75 = &mut v75[0x70];
        v83 = a2;
        v85 = v80;
        if v75 == v3 {
          /* kuna: unstructured goto to label_105bda0a4 */ panic!("kuna: unstructured goto to label_105bda0a4");
        }
        /* kuna: unstructured goto to label_105bd90b4 */ panic!("kuna: unstructured goto to label_105bd90b4");
      }
// label_105bd9190:
      v65 = *(&mut v51[v54 as u64 * 0x20] as *mut *mut i64);
      if (*v65 == 1 && (v69 = *(&mut v51[v54 as u64 * 0x20 + 8] as *mut u64), v69 < *(&mut v65[0x43] as *mut u32))) {
        v39 = v65[v69 * 0xd + 0x46] as *mut i64;
        v115 = v65[v69 * 0xd + 0x47] as *mut ();
        v52[0] = v65[v69 * 0xd + 0x48];
        v52[1] = v65[v69 * 0xd + 0x49];
        v52[3] = SUB168(*(&mut v65[v69 * 0xd + 0x4a] as *mut [u8; 16]),8);
        v52[2] = SUB168(*(&mut v65[v69 * 0xd + 0x4a] as *mut [u8; 16]),0);
        v38 = CONCAT62(v38._2_6_,0x101);
        if v75[0x38] != 0 { // branch-flip
          if v75[0x38] != 2 { // branch-flip
            v14 = v75[0x39];
            v54 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v28,&mut v39,&mut v75[0x40]);
            if v54 & 0xff == 0xfe {
              v64 = 0x2;
              v83 = a2;
              /* kuna: unstructured goto to label_105bd92a4 */ panic!("kuna: unstructured goto to label_105bd92a4");
            }
            if v54 & 0xff == 0 {
              if v14 & 1 != 0 {
                /* kuna: unstructured goto to label_105bd924c */ panic!("kuna: unstructured goto to label_105bd924c");
              }
              v54 = 0xff; // crossjump-dupe
            }
          }
          else {
            v54 = 0xff;
          }
          v64 = 0x2;
          v83 = a2;
          if (v54 & 0xff != 0xfe && (v54 >> 7 & 1 != 0)) {
            v64 = *(&mut v65[v69 * 0xd + 0x4b] as *mut u8);
            v40 = v65[v69 * 0xd + 0x47];
            v148 = ((v65[v69 * 0xd + 0x48] as u64) >> 8) as [u8; 7];
            v147 = v65[v69 * 0xd + 0x48] as u8;
            v150 = ((v65[v69 * 0xd + 0x49] as u64) >> 8) as [u8; 7];
            v149 = v65[v69 * 0xd + 0x49] as u8;
            v152 = ((v65[v69 * 0xd + 0x4a] as u64) >> 8) as [u8; 7];
            v151 = v65[v69 * 0xd + 0x4a] as u8;
            v11 = *((v65 as i64 + v69 * 0x68 + 0x259) as *mut u32);
            v169 = ((v11 as u32) >> 0x10) as u8;
            v168 = ((v11 as u32) >> 8) as u8;
            v44 = v11 as u8;
            v170 = *((v65 as i64 + v69 * 0x68 + 0x25c) as *mut u32);
            v83 = v65[v69 * 0xd + 0x46] as *mut [u8; 16];
          }
        }
        else {
// label_105bd924c:
          v64 = 0x2;
          v83 = a2;
        }
// label_105bd92a4:
        v48 = CONCAT71(v148,v147);
        v130 = v40;
        v16._1_7_ = v150;
        v16[0] = v149;
        v16[8] = v151;
        v16._9_7_ = v152;
        v42._0_7_ = CONCAT43(v170,CONCAT12(v169,CONCAT11(v168,v44)));
        if v64 != 0xff {
          /* kuna: unstructured goto to label_105bd92d8 */ panic!("kuna: unstructured goto to label_105bd92d8");
        }
        /* kuna: unstructured goto to label_105bda2c8 */ panic!("kuna: unstructured goto to label_105bda2c8");
      }
      v64 = 0x2;
      v83 = a2;
// label_105bd92d8:
      v112 = v130;
      v113 = v48;
      v114._0_16_ = v16._0_16_;
      v111 = ((v42 as u64) >> 0x20) as [u8; 3];
      v110 = v42 as u32;
      if v64 == 0x2 {
        /* kuna: unstructured goto to label_105bd90a4 */ panic!("kuna: unstructured goto to label_105bd90a4");
      }
      v104 = v130;
      v105 = v48;
      v106._0_16_ = v16._0_16_;
      v109 = v111;
      v42 = v83;
      v107 = v64;
      v108 = v42 as u32;
      if v72 != core::ptr::null_mut__ && v56 != 0 {
        /* kuna: unstructured goto to label_105bda27c */ panic!("kuna: unstructured goto to label_105bda27c");
      }
      v52[0] &= 0xffffffff00000000;
      v110 = v108;
      v38 = v5;
      v39 = v79;
      v115 = a5;
      if v13 == 2 {
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE11seek_to_endB18_(&mut v38);
// label_105bd9430:
// label_105bd941c:
        if v35._8_8_ != 0 { // branch-flip
          if v103 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105bda27c */ panic!("kuna: unstructured goto to label_105bda27c");
          }
          v25._0_8_ = 0;
          v25._8_8_ = &mut v35[8] as *mut u8;
        }
        else {
          v25._0_8_ = 1;
          if v103 == core::ptr::null_mut__ {
            v25._0_8_ = 2;
          }
          v25._8_8_ = v103 as *mut i64;
        }
        v51._8_4_ = 0;
        v51._0_8_ = v35 as u64;
        v153 = *(v75 as *mut i64);
        v154 = *(&mut v75[8] as *mut i64);
        v36._0_16_ = *(&mut v75[0x10] as *mut [u8; 16]);
        v155._0_16_ = *(&mut v75[0x20] as *mut [u8; 16]);
        v43 = *(&mut v75[0x30] as *mut i64);
        v40 = 0;
        v147 = 1;
        v151 = 0;
        v150 = 0;
        v149 = 0;
        v148 = 0;
        v156 = 0;
        __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB19_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB17_17SealedIntervalKeyB1X_EENtNtB19_7storage16StorageAllocatorE17seek_forward_withB2W_DINtB17_19SealedBoundaryOrderB1X_EEL_EB19_(v25,&mut v40,0,v28,0x109931098);
        v57 = __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB18_7storage16StorageAllocatorE9prev_itemB18_(v25) as *mut u64;
        if v57 != core::ptr::null_mut__ { // branch-flip
          v14 = *(&mut v57[0xc] as *mut u8);
          v65 = (v14 as u64) as *mut i64;
          if v14 == 0 {
            /* kuna: unstructured goto to label_105bd9568 */ panic!("kuna: unstructured goto to label_105bd9568");
          }
          v15 = *v75;
          if v14 != 1 { // branch-flip
            if v15 == 2 {
              /* kuna: unstructured goto to label_105bd9568 */ panic!("kuna: unstructured goto to label_105bd9568");
            }
          }
          else if v15 != 0 {
            if v15 == 2 {
              /* kuna: unstructured goto to label_105bd9568 */ panic!("kuna: unstructured goto to label_105bd9568");
            }
            v14 = *((v57 as i64 + 0x61) as *mut u8);
            v15 = v75[1];
            v69 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v28,&mut v57[0xd],&mut v75[8]);
            if v69 & 0xff != 0 { // branch-flip
              if v69 as u32 & 0xff == 0xfe {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              if (v69 as u8) <= b'\0' {
                /* kuna: unstructured goto to label_105bd9568 */ panic!("kuna: unstructured goto to label_105bd9568");
              }
            }
            else if (v14 & 1 != 0 || (v15 == 0)) {
              /* kuna: unstructured goto to label_105bd9568 */ panic!("kuna: unstructured goto to label_105bd9568");
            }
          }
          v131 = *(&mut v57[4] as *mut u8);
          if v131 == 0x1 {
            v40 = v57[6];
            v148 = (v57[7] >> 8) as [u8; 7];
            v147 = v57[7] as u8;
            v150 = (v57[8] >> 8) as [u8; 7];
            v149 = v57[8] as u8;
            v152 = (v57[9] >> 8) as [u8; 7];
            v151 = v57[9] as u8;
            v91 = *(&mut v57[10] as *mut u8) as u32;
            v90 = v57[5] as *mut u32;
            v89 = *((v57 as i64 + 0x21) as *mut u8) as u32;
          }
          v140 = *(&mut v57[0xc] as *mut u8);
          v95 = v140 as u32;
          if v95 == 1 {
            v69 = v57[0xe];
            v173 = v57[0x10];
            v171 = (v69 >> 0x38) as u8;
            v170 = (v69 >> 0x18) as u32;
            v169 = (v69 >> 0x10) as u8;
            v168 = (v69 >> 8) as u8;
            v44 = v69 as u8;
            v172 = (v57[0xf] >> 8) as [u8; 7];
            v47 = v57[0xf] as u8;
            v175 = (v57[0x11] >> 8) as [u8; 7];
            v174 = v57[0x11] as u8;
            v93 = *(&mut v57[0x12] as *mut u8) as u32;
            v65 = v57[0xd] as *mut i64;
            a3 = (*((v57 as i64 + 0x61) as *mut u8) as u64) as *mut i64;
          }
          v88 = *(&mut v57[0xb] as *mut u32);
          v130 = *v57;
          v48 = v57[1];
          v16._0_16_ = *(&mut v57[2] as *mut [u8; 16]);
          v135 = CONCAT71(v148,v147);
          v136 = CONCAT71(v150,v149);
          v137 = CONCAT71(v152,v151);
          v134 = v40;
          v17[1] = v168;
          v17[0] = v44;
          v17[2] = v169;
          v17._3_4_ = v170;
          v17[7] = v171;
          v17[8] = v47;
          v17._9_7_ = v172;
          v143 = CONCAT71(v175,v174);
          v142 = v173;
          v132 = v89 as u8;
          v133 = v90;
          v138 = v91 as u8;
          v81 = (v95 as u64) as *mut i64;
          v141 = a3 as u8;
          v144 = v93 as u8;
          v92 = v65;
          v139 = v88;
          v46 = v65;
          v64 = v131;
        }
        else {
// label_105bd9568:
          v81 = core::ptr::null_mut__;
          v48 = CONCAT71(v48._1_7_,2);
          v64 = b'\0';
        }
        v49 = 0;
        v145 = 8;
        v146 = 0;
        if v41[0] != 0 { // branch-flip
          if v97 != core::ptr::null_mut__ {
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992c5c0);
// label_105bda3a0:
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transactiontoo_many_temporary_files_existunexpected_tagVec_is_sized_conservativelyInvalid_UTF8_,0x1c,0x10994f468);
            /* kuna: unstructured goto to label_105bda3b8 */ panic!("kuna: unstructured goto to label_105bda3b8");
          }
          v36._0_8_ = 0;
          v36._8_8_ = v41;
        }
        else {
          v36._0_8_ = 1;
          if v97 == core::ptr::null_mut__ {
            v36._0_8_ = 2;
          }
          v36._8_8_ = v97;
        }
        v155._8_4_ = 0;
        v148 = 0;
        v147 = 0;
        v40 = 0;
        v152 = 0;
        v151 = 0;
        v150 = 0;
        v149 = 0;
        v153 = 2;
        v155._0_8_ = v21 as u64;
        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE12seek_to_itemB1b_(&mut v40,&mut v42);
        v58 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v155._0_8_) as *mut [u8; 16];
        v62 = (v13 as u64) as *mut u32;
        if v155._8_4_ != 0 {
          v94 = a3 as u32;
          v83 = v58;
          v54 = v155._8_4_;
          loop {
            v77 = (v54 as u64) << 3;
            v65 = &mut v43;
            loop {
              v66 = &mut v65[1];
              v85 = *v65 as *mut u32;
              v62 = (*(&mut v83[0x21][8] as *mut u32) as u64) as *mut u32;
              if *(*v83 as *mut u32) & 1 != 0 {
                break;
              }
              if v62 <= v85 {
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v85,v62,0x1099301d0);
                v66 = v63;
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v86,v66,0x1099301d0); // return-dupe
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
              }
              v60 = *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64);
              if v60 == 0 {
                /* kuna: unstructured goto to label_105bda3a0 */ panic!("kuna: unstructured goto to label_105bda3a0");
              }
              v83 = &mut v83[0x22][v85 as i64 * 8] as *mut [u8; 16];
              v60 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v60,v83);
              v62 = v85;
              if v60 != 0 {
                /* kuna: unstructured goto to label_105bda064 */ panic!("kuna: unstructured goto to label_105bda064");
              }
              v60 = *(*v83 as *mut i64);
              v69 = *((v60 + 0x10) as *mut u64);
              if 0x7fffffffffffffff <= v69 {
                /* kuna: unstructured goto to label_105bda08c */ panic!("kuna: unstructured goto to label_105bda08c");
              }
              *((v60 + 0x10) as *mut u64) = v69 + 1;
              v83 = *((v60 + 0x28) as *mut *mut [u8; 16]);
              if v83 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105bda098 */ panic!("kuna: unstructured goto to label_105bda098");
              }
              *((v60 + 0x10) as *mut u64) = v69;
              v77 -= 8;
              v65 = v66;
              if v77 == 0 {
                /* kuna: unstructured goto to label_105bda04c */ panic!("kuna: unstructured goto to label_105bda04c");
              }
            }
            if v62 <= v85 {
              break;
            }
            v159._0_16_ = *((v83 as i64 + v85 as i64 * 0x68 + 0x250) as *mut [u8; 16]);
            v158._0_16_ = *((v83 as i64 + v85 as i64 * 0x68 + 0x240) as *mut [u8; 16]);
            v45._0_16_ = *((v83 as i64 + v85 as i64 * 0x68 + 0x230) as *mut [u8; 16]);
            v157 = 0x101;
            if v75[0x38] != 1 { // branch-flip
              if v75[0x38] != 2 {
                break;
              }
            }
            else {
              v13 = v75[0x39];
              v69 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v28,v45,&mut v75[0x40]);
              if v69 & 0xff != 0 { // branch-flip
                if v69 as u32 & 0xff == 0xfe {
                  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                }
                if b'\0' <= (v69 as u8) {
                  break;
                }
              }
              else if v13 & 1 != 0 {
                break;
              }
            }
            v62 = (v48 & 0xff) as *mut u32;
            if v48 as u8 != 0x2 { // branch-flip
              if v95 == 0 {
                /* kuna: unstructured goto to label_105bd98a8 */ panic!("kuna: unstructured goto to label_105bd98a8");
              }
              if v95 != 2 {
                v69 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v28,v45,&mut v46);
                if v69 & 0xff != 0 { // branch-flip
                  if v69 as u32 & 0xff == 0xfe {
                    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                  }
                  if b'\0' <= (v69 as u8) {
// label_105bd98a8:
                    v48 = CONCAT71(v48._1_7_,2);
                    /* kuna: unstructured goto to label_105bd98b0 */ panic!("kuna: unstructured goto to label_105bd98b0");
                  }
                }
                else {
                  if a3 as u64 & 1 != 0 {
                    /* kuna: unstructured goto to label_105bd98a8 */ panic!("kuna: unstructured goto to label_105bd98a8");
                  }
                  a3 = core::ptr::null_mut__;
                }
                v95 = 1;
              }
              v82 = v92;
              v54 = v93;
            }
            else {
// label_105bd98b0:
              a3 = v81;
              v65 = (v94 as u64) as *mut i64;
              v95 = v81 as u32;
              v68 = v64;
// label_105bd98d4:
              loop {
                if v51._8_4_ == 0 {
// label_105bd9ae0:
                  v94 = v65 as u32;
                  v141 = v65 as u8;
                  v46 = v92;
                  v144 = v93 as u8;
                  v131 = v68;
                  v132 = v89 as u8;
                  v133 = v90;
                  v138 = v91 as u8;
                  v139 = v88;
                  v83 = 0x1 as *mut [u8; 16];
                  v81 = (v95 as u64) as *mut i64;
                  v140 = v95 as u8;
                  v64 = v68;
                  /* kuna: unstructured goto to label_105bd9c00 */ panic!("kuna: unstructured goto to label_105bd9c00");
                }
                v81 = *(&mut v51[ZEXT48(v51._8_4_) * 0x70] as *mut *mut i64);
                if (*v81 != 1 || ((*(&mut v81[0x263] as *mut u32) as u64) <= *(&mut v51[ZEXT48(v51._8_4_) * 0x70 + 8] as *mut u64))) {
                  /* kuna: unstructured goto to label_105bd9ae0 */ panic!("kuna: unstructured goto to label_105bd9ae0");
                }
                v81 = &mut v81[*(&mut v51[ZEXT48(v51._8_4_) * 0x70 + 8] as *mut u64) * 0x13];
                v69 = v81[0x268];
                v171 = (v69 >> 0x38) as u8;
                v170 = (v69 >> 0x18) as u32;
                v169 = (v69 >> 0x10) as u8;
                v168 = (v69 >> 8) as u8;
                v44 = v69 as u8;
                v172 = ((v81[0x269] as u64) >> 8) as [u8; 7];
                v47 = v81[0x269] as u8;
                v173 = v81[0x26a];
                v175 = ((v81[0x26b] as u64) >> 8) as [u8; 7];
                v174 = v81[0x26b] as u8;
                v176._0_16_ = *(&mut v81[0x26c] as *mut [u8; 16]);
                v177 = v81[0x26e];
                if v44 == 0 {
                  /* kuna: unstructured goto to label_105bd9984 */ panic!("kuna: unstructured goto to label_105bd9984");
                }
                if v44 != 1 {
                  /* kuna: unstructured goto to label_105bd9ae0 */ panic!("kuna: unstructured goto to label_105bd9ae0");
                }
                v66 = (v168 as u64) as *mut i64;
                v61 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v28,&mut v47,v45);
                if v61 & 0xff != 0 { // branch-flip
                  if v61 as u32 & 0xff == 0xfe {
                    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                  }
                  if 0x1 <= (v61 as u8) {
                    /* kuna: unstructured goto to label_105bd9ae0 */ panic!("kuna: unstructured goto to label_105bd9ae0");
                  }
                }
                else if v69 & 0x100 == 0 {
                  /* kuna: unstructured goto to label_105bd9ae0 */ panic!("kuna: unstructured goto to label_105bd9ae0");
                }
// label_105bd9984:
                v64 = *(&mut v81[0x268] as *mut u8);
                v71 = v81;
                v85 = v62;
                if v64 == 0x1 {
                  v77 = v81[0x26a];
                  v171 = (v77 >> 0x38) as u8;
                  v170 = (v77 >> 0x18) as u32;
                  v169 = (v77 >> 0x10) as u8;
                  v168 = (v77 >> 8) as u8;
                  v44 = v77 as u8;
                  v172 = ((v81[0x26b] as u64) >> 8) as [u8; 7];
                  v47 = v81[0x26b] as u8;
                  v173 = v81[0x26c];
                  v175 = ((v81[0x26d] as u64) >> 8) as [u8; 7];
                  v174 = v81[0x26d] as u8;
                  v94 = *(&mut v81[0x26e] as *mut u8) as u32;
                  v85 = v81[0x269] as *mut u32;
                  v71 = (*((v81 as i64 + 0x1341) as *mut u8) as u64) as *mut i64;
                }
                v11 = *(&mut v81[0x26f] as *mut u32);
                v13 = *(&mut v81[0x270] as *mut u8);
                v82 = v65;
                if v13 == 1 {
                  v178 = v81[0x272];
                  v77 = v81[0x275];
                  v180 = ((v81[0x273] as u64) >> 8) as [u8; 7];
                  v179 = v81[0x273] as u8;
                  v182 = ((v81[0x274] as u64) >> 8) as [u8; 7];
                  v181 = v81[0x274] as u8;
                  v185 = (v77 >> 0x28) as [u8; 3];
                  v184 = (v77 >> 8) as i32;
                  v183 = v77 as u8;
                  v66 = (*(&mut v81[0x276] as *mut u8) as u64) as *mut i64;
                  v82 = v81[0x271] as *mut i64;
                  a3 = (*((v81 as i64 + 0x1381) as *mut u8) as u64) as *mut i64;
                }
                v164 = v81[0x264];
                v165 = v81[0x265];
                v166 = v81[0x266];
                v167 = v81[0x267];
                v160 = CONCAT17(v171,CONCAT43(v170,CONCAT12(v169,CONCAT11(v168,v44))));
                v161 = CONCAT71(v172,v47);
                v163 = CONCAT71(v175,v174);
                v162 = v173;
                v18[8] = v179;
                v18._0_8_ = v178;
                v18._9_7_ = v180;
                v19._1_7_ = v182;
                v19[0] = v181;
                v19[8] = v183;
                v19._9_4_ = v184;
                v19._13_3_ = v185;
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB18_7storage16StorageAllocatorE4nextB18_(v25);
                v175 = SUB167(v18._0_16_,9);
                v174 = SUB161(v18._0_16_,8);
                v173 = SUB168(v18._0_16_,0);
                v176._0_16_ = v19._0_16_;
                v44 = v13;
                v168 = a3 as u8;
                v172 = ((v82 as u64) >> 8) as [u8; 7];
                v47 = v82 as u8;
                v54 = v66 as u32;
                v177 = CONCAT71(v177._1_7_,v66 as u8);
                v78 = v13 as u32;
                v86 = v65;
                if v78 == 0 {
// label_105bd98bc:
                  v62 = 0x2 as *mut u32;
                  /* kuna: unstructured goto to label_105bd98d4 */ panic!("kuna: unstructured goto to label_105bd98d4");
                }
                if v78 != 2 {
                  v69 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v28,v45,&mut v47);
                  if v69 & 0xff != 0 { // branch-flip
                    if v69 as u32 & 0xff == 0xfe {
                      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                    }
                    if b'\0' <= (v69 as u8) {
                      v62 = 0x2 as *mut u32;
                      /* kuna: unstructured goto to label_105bd98d4 */ panic!("kuna: unstructured goto to label_105bd98d4");
                    }
                  }
                  else if a3 as u64 & 1 != 0 {
                    /* kuna: unstructured goto to label_105bd98bc */ panic!("kuna: unstructured goto to label_105bd98bc");
                  }
                }
                v130 = v164;
                v48 = v165;
                v69 = v48;
                v16._8_8_ = v167;
                v16._0_8_ = v166;
                v134 = v160;
                v135 = v161;
                v136 = v162;
                v137 = v163;
                v17._0_16_ = v18._0_16_;
                v142 = v19._0_8_;
                v143 = v19._8_8_;
                v89 = v71 as u32;
                v91 = v94;
                v48._0_1_ = v165 as u8;
                v62 = (v165 & 0xff) as *mut u32;
                v53 = v48 as u8 == 0x2;
                v65 = a3;
                v88 = v11;
                v90 = v85;
                v92 = v82;
                v93 = v54;
                v95 = v78;
                v48 = v69;
                v68 = v64;
                if !(v53) {
                  break;
                }
              }
              v141 = a3 as u8;
              v46 = v82;
              v144 = v66 as u8;
              v131 = v64;
              v132 = v71 as u8;
              v133 = v85;
              v138 = v94 as u8;
              v139 = v11;
              v81 = (v78 as u64) as *mut i64;
              v140 = v13;
              v94 = a3 as u32;
            }
            v83 = ((v130 <= v73) as u64) as *mut [u8; 16];
            v65 = a3;
            v92 = v82;
            v93 = v54;
            if v130 == v73 {
              v54 = v62 as i32 - v12 as u32;
              if v54 == 0 {
                v69 = 0x10;
                if v62 as u64 & 1 == 0 {
                  v69 = 0x14;
                }
                v55 = memcmp((&mut v48 as i64 + 1) as *mut (),&mut (*a2)[9],v69);
                v54 = (0 < v55) as u32;
                if v55 <= -1 {
                  v54 = 0xffffffff;
                }
              }
              v83 = (((v54 as u8) < 0x1) as u64) as *mut [u8; 16];
            }
// label_105bd9c00:
            if (((v52[0] as i32 != 0 && (v66 = v52[(v52[0] & 0xffffffff) * 4 + -1] as *mut i64, *v66 == 1)) && (v69 = v52[(v52[0] & 0xffffffff) * 4], v69 < *(&mut v66[0x43] as *mut u32))) && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE24converge_fragment_prefixB7_(&mut v40,&mut v66[v69 * 0xd + 0x44],v83,&mut v49) & 1 != 0)) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v38);
              v83 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v155._0_8_) as *mut [u8; 16];
            }
            else {
              v85 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v155._0_8_) as *mut u32;
              if v155._8_4_ == 0 {
                /* kuna: unstructured goto to label_105bda04c */ panic!("kuna: unstructured goto to label_105bda04c");
              }
              v77 = ZEXT48(v155._8_4_) << 3;
              v66 = &mut v43;
              loop {
                v71 = &mut v66[1];
                v86 = *v66 as *mut i64;
                v66 = (v85[0x86] as u64) as *mut i64;
                if *v85 & 1 != 0 {
                  break;
                }
                if v66 <= v86 {
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v86,v66,0x1099301d0);
                  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                }
                v60 = *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64);
                if v60 == 0 {
                  /* kuna: unstructured goto to label_105bda3a0 */ panic!("kuna: unstructured goto to label_105bda3a0");
                }
                v62 = &mut v85[v86 as i64 * 2 + 0x88];
                v60 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v60,v62);
                if v60 != 0 {
                  /* kuna: unstructured goto to label_105bda064 */ panic!("kuna: unstructured goto to label_105bda064");
                }
                v60 = *(v62 as *mut i64);
                v69 = *((v60 + 0x10) as *mut u64);
                v85 = v62;
                if 0x7fffffffffffffff <= v69 {
                  /* kuna: unstructured goto to label_105bda08c */ panic!("kuna: unstructured goto to label_105bda08c");
                }
                *((v60 + 0x10) as *mut u64) = v69 + 1;
                v85 = *((v60 + 0x28) as *mut *mut u32);
                if v85 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105bda098 */ panic!("kuna: unstructured goto to label_105bda098");
                }
                *((v60 + 0x10) as *mut u64) = v69;
                v77 -= 8;
                v66 = v71;
                v62 = v85;
                if v77 == 0 {
                  /* kuna: unstructured goto to label_105bda04c */ panic!("kuna: unstructured goto to label_105bda04c");
                }
              }
              if v66 <= v86 {
                __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109931138);
                /* kuna: unstructured goto to label_105bda27c */ panic!("kuna: unstructured goto to label_105bda27c");
              }
              v62 = v85;
              v66 = v86;
              if (((v52[0] as i32 != 0 && (v71 = v52[(v52[0] & 0xffffffff) * 4 + -1] as *mut i64, *v71 == 1)) && ((v69 = v52[(v52[0] & 0xffffffff) * 4], v69 < *(&mut v71[0x43] as *mut u32) && ((*(&mut v71[v69 * 0xd + 0x4b] as *mut u8) == *(&mut v85[v86 as i64 * 0x1a + 0x96] as *mut u8) && (v66 = &mut v71[v69 * 0xd + 0x44], v71[v69 * 0xd + 0x47] == *(&mut v85[v86 as i64 * 0x1a + 0x8e] as *mut i64))))))) && (*(&mut v71[v69 * 0xd + 0x48] as *mut u8) == *(&mut v85[v86 as i64 * 0x1a + 0x90] as *mut u8))) {
                v62 = *(&mut v85[v86 as i64 * 0x1a + 0x88] as *mut *mut u32);
                if *(&mut v71[v69 * 0xd + 0x48] as *mut u8) & 1 == 0 {
                  if (*((v71 as i64 + v69 * 0x68 + 0x241) as *mut i64) == *((v85 as i64 + v86 as i64 * 0x68 + 0x241) as *mut i64) && *((v71 as i64 + v69 * 0x68 + 0x249) as *mut i64) == *((v85 as i64 + v86 as i64 * 0x68 + 0x249) as *mut i64)) && *((v71 as i64 + v69 * 0x68 + 0x251) as *mut i32) == *((v85 as i64 + v86 as i64 * 0x68 + 0x251) as *mut i32) {
                    /* kuna: unstructured goto to label_105bd9dd0 */ panic!("kuna: unstructured goto to label_105bd9dd0");
                  }
                  /* kuna: unstructured goto to label_105bd9e14 */ panic!("kuna: unstructured goto to label_105bd9e14");
                }
                if *((v71 as i64 + v69 * 0x68 + 0x249) as *mut i64) != *((v85 as i64 + v86 as i64 * 0x68 + 0x249) as *mut i64) || *((v71 as i64 + v69 * 0x68 + 0x241) as *mut i64) != *((v85 as i64 + v86 as i64 * 0x68 + 0x241) as *mut i64) {
                  /* kuna: unstructured goto to label_105bd9e14 */ panic!("kuna: unstructured goto to label_105bd9e14");
                }
// label_105bd9dd0:
                if *(&mut v85[v86 as i64 * 0x1a + 0x8c] as *mut u64) < (v71[v69 * 0xd + 0x46] as u64) {
                  /* kuna: unstructured goto to label_105bd9e14 */ panic!("kuna: unstructured goto to label_105bd9e14");
                }
                v61 = *(&mut v85[v86 as i64 * 0x1a + 0x8a] as *mut i64) + *(&mut v85[v86 as i64 * 0x1a + 0x8c] as *mut u64);
                v10 = *v66 as *mut u32;
                v4 = v71[v69 * 0xd + 0x45] + v71[v69 * 0xd + 0x46];
                if v62 != v10 { // branch-flip
                  v68 = v62 as u8 - v10 as u8;
// label_105bd9e08:
                  if 0x1 <= v68 {
                    /* kuna: unstructured goto to label_105bd9e14 */ panic!("kuna: unstructured goto to label_105bd9e14");
                  }
                }
                else if v62 == core::ptr::null_mut__ {
                  v68 = v4 < v61;
                  if v61 < v4 {
                    v68 = 0xff;
                  }
                  /* kuna: unstructured goto to label_105bd9e08 */ panic!("kuna: unstructured goto to label_105bd9e08");
                }
                if v83 as i32 != 0 { // branch-flip
                  v82 = &mut v71[v69 * 0xd + 0x4c];
                  v74 = *(&mut v85[v86 as i64 * 0x1a + 0xa0] as *mut u64);
                  v7 = *(&mut v85[v86 as i64 * 0x1a + 0x9a] as *mut u64);
                  if v74 <= 1 {
                    v7 = v74;
                  }
                  v76 = v71[v69 * 0xd + 0x50];
                  v8 = v71[v69 * 0xd + 0x4d];
                  if v76 <= 1 {
                    v8 = v76;
                  }
                  v84 = *v82 as *mut i64;
                  if v7 != v8 { // branch-flip
                    if v76 <= 1 {
                      v84 = v82;
                    }
                  }
                  else {
                    if v76 <= 1 {
                      v84 = v82;
                    }
                    v9 = *(&mut v85[v86 as i64 * 0x1a + 0x98] as *mut *mut u32);
                    if v74 <= 1 {
                      v9 = &mut v85[v86 as i64 * 0x1a + 0x98];
                    }
                    if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v9,v84,v7) & 1 != 0 {
                      /* kuna: unstructured goto to label_105bd9f54 */ panic!("kuna: unstructured goto to label_105bd9f54");
                    }
                  }
                  v20._8_8_ = 0;
                  v20._0_8_ = v176._8_8_;
                  v176._0_16_ = v20._0_16_ << 0x40;
                  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v44,v84,&mut v84[v8 * 4]);
                  v178 = v173;
                  v180 = v175;
                  v179 = v174;
                  if v62 != *v66 as *mut u32 { // branch-flip
                    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0EB1c_(&mut v40,1,&mut v44);
                  }
                  else {
                    v77 = v71[v69 * 0xd + 0x45];
                    v60 = v71[v69 * 0xd + 0x46];
                    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0EB1c_(&mut v40,1,&mut v44);
                    if v62 == core::ptr::null_mut__ {
                      v4 = v60 + v77;
// label_105bd9f68:
                      if v4 != v61 {
                        /* kuna: unstructured goto to label_105bd972c */ panic!("kuna: unstructured goto to label_105bd972c");
                      }
                    }
                    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v38); // crossjump-dupe
                  }
                }
                else {
// label_105bd9f54:
                  if v62 == v10 {
                    if v62 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105bd9f68 */ panic!("kuna: unstructured goto to label_105bd9f68");
                    }
                    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v38);
                  }
                }
              }
              else {
// label_105bd9e14:
                if v83 as i32 != 0 {
                  v20._0_16_ = *(&mut v85[v86 as i64 * 0x1a + 0x8e] as *mut [u8; 16]);
                  v87 = *(&mut v85[v86 as i64 * 0x1a + 0x92] as *mut [u8; 16]);
                  v180 = SUB167(v20._0_16_,9);
                  v179 = SUB161(v20._0_16_,8);
                  v178 = SUB168(v20._0_16_,0);
                  v185 = SUB163(v87,0xd);
                  v184 = SUB164(v87,9);
                  v183 = SUB161(v87,8);
                  v182 = SUB167(v87,1);
                  v181 = SUB161(v87,0);
                  v69 = *(&mut v85[v86 as i64 * 0x1a + 0x9a] as *mut u64);
                  v10 = *(&mut v85[v86 as i64 * 0x1a + 0x98] as *mut *mut u32);
                  if *(&mut v85[v86 as i64 * 0x1a + 0xa0] as *mut u64) <= 1 {
                    v69 = *(&mut v85[v86 as i64 * 0x1a + 0xa0] as *mut u64);
                    v10 = &mut v85[v86 as i64 * 0x1a + 0x98];
                  }
                  if v69 != 0 {
                    v77 = v69 << 5;
                    if v179 & 1 != 0 { // branch-flip
                      v71 = (v10 as i64 + 9) as *mut i64;
                      loop {
                        if ((*((v71 as i64 + -9) as *mut u64) == v178 && (*((v71 as i64 + -1) as *mut u8) == v179)) && (v71[1] == SUB168(v87,1) && *v71 == CONCAT17(v181,v180))) {
                          /* kuna: unstructured goto to label_105bd972c */ panic!("kuna: unstructured goto to label_105bd972c");
                        }
                        v71 = &mut v71[4];
                        v77 -= 0x20;
                        if !(v77 != 0) {
                          break;
                        }
                      }
                    }
                    else {
                      v71 = (v10 as i64 + 9) as *mut i64;
                      loop {
                        if ((*((v71 as i64 + -9) as *mut u64) == v178 && (*((v71 as i64 + -1) as *mut u8) == v179)) && ((*v71 == CONCAT17(v181,v180) && v71[1] == SUB168(v87,1)) && *(&mut v71[2] as *mut i32) == v184)) {
                          /* kuna: unstructured goto to label_105bd972c */ panic!("kuna: unstructured goto to label_105bd972c");
                        }
                        v71 = &mut v71[4];
                        v77 -= 0x20;
                        if !(v77 != 0) {
                          break;
                        }
                      }
                    }
                  }
                  v87 = *((v85 as i64 + v86 as i64 * 0x68 + 0x241) as *mut [u8; 16]);
                  v173 = SUB168(v87,7);
                  v172 = SUB167(v87,0);
                  v175 = ((*(&mut v85[v86 as i64 * 0x1a + 0x94] as *mut u64) as u64) >> 8) as [u8; 7];
                  v174 = *(&mut v85[v86 as i64 * 0x1a + 0x94] as *mut u64) as u8;
                  v171 = SUB161(v20._0_16_,7);
                  v170 = SUB164(v20._0_16_,3);
                  v169 = SUB161(v20._0_16_,2);
                  v168 = SUB161(v20._0_16_,1);
                  v44 = SUB161(v20._0_16_,0);
                  v47 = v179;
                  v59 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_14fragment_index8FragmentNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(v155._0_8_);
                  v6 = core::ptr::null_mut__;
                  if v36._0_8_ != 2 {
                    v6 = v36;
                  }
                  __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB16_7storage16StorageAllocatorE11update_withNCNvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E28converge_resolved_visibilitys0_0EB16_(v59,&mut v43,v155._8_4_,&mut v44,1,v6);
                }
              }
// label_105bd972c:
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE4nextB1b_(&mut v40);
              v83 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v155._0_8_) as *mut [u8; 16];
              v86 = v66;
            }
            a3 = v65;
            v54 = v155._8_4_;
            if v155._8_4_ == 0 {
              /* kuna: unstructured goto to label_105bda04c */ panic!("kuna: unstructured goto to label_105bda04c");
            }
          }
          v172 = ((v145 as u64) >> 8) as [u8; 7];
          v47 = v145 as u8;
          v171 = ((v49 as u64) >> 0x38) as u8;
          v170 = ((v49 as u64) >> 0x18) as u32;
          v169 = ((v49 as u64) >> 0x10) as u8;
          v168 = ((v49 as u64) >> 8) as u8;
          v44 = v49 as u8;
          v173 = v146;
          __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEEB8_(v21,&mut v44);
          /* kuna: unstructured goto to label_105bd90a4 */ panic!("kuna: unstructured goto to label_105bd90a4");
        }
// label_105bda04c:
        v60 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
// label_105bda064:
        v171 = ((v60 as u64) >> 0x38) as u8;
        v170 = ((v60 as u64) >> 0x18) as u32;
        v169 = ((v60 as u64) >> 0x10) as u8;
        v168 = ((v60 as u64) >> 8) as u8;
        v44 = v60 as u8;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,&mut v44,0x10994d4c0,0x10994d320);
        v85 = v62;
// label_105bda08c:
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
// label_105bda098:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10994d338);
        /* kuna: unstructured goto to label_105bda0a4 */ panic!("kuna: unstructured goto to label_105bda0a4");
      }
      if v13 != 1 {
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v38);
        /* kuna: unstructured goto to label_105bd941c */ panic!("kuna: unstructured goto to label_105bd941c");
      }
      v14 = v75[1];
      v129 = 0;
      v20._0_16_ = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE18locate_fragment_idB7_(a5,&mut v75[8],&mut v38,v25);
      v83 = SUB168(v20._0_16_,8);
      if SUB168(v20._0_16_,0) & 1 != 0 {
        if 5 <= v129 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25._0_8_,v129 * 0x30,8);
        }
        if v14 & 1 == 0 {
          if (((v52[0] as i32 != 0 && (v65 = v52[(v52[0] & 0xffffffff) * 4 + -1] as *mut i64, *v65 == 1)) && (v69 = v52[(v52[0] & 0xffffffff) * 4], v69 < *(&mut v65[0x43] as *mut u32))) && ((v65[v69 * 0xd + 0x44] == 0 && (v65[v69 * 0xd + 0x45] as *mut u8 == &mut (*v83)[1])))) {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v38);
            /* kuna: unstructured goto to label_105bd941c */ panic!("kuna: unstructured goto to label_105bd941c");
          }
        }
        /* kuna: unstructured goto to label_105bd9430 */ panic!("kuna: unstructured goto to label_105bd9430");
      }
// label_105bda3b8:
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v40);
      v83 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(_seal_start_boundary_fragment_is_missing_from_its_baseline_,0x39,&mut v40) as *mut [u8; 16];
      if 5 <= v129 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25._0_8_,v129 * 0x30,8);
      }
    }
// label_105bda2c8:
    *a0 = 0;
    a0[1] = v83 as u64;
    /* kuna: unstructured goto to label_105bda2d4 */ panic!("kuna: unstructured goto to label_105bda2d4");
  }
// label_105bda0a8:
  if a6 & 1 != 0 { // branch-flip
// label_105bda0b0:
    if a4 != 0 {
      v79 = &mut a3[2];
      loop {
        v25._0_16_ = *v83;
        v51._0_16_ = v83[1];
        v56 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE31overlay_effective_seal_intervalB7_(v21,v25,v79);
        if v56 != 0 {
          *a0 = 0;
          a0[1] = v56;
          /* kuna: unstructured goto to label_105bda2d4 */ panic!("kuna: unstructured goto to label_105bda2d4");
        }
        v79 = &mut v79[0xe];
        v85 = &mut v85[-0x1c];
        if !(v85 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23insert_observed_seal_idB7_(v21,v83);
    memcpy(v25,v21,0x118);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a1);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a1 as i64 + 0x28);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a1 as i64 + 0x50);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a1 as i64 + 0x78);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB1t_7storage16StorageAllocatorEEB1t_(a1 as i64 + 0xa0);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a1 as i64 + 200);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a1 as i64 + 0xf0);
    memcpy(a1,v25,0x118);
    memcpy(a0,v28,0x118);
    v56 = *a3;
    *a3 = v56 + -1;
    LORelease();
    if v56 != 1 {
      return;
    }
  }
  else {
    v67 = core::ptr::null_mut__;
    v58 = &mut a3[2] as *mut [u8; 16];
    v80 = v85;
    loop {
      if v80 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105bda0b0 */ panic!("kuna: unstructured goto to label_105bda0b0");
      }
      if v67 == __mh_execute_header {
        v56 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3num5error15TryFromIntErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(2,_too_many_seal_intervals_,0x17);
        break;
      }
      v1 = &mut v67[1];
      v2 = &mut v58[7];
      v52[7] = *(v58[3] as *mut u64);
      v52[5] = *(v58[2] as *mut u64);
      v52[6] = *((v58[2] as i64 + 8) as *mut i64);
      v119._0_16_ = v58[2];
      v52[3] = *(v58[1] as *mut u64);
      v52[4] = *((v58[1] as i64 + 8) as *mut i64);
      v118._0_16_ = v58[1];
      v52[1] = *(*v58 as *mut u64);
      v52[2] = *((*v58 as i64 + 8) as *mut i64);
      v117._0_16_ = *v58;
      v38 = *(*v83 as *mut u64);
      v39 = *(&mut (*v83)[8] as *mut *mut i64);
      v25._0_16_ = *v83;
      v115 = *(v83[1] as *mut *mut ());
      v52[0] = *(&mut v83[1][8] as *mut u64);
      v51._0_16_ = v83[1];
      v128 = *((v58[6] as i64 + 8) as *mut i64);
      v126 = *((v58[5] as i64 + 8) as *mut i64);
      v127 = *(v58[6] as *mut i64);
      v124 = *((v58[4] as i64 + 8) as *mut i64);
      v125 = *(v58[5] as *mut i64);
      v122 = *((v58[3] as i64 + 8) as *mut i64);
      v123 = *(v58[4] as *mut i64);
      v121 = SUB84(v67,0);
      v120 = v52[7];
      v56 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE35insert_indexed_legacy_seal_intervalB7_(v21,v25);
      v80 = &mut v80[-0x1c];
      v67 = v1;
      v58 = v2;
      if !(v56 == 0) {
        break;
      }
    }
    *a0 = 0;
    a0[1] = v56;
// label_105bda2d4:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v28);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v29);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v30);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v31);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB1t_7storage16StorageAllocatorEEB1t_(v33);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v35);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v34);
    a3 = v50;
// label_105bda314:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v21);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v22);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v23);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v24);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB1t_7storage16StorageAllocatorEEB1t_(v26);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v32);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v27);
    v56 = *a3;
    *a3 = v56 + -1;
    LORelease();
    if v56 != 1 {
      return;
    }
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSINtNtCs3D23YHuNlAj_7deltadb4seal14SealedIntervalNtNtBM_5delta7DeltaIdEE9drop_slowBM_(&mut v50);
  return;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v86,v66,0x1099301d0);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
// label_105bda0a4:
  a3 = v50;
  /* kuna: unstructured goto to label_105bda0a8 */ panic!("kuna: unstructured goto to label_105bda0a8");
}
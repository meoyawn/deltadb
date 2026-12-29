// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105da55f0
// Symbol: __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB6_7storage16StorageAllocatorB1n_EB6_
// Demangled: deltadb::worktree_text::content_projection::plan_content_changes::<deltadb::storage::StorageAllocator, deltadb::storage::StorageAllocator>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB6_7storage16StorageAllocatorB1n_EB6_(mut a0: *mut i64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: u64, mut a4: *mut (), mut a5: *mut (), mut a6: u32) // return-dupe x3
{
  let mut v1: u8; // stack - 0x1120 | w9
  let mut v2: *mut u64; // x8
  let mut v3: u64; // x20 | x25 | x8
  let mut v4: u64; // stack - 0x28d8 | x8 | x9
  let mut v5: u8; // w8
  let mut v6: u8; // stack - 0x28fc | w11 | w8
  let mut v7: u8; // stack - 0x2900 | w8
  let mut v8: u8; // stack - 0x10f8 | w20
  let mut v9: [u8; 16]; // q0 | stack - 0x1174 | stack - 0x1178 | stack - 0x1180 | stack - 0x11e8 | stack - 0x11f0 | stack - 0x80 | w10 | w9 | x8
  let mut v10: [u8; 16]; // q0 | stack - 0x1108 | stack - 0x1117 | stack - 0x1118 | stack - 0x1120 | stack - 0x22e0 | x1:x0
  let mut v11: [u8; 16]; // q0 | q1 | stack - 0x1108 | stack - 0x1110 | stack - 0x1117 | stack - 0x1118 | stack - 0x22e0 | x1:x0
  let mut v12: *mut u64; // stack - 0x28e0 | x0 | x10 | x9
  let mut v13: i64; // tmp
  let mut v14: u64; // stack - 0x1268 | x11 | x20 | x25
  let mut v15: u64; // stack - 0x1120 | stack - 0x2380 | x21
  let mut v16: [u8; 7]; // stack - 0x111f
  let mut v17: u64; // stack - 0x1288 | stack - 0x1298 | stack - 0x2868 | x12 | x21 | x26 | x9
  let mut v18: u8; // stack - 0x1120 | w8
  let mut v19: [u8; 544]; // stack - 0x25d8 | w11
  let mut v20: i64; // d0 | d1 | q1 | stack - 0x22e0 | stack - 0x2360 | x9
  let mut v21: [u8; 544]; // stack - 0x2800
  let mut v22: i64; // d1 | q0 | q1 | stack - 0x22a8 | stack - 0x2328
  let mut v23: u32; // stack - 0x1108
  let mut v24: i64; // d0 | stack - 0x2378 | x8
  let mut v25: i64; // d0 | stack - 0x1258 | stack - 0xd0
  let mut v26: [u8; 16]; // q0 | stack - 0x1110 | stack - 0x1117 | stack - 0x1118 | stack - 0x1238 | stack - 0x1240 | stack - 0x98 | stack - 0xa0 | x13 | x20 | x23 | x8
  let mut v27: [u64; 5]; // stack - 0x1ea8
  let mut v28: u32; // stack - 0x11e8 | stack - 0x77 | w10
  let mut v29: u32; // stack - 0x11f0 | stack - 0x77 | w10
  let mut v30: i64; // d0 | stack - 0x1258 | x8
  let mut v31: [i64; 4]; // stack - 0x1140 | x8
  let mut v32: u64; // d0 | stack - 0x11a0 | stack - 0xa0
  let mut v33: i64; // d0 | stack - 0x1120 | stack - 0x23b0 | x8
  let mut v34: i64; // stack - 0x1240 | x8
  let mut v35: i64; // d1 | stack - 0x2308 | x8
  let mut v36: [u8; 3032]; // stack - 0x1e80
  let mut v37: bool; // cy | tmpcy
  let mut v38: bool; // stack - 0x28a4 | tmpzr | w9 | zr
  let mut v39: i64; // d1 | stack - 0x1118 | stack - 0x2368 | stack - 0x2938 | x0 | x10 | x19 | x8
  let mut v40: *mut u64; // x0 | x20 | x26 | x8 | x9
  let mut v41: u64; // stack - 0x1120 | x0
  let mut v42: u64; // stack - 0x1260 | stack - 0x2818 | stack - 0x98 | x1 | x10 | x13 | x19 | x21 | x23 | x24 | x8
  let mut v43: u64; // stack - 0xa0 | x2 | x20 | x23
  let mut v44: u32; // stack - 0x288c | w10 | w11 | w21 | w8 | w9
  let mut v45: *mut i64; // stack - 0x22d8 | x10 | x8
  let mut v46: i64; // stack - 0x2870 | x10 | x27 | x8
  let mut v47: u64; // stack - 0x2898 | x19 | x8
  let mut v48: u64; // stack - 0x2928 | x8 | x9
  let mut v49: *mut [u8; 16]; // x8
  let mut v50: u32; // w9
  let mut v51: u64; // stack - 0x2880 | x0 | x10 | x11 | x21 | x23 | x9
  let mut v52: u64; // stack - 0x1110 | stack - 0x1288 | stack - 0x1298 | stack - 0x12a8 | stack - 0x2848 | stack - 0x2868 | x0 | x12 | x21 | x26 | x9
  let mut v53: *mut u64; // stack - 0x28b8 | stack - 0x28e0 | x0 | x10 | x8 | x9
  let mut v54: u64; // stack - 0x1108 | stack - 0x1298 | stack - 0x2840 | stack - 0x2868 | stack - 0x28b0 | stack - 0x28c8 | x10 | x20 | x21 | x24 | x26 | x8 | x9
  let mut v55: u8; // w10
  let mut v56: *mut u64; // x10 | x8
  let mut v57: *mut u64; // x10
  let mut v58: *mut u32; // x10 | x20
  let mut v59: u64; // x10 | x19 | x22 | x26 | x27
  let mut v60: *mut u8; // x11
  let mut v61: *mut [u8; 16]; // stack - 0x2948 | x10 | x11 | x8
  let mut v62: u64; // stack - 0x1280 | stack - 0x2898 | x19 | x20 | x22 | x27 | x8
  let mut v63: u64; // stack - 0x1290 | stack - 0x2808 | x12 | x19 | x22 | x8
  let mut v64: i64; // stack - 0x1230 | stack - 0x2870 | stack - 0x90 | x10 | x19 | x24 | x27 | x8
  let mut v65: i64; // stack - 0x2860 | x19
  let mut v66: u8; // stack - 0x10f8 | w20 | w23
  let mut v67: i64; // q1 | x20 | x9
  let mut v68: u64; // stack - 0x1108 | stack - 0x1110 | stack - 0x1268 | stack - 0x2808 | stack - 0x2840 | stack - 0x2880 | x10 | x11 | x19 | x20 | x23 | x24 | x25 | x26 | x27 | x8 | x9
  let mut v69: u32; // stack - 0x288c | w10 | w13 | w21 | w8
  let mut v70: u64; // stack - 0x1278 | stack - 0x2868 | x10 | x20 | x21 | x25 | x8
  let mut v71: i64; // x10 | x22
  let mut v72: u32; // w23
  let mut v73: u64; // stack - 0x1288 | stack - 0x2810 | stack - 0xa0 | x1 | x20 | x21 | x23 | x26 | x8
  let mut v74: i64; // stack - 0x2810 | stack - 0x2888 | x11 | x24 | x8
  let mut v75: *mut u8; // x24
  let mut v76: u32; // w25
  let mut v77: u64; // stack - 0x1120 | stack - 0x1260 | stack - 0x12a8 | x0 | x10 | x11 | x23 | x24 | x25
  let mut v78: u64; // stack - 0x1108 | stack - 0x1280 | stack - 0x2850 | x19 | x22 | x27 | x8
  let mut v79: u64; // stack - 0x1270 | x14 | x23 | x24 | x25 | x28
  let mut v80: u64; // stack - 0x2920 | x8
  let mut v81: i64; // stack - 0x28c0 | stack - 0x28d0 | x23 | x9
  let mut v82: u64; // stack - 0x1270 | stack - 0x28c8 | x10 | x14 | x20 | x23 | x24 | x25
  let mut v83: i64; // stack - 0x28c0 | stack - 0x28d0 | x10 | x23 | x8 | x9
  let mut v84: u64; // stack - 0x1270 | stack - 0x28b0 | stack - 0x28c8 | x14 | x20 | x23 | x24 | x25
  let mut v85: u64; // stack - 0x1120 | stack - 0x1298 | stack - 0x2868 | x10 | x21 | x26 | x8 | x9
  let mut v86: i64; // stack - 0x2830 | stack - 0x90 | x14 | x8 | x9
  let mut v87: i64; // stack - 0x2820 | stack - 0x88 | x12 | x8
  let mut v88: i64; // stack - 0x2810 | stack - 0x2888 | x11 | x19 | x8
  let mut v89: u64; // stack - 0x1118 | stack - 0x1290 | stack - 0x2808 | x11 | x12 | x19 | x22 | x8 | x9
  let mut v90: *mut (); // stack - 0x22d0 | stack - 0x25e0 | stack - 0x2878 | x10 | x22 | x24 | x4 | x9
  let mut v91: *mut (); // stack - 0x22d0 | stack - 0x23b8 | stack - 0x2828 | x10 | x14 | x21 | x5 | x8
  let mut v92: u64; // q0 | stack - 0x1118 | stack - 0x23a8
  let mut v93: u64; // stack - 0x23a0
  let mut v94: i64; // stack - 0x2398 | x1
  let mut v95: u64; // stack - 0x2390
  let mut v96: u64; // stack - 0x2388
  let mut v97: u64; // stack - 0x1120 | stack - 0x2380 | x21 | x8
  let mut v98: i64; // q0 | stack - 0x2370 | x8
  let mut v99: i64; // d1 | stack - 0x2368 | x19
  let mut v100: i64; // d0 | stack - 0x22e0 | stack - 0x2360 | x8
  let mut v101: u64; // q0 | stack - 0x2358
  let mut v102: u64; // d1 | stack - 0x2350
  let mut v103: u64; // d0 | q1 | stack - 0x22c8 | stack - 0x2348
  let mut v104: u64; // d0 | q0 | stack - 0x22c0 | stack - 0x2340
  let mut v105: u64; // q0 | stack - 0x22b8 | stack - 0x2338
  let mut v106: u64; // d1 | stack - 0x22b0 | stack - 0x2330
  let mut v107: i64; // q1 | stack - 0x22a8 | stack - 0x2328 | x8
  let mut v108: i64; // d0 | stack - 0x22a0 | stack - 0x2320
  let mut v109: i64; // q0 | stack - 0x2298 | stack - 0x2318
  let mut v110: i64; // stack - 0x2290 | stack - 0x2310 | x9
  let mut v111: [u8; 16]; // d0 | q0 | q1 | stack - 0x2300 | stack - 0xa0
  let mut v112: [u8; 16]; // q0 | q1 | stack - 0x22f0 | stack - 0x90 | x8
  let mut v113: [u8; 7]; // stack - 0x22d8
  let mut v114: u8; // stack - 0x22d1
  let mut v115: [u8; 7]; // stack - 0x22d0
  let mut v116: u8; // stack - 0x22c9
  let mut v117: u64; // d0 | d1 | q0 | q1 | stack - 0x22c8 | stack - 0x2348
  let mut v118: i64; // d0 | d1 | q0 | q1 | stack - 0x22c0 | stack - 0x2340
  let mut v119: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x22b8 | stack - 0x2330 | stack - 0x2338
  let mut v120: i64; // d0 | q1 | stack - 0x22a0 | stack - 0x2320
  let mut v121: i64; // d0 | q0 | stack - 0x2298 | stack - 0x2318
  let mut v122: i64; // q0 | stack - 0x2290 | stack - 0x2310 | x8 | x9
  let mut v123: u64; // stack - 0x2060
  let mut v124: u32; // stack - 0x1eb0
  let mut v125: u64; // stack - 0x12a8 | x0 | x8
  let mut v126: u64; // stack - 0x1298 | stack - 0x2868 | x21 | x26 | x9
  let mut v127: u64; // stack - 0x1290 | stack - 0x2808 | x12 | x19 | x22 | x8
  let mut v128: u64; // stack - 0x1288 | x12 | x21 | x26
  let mut v129: u64; // stack - 0x1280 | x19 | x22 | x27
  let mut v130: u64; // stack - 0x1278 | x20 | x25 | x8
  let mut v131: u64; // stack - 0x1270 | x14 | x23 | x24 | x25
  let mut v132: u64; // stack - 0x1268 | x11 | x20 | x25
  let mut v133: u64; // stack - 0x1260 | x10 | x23 | x24
  let mut v134: u64; // q0 | stack - 0x1250
  let mut v135: u64; // stack - 0x1248 | x8
  let mut v136: i64; // stack - 0x1238 | x8
  let mut v137: i64; // stack - 0x1230 | stack - 0x90 | x19 | x8
  let mut v138: u32; // stack - 0x11e0 | stack - 0x1228 | w8
  let mut v139: [u8; 3]; // stack - 0x11dc | stack - 0x1224
  let mut v140: [u8; 16]; // q0 | stack - 0x1118 | stack - 0x1220
  let mut v141: [u8; 16]; // q1 | stack - 0x1108 | stack - 0x1210
  let mut v142: u64; // stack - 0x10f8 | stack - 0x1200 | x8 | x9
  let mut v143: [u8; 3]; // stack - 0x11ec
  let mut v144: [u8; 3]; // stack - 0x11e4
  let mut v145: u32; // stack - 0x11e0 | stack - 0x1228 | w8
  let mut v146: [u8; 3]; // stack - 0x11dc
  let mut v147: u32; // stack - 0x10f7 | stack - 0x11d8 | w8 | w9
  let mut v148: [u8; 3]; // stack - 0x11d4
  let mut v149: [u8; 16]; // q0 | stack - 0x1120 | stack - 0x11d0
  let mut v150: u64; // d1 | stack - 0x11c0
  let mut v151: u64; // q1 | stack - 0x11b8
  let mut v152: u64; // stack - 0x1100 | stack - 0x11b0 | x8 | x9
  let mut v153: u64; // q0 | stack - 0x1198 | stack - 0x98
  let mut v154: u64; // d1 | stack - 0x1190
  let mut v155: u64; // q1 | stack - 0x1188
  let mut v156: u64; // stack - 0x1180 | x8
  let mut v157: u32; // stack - 0x1178
  let mut v158: u32; // stack - 0x1174
  let mut v159: i64; // d0 | stack - 0x1169 | x8
  let mut v160: i64; // q0 | stack - 0x1161 | x10
  let mut v161: i32; // stack - 0x1159 | w12 | w8
  let mut v162: [u8; 16]; // q0 | stack - 0x1154 | x11 | x9
  let mut v163: i32; // stack - 0x1144 | w13 | w8
  let mut v164: [u8; 7]; // stack - 0x111f
  let mut v165: u8; // stack - 0x1118 | w21
  let mut v166: [u8; 7]; // stack - 0x1117
  let mut v167: u64; // d1 | q0 | stack - 0x1110 | stack - 0x11c0 | stack - 0x1288 | stack - 0x1298 | stack - 0x22d0 | stack - 0x23a0 | stack - 0x2848 | stack - 0x2868 | stack - 0x2920 | stack - 0x98 | x0 | x12 | x21 | x23 | x26 | x8 | x9
  let mut v168: u32; // stack - 0x1104
  let mut v169: u32; // stack - 0x1100
  let mut v170: u32; // stack - 0x10fc
  let mut v171: u32; // stack - 0x10f8 | w20
  let mut v172: u32; // stack - 0x10f4 | stack - 0x11dd | stack - 0x1225 | w8
  let mut v173: u64; // stack - 0x10f0 | stack - 0x2380 | x8
  let mut v174: u64; // stack - 0x10e8 | x0 | x21
  let mut v175: u64; // stack - 0x10e0
  let mut v176: u64; // stack - 0x1060
  let mut v177: u32; // stack - 0xef8
  let mut v178: [u8; 16]; // q0 | stack - 0x10f8 | stack - 0xef0
  let mut v179: u64; // stack - 0x1108 | stack - 0xee0 | x0
  let mut v180: u64; // stack - 0xed8
  let mut v181: u32; // stack - 0xcf0
  let mut v182: u64; // stack - 0xe8
  let mut v183: u8; // stack - 0xe0
  let mut v184: u64; // q0 | stack - 0x1250 | stack - 0xc8
  let mut v185: u64; // stack - 0x1248 | stack - 0xc0 | x8
  let mut v186: u8; // stack - 0xa8 | w8
  let mut v187: [u8; 16]; // q1 | stack - 0x10fc | stack - 0x1100 | stack - 0x1104 | stack - 0x1108 | stack - 0x1230 | stack - 0x90 | x12 | x14 | x8
  
  v176 = 0;
  v123 = 0;
  v39 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a4);
  if *((v39 + 0x10) as *mut u32) != 0 { // branch-flip
    v69 = 0;
    v67 = 0;
    v40 = (v39 + 0x18) as *mut u64;
    loop {
      v56 = &mut v40[2];
      v69 |= *v40 as u32;
      v67 = v40[1] + v67;
      v40 = v56;
      if !(v56 != &mut ((v39 + 0x18) as *mut u64)[*((v39 + 0x10) as *mut u32) as u64 * 2]) {
        break;
      }
    }
    v39 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a4 as i64 + 0x118);
    v44 = *((v39 + 0x10) as *mut u32);
    if v44 != 0 {
      /* kuna: unstructured goto to label_105da568c */ panic!("kuna: unstructured goto to label_105da568c");
    }
// label_105da5750:
    v71 = 0;
    v72 = 0;
    v39 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5);
    v44 = *((v39 + 0x10) as *mut u32);
    if v44 == 0 {
      /* kuna: unstructured goto to label_105da576c */ panic!("kuna: unstructured goto to label_105da576c");
    }
// label_105da56c4:
    v76 = 0;
    v74 = 0;
    v40 = (v39 + 0x18) as *mut u64;
    loop {
      v56 = &mut v40[2];
      v76 |= *v40 as u32;
      v74 = v40[1] + v74;
      v40 = v56;
      if !(v56 != &mut ((v39 + 0x18) as *mut u64)[v44 as u64 * 2]) {
        break;
      }
    }
    v40 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5 as i64 + 0x118) as *mut u64;
    v44 = *(&mut v40[2] as *mut u32);
    if v44 != 0 {
      /* kuna: unstructured goto to label_105da56fc */ panic!("kuna: unstructured goto to label_105da56fc");
    }
// label_105da5788:
    v39 = 0;
    v50 = 0;
    if (v69 | v72) & 1 == 0 {
      /* kuna: unstructured goto to label_105da579c */ panic!("kuna: unstructured goto to label_105da579c");
    }
// label_105da57a4:
    v51 = (v76 | v50) as u64;
    v55 = 0x2;
    v60 = &mut v18;
    if (v76 | v50) & 1 == 0 {
      if v39 != v74 {
        /* kuna: unstructured goto to label_105da57c0 */ panic!("kuna: unstructured goto to label_105da57c0");
      }
      /* kuna: unstructured goto to label_105da5834 */ panic!("kuna: unstructured goto to label_105da5834");
    }
    v18 = 0x2;
  }
  else {
    v67 = 0;
    v69 = 0;
    v39 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a4 as i64 + 0x118);
    v44 = *((v39 + 0x10) as *mut u32);
    if v44 == 0 {
      /* kuna: unstructured goto to label_105da5750 */ panic!("kuna: unstructured goto to label_105da5750");
    }
// label_105da568c:
    v72 = 0;
    v71 = 0;
    v40 = (v39 + 0x18) as *mut u64;
    loop {
      v56 = &mut v40[2];
      v72 |= *v40 as u32;
      v71 = v40[1] + v71;
      v40 = v56;
      if !(v56 != &mut ((v39 + 0x18) as *mut u64)[v44 as u64 * 2]) {
        break;
      }
    }
    v39 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5);
    v44 = *((v39 + 0x10) as *mut u32);
    if v44 != 0 {
      /* kuna: unstructured goto to label_105da56c4 */ panic!("kuna: unstructured goto to label_105da56c4");
    }
// label_105da576c:
    v74 = 0;
    v76 = 0;
    v40 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a5 as i64 + 0x118) as *mut u64;
    v44 = *(&mut v40[2] as *mut u32);
    if v44 == 0 {
      /* kuna: unstructured goto to label_105da5788 */ panic!("kuna: unstructured goto to label_105da5788");
    }
// label_105da56fc:
    v50 = 0;
    v39 = 0;
    v56 = &mut v40[3];
    loop {
      v57 = &mut v56[2];
      v50 |= *v56 as u32;
      v39 = v56[1] + v39;
      v56 = v57;
      if !(v57 != &mut (&mut v40[3])[v44 as u64 * 2]) {
        break;
      }
    }
    if (v69 | v72) & 1 != 0 {
      /* kuna: unstructured goto to label_105da57a4 */ panic!("kuna: unstructured goto to label_105da57a4");
    }
// label_105da579c:
    if v71 == v67 {
      /* kuna: unstructured goto to label_105da57a4 */ panic!("kuna: unstructured goto to label_105da57a4");
    }
// label_105da57c0:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
    if v40 == core::ptr::null_mut__ {
// label_105da6fac:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
      /* kuna: unstructured goto to label_105da6fb8 */ panic!("kuna: unstructured goto to label_105da6fb8");
    }
    *v40 = 0;
    v40[2] = 0;
    v40[5] = 0;
    v40[0xb] = 0;
    v40[0xc] = 8;
    v40[0xd] = 0;
    *(&mut v40[0xf] as *mut u8) = 2;
    *(&mut v40[0x18] as *mut u8) = 2;
    *(&mut v40[0x1e] as *mut u8) = 2;
    v40[0x1f] = 0;
    v40[0x20] = 0;
    *(&mut v40[0x21] as *mut u8) = 0;
    v18 = *((*a1 as i64 + 8) as *mut u8);
    v10._0_16_ = *((*a1 as i64 + 9) as *mut [u8; 16]);
    v113 = SUB167(v10._0_16_,8);
    v20 = SUB168(v10._0_16_,0);
    v115 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
    v114 = *(&mut a1[1][8] as *mut u64) as u8;
    v55 = 0x4;
    v60 = v19;
    v51 = *(*a1 as *mut u64);
// label_105da5834:
    *v60 = v55;
    if v18 != 0x2 {
      *((a0 as i64 + 0x11) as *mut i64) = v20;
      *((a0 as i64 + 0x19) as *mut u64) = CONCAT17(v114,v113);
      *(&mut a0[2] as *mut u8) = v18;
      a0[4] = CONCAT71(v115,v114);
      a0[5] = v40 as i64;
      *(&mut a0[6] as *mut u8) = v19[0];
      *a0 = -1;
      a0[1] = v51;
      return;
    }
  }
  v80 = a4 as i64 + 0x118;
  v45 = *((a4 as i64 + 0x20) as *mut *mut i64);
  if *((a4 as i64 + 8) as *mut i64) != 0 { // branch-flip
    if v45 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105da6fb8 */ panic!("kuna: unstructured goto to label_105da6fb8");
    }
    v20 = 0;
    v45 = (a4 as i64 + 8) as *mut i64;
  }
  else {
    v20 = 1;
    if v45 == core::ptr::null_mut__ {
      v20 = 2;
    }
  }
  v117 &= 0xffffffff00000000;
  v116 = ((a4 as u64) >> 0x38) as u8;
  v115 = SUB87(a4,0);
  v114 = ((v45 as u64) >> 0x38) as u8;
  v113 = SUB87(v45,0);
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v20);
  memcpy(v21,&mut v20,0x220);
  v45 = *((a5 as i64 + 0x20) as *mut *mut i64);
  v90 = a4; // branch-flip
  if *((a5 as i64 + 8) as *mut i64) != 0 {
    if v45 != core::ptr::null_mut__ {
// label_105da6fb8:
      v10._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68); // return-dupe
      v42 = SUB168(v10._0_16_,8);
      v77 = SUB168(v10._0_16_,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v77,v42,0x109930a28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v20 = 0;
    v45 = (a5 as i64 + 8) as *mut i64;
  }
  else {
    v20 = 1;
    if v45 == core::ptr::null_mut__ {
      v20 = 2;
    }
  }
  v117 &= 0xffffffff00000000;
  v116 = ((a5 as u64) >> 0x38) as u8;
  v115 = SUB87(a5,0);
  v114 = ((v45 as u64) >> 0x38) as u8;
  v113 = SUB87(v45,0);
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v20);
  memcpy(v19,&mut v20,0x220);
  v33 = 0;
  v92 = 8;
  v94 = 0;
  v93 = 0;
  v97 = 0;
  v95 = 1;
  v96 = 0;
  v164 = 0;
  v18 = b'\0';
  v166 = 0;
  v165 = 8;
  v168 = 0;
  v23 = 0;
  v167 = 0;
  v173 = 0;
  v170 = 0;
  v169 = 1;
  v172 = 0;
  v171 = 0;
  v91 = a5;
  __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v22,&mut v23);
  v117 = *(*a1 as *mut u64);
  v118 = *((*a1 as i64 + 8) as *mut u64);
  v119._0_16_ = a1[1];
  v20 = CONCAT71(v164,v18);
  v10[8] = v165;
  v10._0_8_ = v20;
  v10._9_7_ = v166;
  v114 = (v166 >> 0x30) as u8;
  v113 = SUB167(v10._0_16_,8);
  v116 = (v167 >> 0x38) as u8;
  v115 = v167 as [u8; 7];
  v35 = 0;
  if *((a4 as i64 + 0x2e8) as *mut i64) != 0 {
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v18,a4 as i64 + 0x2e8);
    v35 = CONCAT71(v164,v18);
    v26._1_7_ = v166;
    v26[0] = v165;
    v187._4_4_ = v168;
    v187._0_4_ = v23;
    v187._12_4_ = v170;
    v187._8_4_ = v169;
    v26._8_8_ = v167;
  }
  v24 = 0;
  v98 = 8;
  v104 = v118;
  v105 = v119._0_8_;
  v106 = v119._8_8_;
  v107 = v22;
  v108 = v120;
  v109 = v121;
  v99 = 0;
  v110 = v122;
  v101 = CONCAT17(v114,v113);
  v102 = CONCAT17(v116,v115);
  v100 = v20;
  v103 = v117;
  v112._0_16_ = v187._0_16_;
  v111._0_16_ = v26._0_16_;
  v51 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a3);
  v179 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a2);
  v168 = ((v179 as u64) >> 0x20) as u32;
  v23 = v179 as u32;
  v181 = 0;
  v182 = 0;
  v167 = v51;
  v164 = 0;
  v18 = b'\0';
  v183 = 0;
  v178._0_16_ = ZEXT816(0);
  v173 = 0;
  v172 = 0;
  v171 = 0;
  v174 = v51;
  v175 = 0;
  v169 = 1;
  v180 = 0;
  v177 = 1;
  __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB1k_7storage16StorageAllocatorE7advanceB1k_(&mut v18);
  memcpy(&mut v20,&mut v18,0x1048);
  v67 = *((a4 as i64 + 0x120) as *mut i64);
  v71 = *((a4 as i64 + 0x138) as *mut i64);
  v39 = v71;
  if v67 != 0 {
    v39 = a4 as i64 + 0x120;
  }
  v55 = 0x1;
  if v71 == 0 {
    v55 = 0x2;
  }
  v126 = 2;
  v46 = *(*a1 as *mut i64);
  v5 = *((*a1 as i64 + 8) as *mut u8);
  v44 = v5 as u32;
  v61 = (*a1 as i64 + 9) as *mut [u8; 16];
  v47 = *(*v61 as *mut [u8; 7]) as u64;
  v51 = *(a1[1] as *mut u64);
  v74 = *(&mut a1[1][8] as *mut i64);
  v6 = *((a4 as i64 + 0x310) as *mut u8);
  v7 = *((a5 as i64 + 0x310) as *mut u8);
  v48 = *((*a1 as i64 + 8) as *mut u64);
  if v67 != 0 {
    v55 = b'\0';
  }
  loop {
    v42 = v124 as u64;
    if v42 <= v125 { // branch-flip
      v89 = v127;
      if v126 == 2 {
        /* kuna: unstructured goto to label_105da6d44 */ panic!("kuna: unstructured goto to label_105da6d44");
      }
      v70 = v130;
      v52 = v126;
      v77 = v133;
      v68 = v132;
      v79 = v131;
      v84 = v131;
      v73 = v128;
      v62 = v129;
      if v126 != v128 {
        /* kuna: unstructured goto to label_105da5ea4 */ panic!("kuna: unstructured goto to label_105da5ea4");
      }
// label_105da5ca8:
      v126 = 2;
      v17 = v52;
      v85 = v52;
      v42 = v77;
      v14 = v68;
      v78 = v62;
      if v89 != v62 && v52 == 0 || v70 != v68 {
        /* kuna: unstructured goto to label_105da5cc8 */ panic!("kuna: unstructured goto to label_105da5cc8");
      }
      if (v70 != 0 || (v84 == v77)) {
// label_105da6d44:
        v126 = 2;
        v164 = ((v33 as u64) >> 8) as [u8; 7];
        v18 = v33 as u8;
        v166 = ((v92 as u64) >> 8) as [u8; 7];
        v165 = v92 as u8;
        v168 = ((v94 as u64) >> 0x20) as u32;
        v23 = v94 as u32;
        v167 = v93;
        v172 = ((v96 as u64) >> 0x20) as u32;
        v171 = v96 as u32;
        v170 = ((v95 as u64) >> 0x20) as u32;
        v169 = v95 as u32;
        v173 = v97;
        __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v22,&mut v23);
        v117 = *(*a1 as *mut u64);
        v118 = *((*a1 as i64 + 8) as *mut i64);
        v119._0_16_ = a1[1];
        v20 = CONCAT71(v164,v18);
        v11[8] = v165;
        v11._0_8_ = v20;
        v11._9_7_ = v166;
        v114 = (v166 >> 0x30) as u8;
        v113 = SUB167(v11._0_16_,8);
        v116 = (v167 >> 0x38) as u8;
        v115 = v167 as [u8; 7];
        if v100 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v100 * 0x38,8);
        }
        (**((v107 + 0x20) as *mut *mut *const ()))(v110,v108,v109);
        a0[0xc] = v121;
        a0[0xd] = v122;
        a0[0xe] = v35;
        a0[0xf] = v111._0_8_;
        a0[0x10] = v111._8_8_;
        a0[0x11] = v112._0_8_;
        a0[0x12] = v112._8_8_;
        a0[4] = CONCAT17(v114,v113);
        a0[5] = CONCAT17(v116,v115);
        a0[6] = v117;
        a0[7] = v118;
        a0[8] = v119._0_8_;
        a0[9] = v119._8_8_;
        a0[10] = v22;
        a0[0xb] = v120;
        *a0 = v24;
        a0[1] = v98;
        a0[2] = v99;
        a0[3] = v20;
        return;
      }
// label_105da5ef0:
      if v42 < v84 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
        if v40 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
        }
        *v40 = 0;
        v40[2] = 0;
        v40[5] = 0;
        v40[0xb] = 0;
        v40[0xc] = 8;
        v40[0xd] = 0;
        *(&mut v40[0xf] as *mut u8) = 2;
        *(&mut v40[0x18] as *mut u8) = 2;
        *(&mut v40[0x1e] as *mut u8) = 2;
        v40[0x1f] = 0;
        v40[0x20] = 0;
        *(&mut v40[0x21] as *mut u8) = 0;
        *((a0 as i64 + 0x11) as *mut [u8; 16]) = *v61;
        v39 = *(&mut a1[1][8] as *mut i64);
        *(&mut a0[2] as *mut u8) = v5;
        a0[4] = v39;
        a0[5] = v40 as i64;
        *(&mut a0[6] as *mut u8) = 4;
        *a0 = -1;
        a0[1] = v46;
        v39 = v99;
        /* kuna: unstructured goto to label_105da6d3c */ panic!("kuna: unstructured goto to label_105da6d3c");
      }
      v43 = 0;
    }
    else {
      loop {
        v52 = v125;
        v77 = v125;
        if v42 <= v125 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v77,v42,0x109930a28);
        }
        v54 = v27[v125 * 6 + 2];
        v59 = v27[v125 * 6 + 3];
        v69 = v54 as u32; // branch-flip
        if v36[v125 * 0x30] != b'\0' {
          v40 = v27[v125 * 6 + 4] as *mut u64;
          v77 = v40[9];
          if (v40[0xc] as u64) <= 1 {
            v77 = v40[0xc];
          }
          v4 = v40[1];
          if v77 != 0 {
            v4 = 0;
          }
          v3 = v27[v125 * 6];
          v79 = v27[v125 * 6 + 1];
          v68 = (v3 as u32 | (v77 == 0) as u32 & *v40 as u32) as u64;
          v77 = v4 + v79;
          v125 += 1;
          v73 = v54;
          v62 = v59;
        }
        else {
          v40 = v27[v125 * 6 + 4] as *mut u64;
          v77 = v40[9];
          if (v40[0xc] as u64) <= 1 {
            v77 = v40[0xc];
          }
          v4 = v40[1];
          if v77 != 0 {
            v4 = 0;
          }
          v3 = v27[v125 * 6];
          v79 = v27[v125 * 6 + 1];
          v125 += 1;
          v73 = (v69 | (v77 == 0) as u32 & *v40 as u32) as u64;
          v62 = v4 + v59;
          v68 = v3;
          v77 = v79;
        }
        v125 = v52 + 1;
        if v42 <= v125 {
          v124 = 0;
          v125 = 0;
          __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB1k_7storage16StorageAllocatorE7advanceB1k_(&mut v20);
        }
        v42 = v133;
        v14 = v132;
        v84 = v131;
        v70 = v130;
        v78 = v129;
        v17 = v128;
        v63 = v127;
        v52 = v126;
        v89 = v127;
        v126 = v54;
        v127 = v59;
        v128 = v73;
        v129 = v62;
        v130 = v3;
        v131 = v79;
        v132 = v68;
        v133 = v77;
        if v52 != 2 { // branch-flip
          if v17 != v54 { // branch-flip
// label_105da5dd0:
            v85 = v52;
            if ((v52 != v17 || (v17 = v52, (v52 as u32 | (v63 == v78) as u32) & 1 == 0)) || (v70 != v14)) {
              /* kuna: unstructured goto to label_105da5cc8 */ panic!("kuna: unstructured goto to label_105da5cc8");
            }
            if v70 & 1 != 0 {
              /* kuna: unstructured goto to label_105da5cd0 */ panic!("kuna: unstructured goto to label_105da5cd0");
            }
            v70 = v3;
            v63 = v59;
            if v84 != v42 {
              /* kuna: unstructured goto to label_105da5ef0 */ panic!("kuna: unstructured goto to label_105da5ef0");
            }
          }
          else {
            if v78 == v59 {
              v69 = 1;
            }
            if (v69 != 1 || v14 != v3 || ((v3 == 0 && (v42 != v79)))) {
              /* kuna: unstructured goto to label_105da5dd0 */ panic!("kuna: unstructured goto to label_105da5dd0");
            }
            v126 = v52;
            v127 = v63;
            v130 = v70;
            v131 = v84;
            v54 = v52;
            v79 = v84;
          }
        }
        else {
// label_105da5cd0:
          v70 = v3;
          v63 = v59;
        }
        v52 = v54;
        v42 = v124 as u64;
        if !(v125 < v42) {
          break;
        }
      }
      v84 = v79;
      v89 = v63;
      if v52 == v73 {
        /* kuna: unstructured goto to label_105da5ca8 */ panic!("kuna: unstructured goto to label_105da5ca8");
      }
// label_105da5ea4:
      v126 = 2;
      v17 = v73;
      v85 = v52;
      v42 = v77;
      v14 = v68;
      v84 = v79;
      v78 = v62;
// label_105da5cc8:
      v52 = v17;
      if v70 & 1 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
        if v40 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
        }
        v39 = *(a1[1] as *mut i64);
        v67 = *(&mut a1[1][8] as *mut i64);
        *(&mut a0[1] as *mut [u8; 16]) = *a1;
        *v40 = 0;
        v40[2] = 0;
        v40[5] = 0;
        v40[0xb] = 0;
        v40[0xc] = 8;
        v40[0xd] = 0;
        *(&mut v40[0xf] as *mut u8) = 2;
        *(&mut v40[0x18] as *mut u8) = 2;
        *(&mut v40[0x1e] as *mut u8) = 2;
        v40[0x1f] = 0;
        v40[0x20] = 0;
        *(&mut v40[0x21] as *mut u8) = 0;
        a0[3] = v39;
        a0[4] = v67;
        a0[5] = v40 as i64;
        *(&mut a0[6] as *mut u8) = 4;
        *a0 = -1;
        v39 = v99;
// label_105da6d3c:
        v99 = v39;
        if v39 != 0 {
          v40 = (v98 + 0x28) as *mut u64;
          loop {
            if v40[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v40,v40[-1] << 6,8);
            }
            v40 = &mut v40[7];
            v39 -= 1;
            if !(v39 != 0) {
              break;
            }
          }
        }
        if v24 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,v24 * 0x38,8);
        }
        if v100 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v100 * 0x38,8);
        }
        (**((v107 + 0x20) as *mut *mut *const ()))(v110,v108,v109);
        if v35 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v35);
        }
        if v33 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v33 * 0x38,8);
        }
        if v94 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v94,1);
          return;
        }
        return;
      }
      if v14 & 1 == 0 {
        /* kuna: unstructured goto to label_105da5ef0 */ panic!("kuna: unstructured goto to label_105da5ef0");
      }
      v43 = 1;
    }
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE22visible_fragment_spansB7_(&mut v18,a3,v84,v43);
    v4 = CONCAT71(v164,v18);
    if v4 == -1 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
      if v40 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
      }
      *v40 = 0;
      v40[2] = 0;
      v40[5] = 0;
      v40[0xb] = 0;
      v40[0xc] = 8;
      v40[0xd] = 0;
      *(&mut v40[0xf] as *mut u8) = 2;
      *(&mut v40[0x18] as *mut u8) = 2;
      *(&mut v40[0x1e] as *mut u8) = 2;
      v40[0x1f] = 0;
      v40[0x20] = 0;
      *(&mut v40[0x21] as *mut u8) = 0;
      *((a0 as i64 + 0x11) as *mut u32) = *(*v61 as *mut u32);
      *((a0 as i64 + 0x14) as *mut u32) = *((*a1 as i64 + 0xc) as *mut u32);
      *(&mut a0[2] as *mut u8) = v5;
      a0[3] = v51;
      a0[4] = v74;
      a0[5] = v40 as i64;
      a0[6] = 4;
      *a0 = -1;
      a0[1] = v46;
      v39 = v99;
      /* kuna: unstructured goto to label_105da6d3c */ panic!("kuna: unstructured goto to label_105da6d3c");
    }
    v12 = CONCAT71(v166,v165) as *mut u64;
    v30 = 0;
    v134 = 8;
    v135 = 0;
    v34 = 0;
    v136 = 8;
    v137 = 0;
    if v167 != 0 { // branch-flip
      v81 = 0;
      v83 = 0;
      v38 = 0;
      v13 = v167 * 8;
      v53 = v12;
      v82 = v84;
      loop {
        v42 = v53[6];
        if v42 == 2 {
          break;
        }
        v77 = *v53;
        v79 = v53[7];
        v140._0_16_ = *(&mut v53[1] as *mut [u8; 16]);
        v141._0_16_ = *(&mut v53[3] as *mut [u8; 16]);
        v142 = v53[5];
        if v38 {
// label_105da6b1c:
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
          if v40 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
          }
          *v40 = 0;
          v40[2] = 0;
          v40[5] = 0;
          v40[0xb] = 0;
          v40[0xc] = 8;
          v40[0xd] = 0;
          *(&mut v40[0xf] as *mut u8) = 2;
          *(&mut v40[0x18] as *mut u8) = 2;
          *(&mut v40[0x1e] as *mut u8) = 2;
          v40[0x1f] = 0;
          v40[0x20] = 0;
          *(&mut v40[0x21] as *mut u8) = 0;
// label_105da6b8c:
          v69 = v48 as u32 & 0xff;
          v62 = v48 >> 8;
          v64 = v46;
          v68 = v51;
          v88 = v74;
          v66 = 4;
// label_105da6b8c:
          if v4 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 6,8);
          }
          if v69 == 2 {
            /* kuna: unstructured goto to label_105da5bf4 */ panic!("kuna: unstructured goto to label_105da5bf4");
          }
// label_105da6bc8:
          *((a0 as i64 + 0x31) as *mut u32) = v138;
          *((a0 as i64 + 0x34) as *mut u32) = CONCAT31(v139,v138._3_1_);
          a0[2] = v69 as u64 | v62 << 8;
          a0[3] = v68;
          a0[4] = v88;
          a0[5] = v40 as i64;
          *(&mut a0[6] as *mut u8) = v66;
          *a0 = -1;
          a0[1] = v64;
          if v34 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v34 << 5,8);
          }
          v39 = v99;
          if v30 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v134,v30 << 6,8);
            v39 = v99;
          }
          /* kuna: unstructured goto to label_105da6d3c */ panic!("kuna: unstructured goto to label_105da6d3c");
        }
        v38 = v42 != 0;
        if v42 == 0 {
          /* kuna: unstructured goto to label_105da6084 */ panic!("kuna: unstructured goto to label_105da6084");
        }
        v164 = (v77 >> 8) as [u8; 7];
        v18 = v77 as u8;
        v167 = v53[2];
        v166 = (v53[1] >> 8) as [u8; 7];
        v165 = v53[1] as u8;
        v10._0_16_ = *(&mut v53[3] as *mut [u8; 16]);
        v170 = SUB164(v10._0_16_,0xc);
        v169 = SUB164(v10._0_16_,8);
        v168 = SUB164(v10._0_16_,4);
        v23 = SUB164(v10._0_16_,0);
        v172 = (v53[5] >> 0x20) as u32;
        v171 = v53[5] as u32;
        v10._0_16_ = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtB6_7storage16StorageAllocatorEB6_(&mut v18,a4);
        v42 = SUB168(v10._0_16_,8);
        if SUB168(v10._0_16_,0) == 2 {
// label_105da6aa4:
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
          if v40 != core::ptr::null_mut__ {
            *v40 = 0;
            v40[2] = 0;
            v40[5] = 0;
            v40[0xb] = 0;
            v40[0xc] = 8;
            v40[0xd] = 0;
            *(&mut v40[0xf] as *mut u8) = 2;
            *(&mut v40[0x18] as *mut u8) = 2;
            *(&mut v40[0x1e] as *mut u8) = 2;
            v40[0x1f] = 0;
            v40[0x20] = 0;
            *(&mut v40[0x21] as *mut u8) = 0;
            /* kuna: unstructured goto to label_105da6b8c */ panic!("kuna: unstructured goto to label_105da6b8c");
          }
          /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
        }
        v11._0_16_ = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtB6_7storage16StorageAllocatorEB6_(&mut v18,a5);
        v73 = SUB168(v11._0_16_,8);
        if SUB168(v11._0_16_,0) == 2 {
          /* kuna: unstructured goto to label_105da6aa4 */ panic!("kuna: unstructured goto to label_105da6aa4");
        }
        if SUB168(v10._0_16_,0) == 1 {
          if (SUB164(v11._0_16_,0) & (v42 != v73) as u32 != 0 || (v79 = v42 - v77, v42 < v77)) {
            /* kuna: unstructured goto to label_105da6aa4 */ panic!("kuna: unstructured goto to label_105da6aa4");
          }
// label_105da6084:
          v65 = 0;
          if v79 <= !v77 {
            /* kuna: unstructured goto to label_105da6098 */ panic!("kuna: unstructured goto to label_105da6098");
          }
// label_105da5b70:
          __RNCINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB8_7storage16StorageAllocatorB1p_E0B8_(&mut v18,a1);
          v69 = v165 as u32;
          v62 = v166 as u64;
          v64 = CONCAT71(v164,v18);
          v88 = CONCAT44(v168,v23);
          v40 = CONCAT44(v170,v169) as *mut u64;
          v139 = ((v172 as u32) >> 8) as [u8; 3];
          v138._0_3_ = (v171 >> 8) as [u8; 3];
          v138._3_1_ = v172 as u8;
          v68 = v167;
          v66 = v171 as u8;
          /* kuna: unstructured goto to label_105da6b8c */ panic!("kuna: unstructured goto to label_105da6b8c");
        }
        if SUB168(v11._0_16_,0) & 1 != 0 {
          v79 = v73 - v77;
          if v77 <= v73 {
            /* kuna: unstructured goto to label_105da6084 */ panic!("kuna: unstructured goto to label_105da6084");
          }
          /* kuna: unstructured goto to label_105da6aa4 */ panic!("kuna: unstructured goto to label_105da6aa4");
        }
        v65 = 1;
// label_105da6098:
        if v65 != 0 || v79 != 0 {
// label_105da60a4:
          v164 = (v77 >> 8) as [u8; 7];
          v16 = v164;
          v18 = v77 as u8;
          v1 = v18;
          v167 = SUB168(v140._0_16_,8);
          v166 = SUB167(v140._0_16_,1);
          v165 = SUB161(v140._0_16_,0);
          v170 = SUB164(v141._0_16_,0xc);
          v169 = SUB164(v141._0_16_,8);
          v168 = SUB164(v141._0_16_,4);
          v23 = SUB164(v141._0_16_,0);
          v172 = (v142 >> 0x20) as u32;
          v171 = v142 as u32;
          __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19project_source_spanNtNtB6_7storage16StorageAllocatorB1m_EB6_(v26,&mut v18,v65,v79,a4,v21,a4,1);
          v43 = v26._0_8_;
          if v26._0_8_ == 0xffffffffffffffff {
            /* kuna: unstructured goto to label_105da6b1c */ panic!("kuna: unstructured goto to label_105da6b1c");
          }
          v143 = SUB163(v9._0_16_,0xd);
          v29 = v9._9_4_;
          if v26._0_8_ != 2 { // branch-flip
            v86 = v187._0_8_;
            v87 = v187._8_8_;
            v58 = &mut v29;
            v42 = v26._8_8_;
            v73 = v26._0_8_;
          }
          else {
            v167 = SUB168(v140._0_16_,8);
            v166 = SUB167(v140._0_16_,1);
            v165 = SUB161(v140._0_16_,0);
            v170 = SUB164(v141._0_16_,0xc);
            v169 = SUB164(v141._0_16_,8);
            v168 = SUB164(v141._0_16_,4);
            v23 = SUB164(v141._0_16_,0);
            v172 = (v142 >> 0x20) as u32;
            v171 = v142 as u32;
            v18 = v1;
            v164 = v16;
            __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19project_source_spanNtNtB6_7storage16StorageAllocatorB1m_EB6_(v26,&mut v18,v65,v79,a5,v19,a4,a6);
            if v26._0_8_ == 0xffffffffffffffff {
              /* kuna: unstructured goto to label_105da6aa4 */ panic!("kuna: unstructured goto to label_105da6aa4");
            }
            v144 = SUB163(v9._0_16_,0xd);
            v28 = v9._9_4_;
            if v26._0_8_ == 2 {
              /* kuna: unstructured goto to label_105da6aa4 */ panic!("kuna: unstructured goto to label_105da6aa4");
            }
            v86 = v187._0_8_;
            v87 = v187._8_8_;
            v58 = &mut v28;
            v42 = v26._8_8_;
            v73 = v26._0_8_;
          }
          v59 = (*v58 as u64) << 8 | (*(&mut v58[1] as *mut [u8; 3]) as u64) << 0x28;
          v54 = v59 | v9[8];
          v68 = v54 + v42;
          v70 = 2;
          if !CARRY8(v54,v42) {
            v70 = 0;
          }
          v62 = v47;
          v69 = v44;
          if v73 == 0 {
            if !CARRY8(v54,v42) {
              /* kuna: unstructured goto to label_105da629c */ panic!("kuna: unstructured goto to label_105da629c");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
            if v40 != core::ptr::null_mut__ {
// label_105da6240:
              *v40 = 0;
              v40[2] = 0;
              v40[5] = 0;
              v40[0xb] = 0;
              v40[0xc] = 8;
              v40[0xd] = 0;
              *(&mut v40[0xf] as *mut u8) = 2;
              *(&mut v40[0x18] as *mut u8) = 2;
              *(&mut v40[0x1e] as *mut u8) = 2;
              v40[0x1f] = 0;
              v40[0x20] = 0;
              *(&mut v40[0x21] as *mut u8) = 0;
              if v86 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v86 << 6,8);
              }
              v66 = 4;
              v88 = v74;
              v68 = v51;
              v64 = v46;
              /* kuna: unstructured goto to label_105da6998 */ panic!("kuna: unstructured goto to label_105da6998");
            }
            /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
          }
          v70 = 1;
// label_105da629c:
          if v43 != 2 { // branch-flip
            if (v85 != 0 || (v54 < v89)) {
// label_105da66f4:
              if v9._0_8_ != 0 {
                v64 = v9._0_8_ << 6;
                v58 = (v87 + 0x28) as *mut u32;
                v68 = v54;
                loop {
                  v70 = *(&mut v58[2] as *mut u64);
                  if v70 == 2 {
                    break;
                  }
                  v59 = *(&mut v58[4] as *mut u64);
                  v10._0_16_ = *(&mut v58[-10] as *mut [u8; 16]);
                  v11._0_16_ = *(&mut v58[-6] as *mut [u8; 16]);
                  v170 = ((*(&mut v58[-2] as *mut u64) as u64) >> 0x20) as u32;
                  v169 = *(&mut v58[-2] as *mut u64) as u32;
                  v168 = SUB164(v11._0_16_,0xc);
                  v23 = SUB164(v11._0_16_,8);
                  v167 = SUB168(v11._0_16_,0);
                  v166 = SUB167(v10._0_16_,9);
                  v165 = SUB161(v10._0_16_,8);
                  v164 = SUB167(v10._0_16_,1);
                  v18 = SUB161(v10._0_16_,0);
                  v171 = *v58;
                  v172._1_3_ = (v58[1] >> 8) as [u8; 3];
                  v172._0_1_ = ((*((v58 as i64 + 1) as *mut u32) as u32) >> 0x18) as u8;
                  if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v30,&mut v18,v70,v59) & 1 != 0 {
                    /* kuna: unstructured goto to label_105da68f8 */ panic!("kuna: unstructured goto to label_105da68f8");
                  }
                  if (v70 & 1 == 0 && (v37 = CARRY8(v59,v68), v68 = v59 + v68, v37)) {
                    /* kuna: unstructured goto to label_105da678c */ panic!("kuna: unstructured goto to label_105da678c");
                  }
                  v58 = &mut v58[0x10];
                  v64 -= 0x40;
                  if !(v64 != 0) {
                    break;
                  }
                }
              }
              /* kuna: unstructured goto to label_105da67f8 */ panic!("kuna: unstructured goto to label_105da67f8");
            }
            if v70 != v52 { // branch-flip
              v1 = v70 as u8 - v52 as u8;
// label_105da66f0:
              if 0x1 <= v1 {
                /* kuna: unstructured goto to label_105da66f4 */ panic!("kuna: unstructured goto to label_105da66f4");
              }
            }
            else if v52 == 0 {
              v1 = v78 < v68;
              if v68 < v78 {
                v1 = 0xff;
              }
              /* kuna: unstructured goto to label_105da66f0 */ panic!("kuna: unstructured goto to label_105da66f0");
            }
            v164 = 0;
            v18 = b'\0';
            v166 = (v89 >> 8) as [u8; 7];
            v165 = v89 as u8;
            v167 = 0;
            v168 = (v59 >> 0x20) as u32;
            v23 = v54 as u32;
            v25 = v30;
            v184 = v134;
            v185 = v135;
            v30 = 0;
            v134 = 8;
            v135 = 0;
            v26._8_8_ = v136;
            v26._0_8_ = v34;
            v187._0_8_ = v137;
            v34 = 0;
            v136 = 8;
            v137 = 0;
            __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtB7_7storage16StorageAllocatorE11push_spliceB1l_EB7_(&mut v24,&mut v18,v81,v84,&mut v25,v26,a4,a5);
            v54 = v42 + v82;
            v85 = v70;
            v89 = v68;
            if (v73 == 0 && v83 == 0 && (CARRY8(v42,v82))) {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v40 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105da6240 */ panic!("kuna: unstructured goto to label_105da6240");
              }
              /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
            }
            v81 = 2;
            if v82 <= v54 {
              v81 = 0;
            }
            if v73 != 0 || v83 != 0 {
              v81 = 1;
            }
            v84 = v54;
            v83 = v81;
            if v86 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v86 << 6,8);
            }
          }
          else {
            if v9._0_8_ != 0 {
              v64 = v9._0_8_ << 6;
              v75 = (v87 + 0x28) as *mut u8;
              v68 = v54;
              loop {
                v70 = *(&mut v75[8] as *mut u64);
                if v70 == 2 {
                  break;
                }
                v49 = &mut v75[-0x28] as *mut [u8; 16];
                v8 = *v75;
                v59 = *(&mut v75[0x10] as *mut u64);
                v149._0_16_ = *v49;
                v150 = *(&mut v75[-0x18] as *mut u64);
                v151 = *(&mut v75[-0x10] as *mut u64);
                v152 = *(&mut v75[-8] as *mut u64);
                v147 = *(&mut v75[1] as *mut u32);
                v148 = ((*(&mut v75[4] as *mut u32) as u32) >> 8) as [u8; 3];
                if a6 & 1 == 0 {
                  if v8 & 1 != 0 {
                    v32 = *(*v49 as *mut u64);
                    v153 = *(&mut v75[-0x20] as *mut u64);
                    v154 = *(*(&mut v75[-0x18] as *mut [u8; 16]) as *mut u64);
                    v155 = *(&mut v75[-0x10] as *mut u64);
                    v156 = *(&mut v75[-8] as *mut u64);
                    v158._1_3_ = ((*(&mut v75[4] as *mut u32) as u32) >> 8) as [u8; 3];
                    v158._0_1_ = ((*(&mut v75[1] as *mut u32) as u32) >> 0x18) as u8;
                    v157._1_3_ = *(&mut v75[1] as *mut u32) as [u8; 3];
                    v157 = CONCAT31(v157._1_3_,1);
                    v159 = *((a4 as i64 + 0x311) as *mut i64);
                    v160 = *((a4 as i64 + 0x319) as *mut i64);
                    v161 = *((a4 as i64 + 0x321) as *mut i32);
                    v162._0_16_ = *((a5 as i64 + 0x311) as *mut [u8; 16]);
                    v163 = *((a5 as i64 + 0x321) as *mut i32);
                    if v6 & 1 != 0 { // branch-flip
                      if v7 & 1 != 0 {
                        if (v159 == v162._0_8_ && v160 == v162._8_8_) && v161 == v163 {
                          /* kuna: unstructured goto to label_105da631c */ panic!("kuna: unstructured goto to label_105da631c");
                        }
                      }
                    }
                    else if v7 & 1 == 0 {
                      if v71 != 0 && v67 != 0 {
                        v10._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
                        v42 = SUB168(v10._0_16_,8);
                        v77 = SUB168(v10._0_16_,0);
                        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v77,v42,0x109930a28);
                      }
                      v23 = 0;
                      v167 = v80;
                      v164 = 0;
                      v166 = ((v39 as u64) >> 8) as [u8; 7];
                      v165 = v39 as u8;
                      v9._8_4_ = v157;
                      v9._0_8_ = v156;
                      v9._12_4_ = v158;
                      v18 = v55;
                      v26._0_16_ = *v49;
                      v187._0_16_ = *(&mut v75[-0x18] as *mut [u8; 16]);
                      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE29seek_to_fragment_at_or_beforeB7_(&mut v25,a4 as i64 + 0x118,&mut v18,v26);
                      if (v186 != 0x2 && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(v31,&mut v18,&mut v32), v31[0] != 2)) {
                        /* kuna: unstructured goto to label_105da631c */ panic!("kuna: unstructured goto to label_105da631c");
                      }
                    }
                  }
                  v15 = v97;
                  if v70 & 1 != 0 {
                    /* kuna: unstructured goto to label_105da68f8 */ panic!("kuna: unstructured goto to label_105da68f8");
                  }
                  v166 = SUB167(v149._0_16_,9);
                  v165 = SUB161(v149._0_16_,8);
                  v164 = SUB167(v149._0_16_,1);
                  v18 = SUB161(v149._0_16_,0);
                  v168 = ((v151 as u64) >> 0x20) as u32;
                  v23 = v151 as u32;
                  v167 = v150;
                  v170 = ((v152 as u64) >> 0x20) as u32;
                  v169 = v152 as u32;
                  v171._1_3_ = v147 as [u8; 3];
                  v171 = CONCAT31(v171._1_3_,v8);
                  v172 = CONCAT31(v148,v147._3_1_);
                  v41 = __RINvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB6_15CapturedContent14capture_sourceNtNtB8_7storage16StorageAllocatorEB8_(&mut v33,a5,&mut v18,v59,v68);
                  if v41 != 0 { // branch-flip
                    v164 = (v41 >> 8) as [u8; 7];
                    v18 = v41 as u8;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                    if v40 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
                    }
                    *v40 = 0;
                    v40[2] = 0;
                    v40[5] = 0;
                    v40[0xb] = 0;
                    v40[0xc] = 8;
                    v40[0xd] = 0;
                    *(&mut v40[0xf] as *mut u8) = 2;
                    *(&mut v40[0x18] as *mut u8) = 2;
                    *(&mut v40[0x1e] as *mut u8) = 2;
                    v40[0x1f] = 0;
                    v40[0x20] = 0;
                    *(&mut v40[0x21] as *mut u8) = 0;
                    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v18);
                  }
                  else {
                    v10._0_16_ = *a1;
                    v11._0_16_ = a1[1];
                    v167 = SUB168(v10._0_16_,8);
                    v166 = SUB167(v10._0_16_,1);
                    v165 = SUB161(v10._0_16_,0);
                    v170 = SUB164(v11._0_16_,0xc);
                    v169 = SUB164(v11._0_16_,8);
                    v168 = SUB164(v11._0_16_,4);
                    v23 = SUB164(v11._0_16_,0);
                    v171 &= 0xffffff00;
                    v164 = ((v15 as u64) >> 8) as [u8; 7];
                    v18 = v15 as u8;
                    if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v30,&mut v18,0,v59) == 0 {
                      /* kuna: unstructured goto to label_105da62bc */ panic!("kuna: unstructured goto to label_105da62bc");
                    }
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                    if v40 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
                    }
                    *v40 = 0;
                    v40[2] = 0;
                    v40[5] = 0;
                    v40[0xb] = 0;
                    v40[0xc] = 8;
                    v40[0xd] = 0;
                    *(&mut v40[0xf] as *mut u8) = 2;
                    *(&mut v40[0x18] as *mut u8) = 2;
                    *(&mut v40[0x1e] as *mut u8) = 2;
                    v40[0x1f] = 0;
                    v40[0x20] = 0;
                    *(&mut v40[0x21] as *mut u8) = 0;
                  }
                  v64 = v46;
                  v68 = v51;
                  v88 = v74;
                  v66 = 4;
                  /* kuna: unstructured goto to label_105da6a90 */ panic!("kuna: unstructured goto to label_105da6a90");
                }
// label_105da631c:
                v166 = SUB167(v149._0_16_,9);
                v165 = SUB161(v149._0_16_,8);
                v164 = SUB167(v149._0_16_,1);
                v18 = SUB161(v149._0_16_,0);
                v168 = ((v151 as u64) >> 0x20) as u32;
                v23 = v151 as u32;
                v167 = v150;
                v170 = ((v152 as u64) >> 0x20) as u32;
                v169 = v152 as u32;
                v171._1_3_ = v147 as [u8; 3];
                v171 = CONCAT31(v171._1_3_,v8);
                v172 = CONCAT31(v148,v147._3_1_);
                if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v30,&mut v18,v70,v59) & 1 != 0 {
                  /* kuna: unstructured goto to label_105da68f8 */ panic!("kuna: unstructured goto to label_105da68f8");
                }
                if v70 & 1 == 0 {
// label_105da62bc:
                  v37 = CARRY8(v59,v68);
                  v68 = v59 + v68;
                  if v37 {
                    /* kuna: unstructured goto to label_105da678c */ panic!("kuna: unstructured goto to label_105da678c");
                  }
                }
                v75 = &mut v75[0x40];
                v64 -= 0x40;
                if !(v64 != 0) {
                  break;
                }
              }
            }
// label_105da67f8:
            if v86 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v86 << 6,8);
            }
            v64 = v137;
            if v137 == v34 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v34);
            }
            v2 = (v136 + v64 * 0x20) as *mut u64;
            *v2 = v73;
            v2[1] = v42;
            v2[2] = v54;
            *(&mut v2[3] as *mut bool) = v43 == 2;
            v137 = v64 + 1;
            if (!(v73 != 0 || v83 != 0) && (CARRY8(v42,v82))) {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v40 != core::ptr::null_mut__ {
                *v40 = 0;
                v40[2] = 0;
                v40[5] = 0;
                v40[0xb] = 0;
                v40[0xc] = 8;
                v40[0xd] = 0;
                *(&mut v40[0xf] as *mut u8) = 2;
                *(&mut v40[0x18] as *mut u8) = 2;
                *(&mut v40[0x1e] as *mut u8) = 2;
                v66 = 4;
                v40[0x1f] = 0;
                v40[0x20] = 0;
                *(&mut v40[0x21] as *mut u8) = 0;
                v88 = v74;
                v68 = v51;
                v64 = v46;
                /* kuna: unstructured goto to label_105da6998 */ panic!("kuna: unstructured goto to label_105da6998");
              }
              /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
            }
            v64 = 2;
            if v82 <= v42 + v82 {
              v64 = 0;
            }
            v37 = v83 != 0;
            v83 = v64;
            if v73 != 0 || v37 {
              v83 = 1;
            }
          }
          v82 = v42 + v82;
          if v73 & 1 == 0 {
            /* kuna: unstructured goto to label_105da69a8 */ panic!("kuna: unstructured goto to label_105da69a8");
          }
          /* kuna: unstructured goto to label_105da5fa0 */ panic!("kuna: unstructured goto to label_105da5fa0");
        }
// label_105da5fa0:
        v53 = &mut v53[8];
        if !(v53 != &mut v12[v13]) {
          break;
        }
      }
    }
    else {
      v81 = 0;
    }
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 6,8);
    }
// label_105da5bf4:
    v164 = (v85 >> 8) as [u8; 7];
    v18 = v85 as u8;
    v166 = (v89 >> 8) as [u8; 7];
    v165 = v89 as u8;
    v168 = (v78 >> 0x20) as u32;
    v23 = v78 as u32;
    v25 = v30;
    v184 = v134;
    v185 = v135;
    v26._8_8_ = v136;
    v26._0_8_ = v34;
    v187._0_8_ = v137;
    v167 = v52;
    __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtB7_7storage16StorageAllocatorE11push_spliceB1l_EB7_(&mut v24,&mut v18,v81,v84,&mut v25,v26,a4,a5);
  }
// label_105da68f8:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
  if v40 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105da6fac */ panic!("kuna: unstructured goto to label_105da6fac");
  }
  *v40 = 0;
  v40[2] = 0;
  v40[5] = 0;
  v40[0xb] = 0;
  v40[0xc] = 8;
  v40[0xd] = 0;
  *(&mut v40[0xf] as *mut u8) = 2;
  *(&mut v40[0x18] as *mut u8) = 2;
  *(&mut v40[0x1e] as *mut u8) = 2;
  v40[0x1f] = 0;
  v40[0x20] = 0;
  *(&mut v40[0x21] as *mut u8) = 0;
  v64 = v46;
  v68 = v51;
  v88 = v74;
  v66 = 4;
// label_105da6a90:
  if v86 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v86 << 6,8);
  }
// label_105da6998:
  if v69 != 2 {
    v139 = v146;
    v138 = v145;
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 6,8);
    }
    /* kuna: unstructured goto to label_105da6bc8 */ panic!("kuna: unstructured goto to label_105da6bc8");
  }
  if v73 & 1 != 0 {
    /* kuna: unstructured goto to label_105da5fa0 */ panic!("kuna: unstructured goto to label_105da5fa0");
  }
// label_105da69a8:
  v37 = CARRY8(v42,v77);
  v77 = v42 + v77;
  if v37 {
    /* kuna: unstructured goto to label_105da5b70 */ panic!("kuna: unstructured goto to label_105da5b70");
  }
  v79 -= v42;
  if v65 == 0 && v79 == 0 {
    /* kuna: unstructured goto to label_105da5fa0 */ panic!("kuna: unstructured goto to label_105da5fa0");
  }
  /* kuna: unstructured goto to label_105da60a4 */ panic!("kuna: unstructured goto to label_105da60a4");
// label_105da678c:
  __RNCINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB8_7storage16StorageAllocatorB1p_E0B8_(&mut v18,a1);
  v69 = v165 as u32;
  v62 = v166 as u64;
  v64 = CONCAT71(v164,v18);
  v88 = CONCAT44(v168,v23);
  v40 = CONCAT44(v170,v169) as *mut u64;
  v146 = ((v172 as u32) >> 8) as [u8; 3];
  v145._0_3_ = (v171 >> 8) as [u8; 3];
  v145._3_1_ = v172 as u8;
  v68 = v167;
  v66 = v171 as u8;
  /* kuna: unstructured goto to label_105da6a90 */ panic!("kuna: unstructured goto to label_105da6a90");
}
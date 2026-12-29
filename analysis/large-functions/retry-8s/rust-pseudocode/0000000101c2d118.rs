// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101c2d118; symbol: __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE10reallocateNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE10reallocateNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: *mut i64; // x12 | x13 | x8
  let mut v2: *mut i64; // x13
  let mut v3: *mut u32; // x8 | x9
  let mut v4: u32; // w10 | w9
  let mut v5: u8; // w13 | w14 | w22
  let mut v6: u8; // w12 | w13
  let mut v7: u8; // w23
  let mut v8: u8; // w13 | w14 | w21 | w22 | w25 | w27 | w28
  let mut v9: [u8; 16]; // q0 | stack - 0x12d1 | stack - 0x12d8 | stack - 0x12dc | stack - 0x12e0 | stack - 0x4010 | x1:x0
  let mut v10: *mut u64; // stack - 0x4008 | stack - 0x4010 | x20 | x21 | x25
  let mut v11: *mut u64; // stack - 0x4010 | x20
  let mut v12: u64; // stack - 0x50a8 | stack - 0x50d0 | x0 | x9
  let mut v13: u64; // stack - 0x12d1 | stack - 0x12d8 | stack - 0x2df1 | stack - 0x2df8
  let mut v14: u64; // d0 | stack - 0x4f70 | x1 | x8
  let mut v15: u64; // stack - 0x12d1 | stack - 0x12d8 | stack - 0x2df1 | stack - 0x2df8
  let mut v16: [u64; 477]; // stack - 0x2dd8
  let mut v17: *mut u64; // d0 | stack - 0x4fb0 | x8
  let mut v18: u32; // stack - 0x12e0 | stack - 0x4010 | w10 | w9
  let mut v19: u64; // d0 | stack - 0x2e00
  let mut v20: u32; // stack - 0x12e0 | w10 | w14 | w19 | w8 | w9
  let mut v21: u64; // d0 | stack - 0x4f20
  let mut v22: i64; // d0 | d1 | stack - 0x4f80 | x8
  let mut v23: u64; // stack - 0x12d1 | stack - 0x12d8 | stack - 0x4001 | stack - 0x4008
  let mut v24: i64; // stack - 0x4f28 | x1 | x8
  let mut v25: *mut u64; // stack - 0x4f50 | x8
  let mut v26: [u8; 8]; // q0 | q1 | stack - 0x12c8 | stack - 0x3ff8
  let mut v27: [u8; 8]; // stack - 0x12b8
  let mut v28: u64; // stack - 0x12c0 | x8
  let mut v29: [u8; 8]; // stack - 0x12b0
  let mut v30: u64; // stack - 0x12a7
  let mut v31: [u8; 8]; // stack - 0x129f
  let mut v32: [u8; 8]; // stack - 0x1297
  let mut v33: [u8; 7]; // stack - 0x128f
  let mut v34: [u8; 8]; // stack - 0x1260
  let mut v35: [u8; 8]; // stack - 0x1258
  let mut v36: [u8; 7]; // stack - 0x12d0
  let mut v37: u8; // stack - 0x12a8
  let mut v38: [u8; 8]; // stack - 0x1288
  let mut v39: [u8; 8]; // stack - 0x1280
  let mut v40: [u8; 8]; // stack - 0x1278
  let mut v41: [u8; 8]; // stack - 0x1270
  let mut v42: [u8; 8]; // stack - 0x1268
  let mut v43: [u8; 4480]; // stack - 0x1250
  let mut v44: i64; // stack - 0x4f38 | x8
  let mut v45: u64; // d0 | d1 | stack - 0x3ff9 | stack - 0x80 | x1 | x8
  let mut v46: *mut u64; // d0 | stack - 0x4fb0 | stack - 0xb0 | x8
  let mut v47: i64; // d0 | stack - 0x4009 | stack - 0x90 | x8
  let mut v48: [i64; 192]; // stack - 0x1ee8
  let mut v49: [i64; 192]; // stack - 0x18e0
  let mut v50: [i32; 2]; // stack - 0x1ef0 | w9
  let mut v51: [i32; 2]; // stack - 0x18e8 | w8
  let mut v52: u64; // d1 | stack - 0x12e0 | x0
  let mut v53: *mut u64; // stack - 0x4008 | stack - 0x4010 | stack - 0x4f48 | stack - 0x4fa8 | stack - 0x4fe8 | stack - 0x5010 | stack - 0xa8 | x0 | x11 | x12 | x19 | x20 | x23 | x25 | x8
  let mut v54: *mut u64; // stack - 0x3ff8 | stack - 0x4008 | stack - 0x4010 | stack - 0x4f40 | stack - 0x4fa0 | stack - 0xa0 | x0 | x1 | x11 | x15 | x21 | x23 | x24 | x27 | x8 | x9
  let mut v55: *mut u64; // stack - 0x12e0 | stack - 0x4010 | stack - 0x4f40 | stack - 0x4fa0 | stack - 0x4fc8 | stack - 0x4fd0 | stack - 0xa0 | x0 | x10 | x11 | x12 | x13 | x16 | x20 | x21 | x22 | x23 | x24 | x26 | x8 | x9
  let mut v56: u64; // q0 | stack - 0x5070 | stack - 0x5088 | x0 | x14 | x20 | x21 | x27
  let mut v57: *mut u64; // stack - 0x4fc8 | stack - 0x4fd8 | stack - 0x5080 | x0 | x11 | x13 | x15 | x16 | x20 | x22 | x24 | x8
  let mut v58: *mut u8; // x0 | x10 | x13 | x14 | x8
  let mut v59: *mut u64; // stack - 0x4008 | stack - 0x4010 | stack - 0x4fa8 | x0 | x12 | x19 | x20 | x21 | x23 | x25 | x28 | x8
  let mut v60: u32; // stack - 0x12e0 | stack - 0x2e00 | w10 | w14 | w19 | w8 | w9
  let mut v61: *mut [u8; 16]; // x9
  let mut v62: *mut [u8; 16]; // x9
  let mut v63: *mut i64; // x10 | x11 | x12 | x13 | x14 | x24 | x28 | x9
  let mut v64: *mut i64; // x10 | x11 | x12 | x13 | x21 | x25 | x28 | x9
  let mut v65: u64; // q0 | x10 | x11 | x14 | x17 | x9
  let mut v66: u64; // x10
  let mut v67: u64; // x10
  let mut v68: u64; // x10
  let mut v69: u64; // x10
  let mut v70: u64; // x10
  let mut v71: u64; // x10
  let mut v72: u64; // x10
  let mut v73: u64; // x10
  let mut v74: u64; // x11
  let mut v75: u64; // x11
  let mut v76: u64; // x11
  let mut v77: u64; // x11
  let mut v78: u64; // x11
  let mut v79: u64; // x11
  let mut v80: u64; // x11
  let mut v81: u64; // x11
  let mut v82: u64; // stack - 0x12d8 | stack - 0x4f70 | stack - 0x5030 | stack - 0x80 | x0 | x1 | x10 | x11 | x12 | x13 | x14 | x16 | x19 | x20 | x22 | x8 | x9
  let mut v83: *mut [u8; 16]; // x12
  let mut v84: *mut [u8; 16]; // x12
  let mut v85: u64; // d1 | x14
  let mut v86: i64; // x14
  let mut v87: u64; // x14
  let mut v88: u64; // x14
  let mut v89: u64; // x14
  let mut v90: u64; // x14
  let mut v91: u64; // x14
  let mut v92: u64; // x14
  let mut v93: u64; // x14
  let mut v94: u64; // x14
  let mut v95: u64; // x14
  let mut v96: u64; // x14
  let mut v97: u64; // x14
  let mut v98: *mut u64; // x16
  let mut v99: i64; // x16
  let mut v100: u64; // x16
  let mut v101: u64; // x16
  let mut v102: u64; // x16
  let mut v103: u64; // x16
  let mut v104: u64; // x16
  let mut v105: i64; // q0 | stack - 0x12d8 | stack - 0x4f28 | tmp_ldxn | x0 | x1 | x13 | x14 | x16 | x19 | x20 | x23 | x26 | x28 | x8
  let mut v106: *mut i64; // stack - 0x4fc0 | x0 | x19 | x20 | x28 | x8 | x9
  let mut v107: u64; // q0 | stack - 0x4f70 | stack - 0x80 | x10 | x11 | x13 | x17 | x19 | x21 | x8 | x9
  let mut v108: *mut u64; // stack - 0x4008 | stack - 0x4010 | stack - 0x4f40 | stack - 0x4fa0 | stack - 0x4fc8 | stack - 0x4fd0 | stack - 0x4fd8 | stack - 0x5080 | stack - 0xa0 | x0 | x10 | x11 | x12 | x19 | x20 | x22 | x23 | x24 | x26 | x8
  let mut v109: u64; // x0 | x21 | x23
  let mut v110: u64; // stack - 0x50b0 | x0 | x21
  let mut v111: *mut u64; // stack - 0x4008 | stack - 0x4fc8 | stack - 0x4ff8 | x0 | x20 | x22
  let mut v112: *mut u64; // stack - 0x4008 | stack - 0x4010 | stack - 0x4fb8 | x0 | x20 | x21 | x23 | x24 | x26
  let mut v113: u64; // x0 | x23
  let mut v114: *mut u64; // stack - 0x4fc8 | x0 | x11 | x12 | x24 | x25 | x26 | x8
  let mut v115: u64; // x24
  let mut v116: *mut i64; // stack - 0x4fc0 | x0 | x11 | x21 | x25 | x8
  let mut v117: *mut u64; // x0 | x11 | x12 | x19 | x22 | x24 | x26
  let mut v118: *mut u64; // stack - 0x4fd8 | x0 | x27 | x8
  let mut v119: *mut u8; // x0 | x28 | x8 | x9
  let mut v120: u64; // q0 | q1
  let mut v121: u64; // d1 | d2
  let mut v122: u64; // q1 | q2
  let mut v123: i64; // q1
  let mut v124: u64; // d2 | d3
  let mut v125: u64; // q2 | q3
  let mut v126: u64; // d3
  let mut v127: u64; // q3
  let mut v128: u64; // stack - 0x50d8 | x8
  let mut v129: u64; // stack - 0x50d0 | x0
  let mut v130: u64; // stack - 0x50c8 | x8
  let mut v131: u64; // stack - 0x50c0 | x8
  let mut v132: u64; // stack - 0x50b8 | x0 | x9
  let mut v133: u64; // stack - 0x50b0 | x0 | x9
  let mut v134: u64; // stack - 0x50a8 | x0 | x8
  let mut v135: u64; // stack - 0x50a0 | x0 | x8
  let mut v136: u64; // stack - 0x5098 | x11
  let mut v137: u64; // stack - 0x5090 | x0 | x10
  let mut v138: u64; // stack - 0x5088 | x0 | x21
  let mut v139: *mut u64; // stack - 0x5080 | x0 | x20 | x22
  let mut v140: u64; // stack - 0x5078 | x8
  let mut v141: u64; // stack - 0x5070 | x0 | x8
  let mut v142: u64; // stack - 0x5068 | x8
  let mut v143: u64; // stack - 0x5060 | x0 | x8
  let mut v144: u64; // stack - 0x5058 | x8
  let mut v145: u64; // stack - 0x5050 | x0 | x8
  let mut v146: u64; // stack - 0x5048 | x8
  let mut v147: u64; // stack - 0x5040 | x0 | x8
  let mut v148: *mut u64; // stack - 0x5038 | x0 | x8
  let mut v149: u64; // stack - 0x5030 | x0 | x8
  let mut v150: *mut u64; // stack - 0x5028 | x0 | x19 | x8 | x9
  let mut v151: *mut u64; // stack - 0x5020 | x0 | x8
  let mut v152: u64; // stack - 0x5018 | x0 | x8 | x9
  let mut v153: *mut u64; // stack - 0x5010 | x0 | x8
  let mut v154: *mut u64; // stack - 0x5008 | x0 | x19 | x8
  let mut v155: u64; // stack - 0x5000 | x0 | x19 | x8 | x9
  let mut v156: *mut u64; // stack - 0x4ff8 | x0 | x22 | x8
  let mut v157: u64; // stack - 0x4ff0 | x0 | x8
  let mut v158: *mut u64; // stack - 0x4fe8 | x0 | x19 | x8
  let mut v159: *mut u64; // stack - 0x4fd8 | x0 | x12 | x16 | x19 | x27 | x8
  let mut v160: *mut u64; // stack - 0x4fd0 | x0 | x12 | x19 | x20 | x8 | x9
  let mut v161: *mut u64; // stack - 0x12e0 | stack - 0x4fc8 | x0 | x10 | x12 | x22 | x24 | x8 | x9
  let mut v162: *mut i64; // stack - 0x4fc0 | x0 | x25 | x8
  let mut v163: *mut u64; // stack - 0x12e0 | stack - 0x4fb8 | x0 | x19 | x22 | x23 | x8 | x9
  let mut v164: *mut u64; // q0 | stack - 0x4fa8 | x0 | x19 | x8
  let mut v165: *mut u64; // d0 | d1 | stack - 0x3ff8 | stack - 0x4fa0 | x0 | x1 | x20 | x8
  let mut v166: u64; // q0 | q1 | stack - 0x4f98
  let mut v167: u64; // stack - 0x4f90 | x8
  let mut v168: *mut u64; // q0 | q1 | stack - 0x12d0 | stack - 0x4f78 | x0 | x8 | x9
  let mut v169: u64; // q0 | stack - 0x4f68
  let mut v170: u64; // stack - 0x4f60 | x8
  let mut v171: *mut u64; // stack - 0x4f48 | x0 | x19 | x8
  let mut v172: *mut u64; // stack - 0x3ff8 | stack - 0x4f40 | x0 | x1 | x20 | x8
  let mut v173: *mut u64; // stack - 0x12d0 | stack - 0x4f30 | x0 | x8 | x9
  let mut v174: [u8; 7]; // stack - 0x4008 | stack - 0x4f18
  let mut v175: u8; // stack - 0x4001 | stack - 0x4f11
  let mut v176: [u8; 7]; // stack - 0x4000 | stack - 0x4f10
  let mut v177: u8; // stack - 0x3ff9 | stack - 0x4f09
  let mut v178: [u8; 7]; // stack - 0x3ff8 | stack - 0x4f08
  let mut v179: u8; // stack - 0x3ff1 | stack - 0x4f01
  let mut v180: [u8; 7]; // stack - 0x3ff0 | stack - 0x4f00
  let mut v181: u32; // stack - 0x12dc | stack - 0x400c
  let mut v182: [u8; 7]; // stack - 0x12d0 | stack - 0x2df0
  let mut v183: u8; // stack - 0x12c9 | stack - 0x2de9
  let mut v184: u64; // stack - 0x2de8
  let mut v185: u32; // stack - 0x12dc
  let mut v186: u8; // stack - 0x12c9
  let mut v187: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x4f80 | stack - 0xd0
  let mut v188: [u8; 16]; // d0 | q0 | q1 | stack - 0x4f68 | stack - 0x4f70 | stack - 0xc0
  let mut v189: *mut u64; // q0 | stack - 0x4fa8 | stack - 0xa8 | x0 | x19 | x8
  let mut v190: *mut u64; // d0 | d1 | stack - 0x3ff8 | stack - 0x4fa0 | stack - 0xa0 | x0 | x1 | x20 | x8
  let mut v191: u64; // q0 | q1 | stack - 0x4f98 | stack - 0x98
  let mut v192: *mut u64; // q0 | stack - 0x12d0 | stack - 0x4001 | stack - 0x88 | x0 | x8 | x9
  let mut v193: u64; // q0 | q1 | stack - 0x3ff1 | stack - 0x4f01 | stack - 0x78 | x8
  let mut v194: [u8; 7]; // stack - 0x12d0 | stack - 0x4000
  let mut v195: [u8; 8]; // stack - 0x12c9 | stack - 0x3ff8 | stack - 0x3ff9 | stack - 0x3fff
  let mut v196: [u8; 7]; // stack - 0x3ff1 | stack - 0x3ff7 | stack - 0x4f01
  let mut v197: u64; // stack - 0x3fe9 | stack - 0x3ff0 | stack - 0x4f00
  
  v143 = 0;
  v162 = (*dat_1099fcd10)() as *mut i64;
  v105 = *v162;
  v108 = a1;
  v110 = v133;
  v12 = v134;
  v55 = v161;
  if v105 == 0 {
    /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
  }
  v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,a1);
  if v52 != 0 {
    /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
  }
  v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(a1,v105);
  v106 = *((SUB168(v9._0_16_,0) + 0x10) as *mut *mut i64);
  if v106 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
  }
  *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
  if *v106 == 1 {
    v4 = *(&mut v106[2] as *mut u32);
    v60 = v4;
    if 0x20 <= v4 {
      v60 = 0x20;
    }
    if v4 != 0 { // branch-flip
      v61 = &mut v13 as *mut [u8; 16];
      v82 = (v60 << 4) as u64 - 0x10;
      if 0x70 <= v82 { // branch-flip
        v82 = (v82 >> 4) + 1;
        v65 = v82 & 0x1ffffffffffffff8;
        v61 = &mut v61[v65];
        v83 = &mut v106[v65 * 2 + 3] as *mut [u8; 16];
        v55 = &mut v106[5] as *mut u64;
        v107 = v82 & 0x1ffffffffffffff8;
        v54 = v16;
        loop {
          v85 = *v55;
          v120 = v55[1];
          v121 = v55[2];
          v122 = v55[3];
          v124 = v55[4];
          v125 = v55[5];
          *(&mut v54[-4] as *mut [u8; 16]) = *(&mut v55[-2] as *mut [u8; 16]);
          v54[-2] = v85;
          v54[-1] = v120;
          v57 = &mut v54[8];
          *v54 = v121;
          v54[1] = v122;
          v54[2] = v124;
          v54[3] = v125;
          v55 = &mut v55[8];
          v107 -= 4;
          v54 = v57;
          if !(v107 != 0) {
            break;
          }
        }
        if v82 == v65 {
          /* kuna: unstructured goto to label_101c2de84 */ panic!("kuna: unstructured goto to label_101c2de84");
        }
      }
      else {
        v83 = &mut v106[3] as *mut [u8; 16];
      }
      loop {
        v84 = &mut v83[1];
        v62 = &mut v61[1];
        *v61 = *v83;
        v61 = v62;
        v83 = v84;
        if !(v84 != (v106 as i64 + (v60 << 4) as u64 + 0x18) as *mut [u8; 16]) {
          break;
        }
      }
    }
    else {
      v60 = 0;
    }
// label_101c2de84:
    v19 = CONCAT44(v19._4_4_,v60);
    v20 = 0;
    __RNvXsp_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB5_8ArrayVecINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtBX_5delta7DeltaIdEKj20_ENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v106[0x43]);
    v105 = v106[1];
    memcpy(&mut v21,&mut v19,0x208);
    memcpy(&mut v18,&mut v20,0xd08);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf30,8) as *mut u64;
    if v53 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101c30d80 */ panic!("kuna: unstructured goto to label_101c30d80");
    }
    *v53 = 1;
    v53[1] = 1;
    v53[2] = 1;
    v53[3] = v105;
    memcpy(&mut v53[4],&mut v21,0x208);
    v158 = v53;
    memcpy(&mut v53[0x45],&mut v18,0xd08);
    v82 = a1[1];
    v106 = v162;
// label_101c2df28:
    v160 = a1;
    if v82 != 0 {
      v157 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[1]);
      v147 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1g_5delta7DeltaIdENtNtB8_5btree11BTreeNodeIdNtNtB1g_7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[2]);
      v146 = a1[3];
      v111 = a1[4] as *mut u64;
      v162 = v106;
      if v111 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c2df38 */ panic!("kuna: unstructured goto to label_101c2df38");
      }
// label_101c2d688:
      v105 = *v162;
      v55 = v161;
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,v111);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(v111,v105);
      v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v155 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105);
      if v111[1] != 0 { // branch-flip
        v154 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v111[1]) as *mut u64;
        v152 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v111[2]);
        v151 = v111[3] as *mut u64;
        if v111[4] == 0 {
          /* kuna: unstructured goto to label_101c2d728 */ panic!("kuna: unstructured goto to label_101c2d728");
        }
// label_101c2d700:
        v153 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryNtB8_11BTreeNodeIdB1E_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v111[4]) as *mut u64;
        v105 = *v162;
        v53 = v153;
      }
      else {
        v154 = core::ptr::null_mut__;
        if v111[4] != 0 {
          /* kuna: unstructured goto to label_101c2d700 */ panic!("kuna: unstructured goto to label_101c2d700");
        }
// label_101c2d728:
        v153 = core::ptr::null_mut__;
        v105 = *v162;
        v53 = v153;
      }
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut v111[5]);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut v111[5],v105);
      v106 = *((SUB168(v9._0_16_,0) + 0x10) as *mut *mut i64);
      if v106 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v153 = v53;
      if *v106 == 1 {
        v4 = *(&mut v106[2] as *mut u32);
        v60 = v4;
        if 0x20 <= v4 {
          v60 = 0x20;
        }
        if v4 != 0 { // branch-flip
          v63 = &mut v23;
          v64 = &mut v106[5];
          v105 = v99;
          loop {
            v5 = *(&mut v64[4] as *mut u8);
            if v5 != 0x2 {
              v185 = ((*v64 as u64) >> 0x20) as u32;
              v20 = *v64 as u32;
              v15._7_1_ = ((v64[1] as u64) >> 0x38) as u8;
              v15._0_7_ = SUB87(v64[1],0);
              v26._0_8_ = v64[3] as u64;
              v186 = ((v64[2] as u64) >> 0x38) as u8;
              v36._0_7_ = SUB87(v64[2],0);
              v105 = v64[-1];
            }
            v19 = CONCAT44(v185,v20);
            v13._7_1_ = v15._7_1_;
            v13._0_7_ = v15._0_7_;
            v183 = v186;
            v182 = v36._0_7_;
            v184 = v26._0_8_ as u64;
            *v63 = v64[-2];
            v63[1] = v105;
            v63[2] = v19;
            v63[3] = CONCAT17(v15._7_1_,v15._0_7_);
            v63[4] = CONCAT17(v186,v36._0_7_);
            v63[5] = v26._0_8_ as i64;
            *(&mut v63[6] as *mut u8) = v5;
            v63 = &mut v63[7];
            v1 = &mut v64[7];
            v2 = &mut v64[5];
            v64 = v1;
            if !(v2 != (v106 as i64 + (v60 * 0x38) as u64 + 0x18) as *mut i64) {
              break;
            }
          }
          v18 = SUB164(ZEXT816((v60 * 0x38) as u64 - 0x38 >> 3) * ZEXT816(0x2492492492492493),8) + 1;
          v4 = *(&mut v106[0xe3] as *mut u32);
          v60 = v4;
          if 0x20 <= v4 {
            v60 = 0x20;
          }
          if v4 == 0 {
            /* kuna: unstructured goto to label_101c2df58 */ panic!("kuna: unstructured goto to label_101c2df58");
          }
// label_101c2ddb8:
          v63 = &mut v106[0xe4];
          v64 = &mut v15;
          v82 = (v60 * 0x38) as u64;
          loop {
            v6 = *(&mut v63[6] as *mut u8);
            v105 = v63[1];
            *v64 = *v63;
            v64[1] = v105;
            v1 = &mut v63[2];
            v105 = v63[3];
            v52 = v63[4];
            v123 = v63[5];
            v63 = &mut v63[7];
            v64[2] = *v1;
            v64[3] = v105;
            v64[4] = v52;
            v64[5] = v123;
            *(&mut v64[6] as *mut u8) = v6;
            v64 = &mut v64[7];
            v82 -= 0x38;
            if !(v82 != 0) {
              break;
            }
          }
          v20 = SUB164(ZEXT816((v60 * 0x38) as u64 - 0x38 >> 3) * ZEXT816(0x2492492492492493),8) + 1;
        }
        else {
          v18 = 0;
          v4 = *(&mut v106[0xe3] as *mut u32);
          v60 = v4;
          if 0x20 <= v4 {
            v60 = 0x20;
          }
          if v4 != 0 {
            /* kuna: unstructured goto to label_101c2ddb8 */ panic!("kuna: unstructured goto to label_101c2ddb8");
          }
// label_101c2df58:
          v20 = 0;
        }
        v105 = v106[1];
        memcpy(&mut v19,&mut v18,0x708);
        memcpy(&mut v21,&mut v20,0x708);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v119 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe30,8) as *mut u8;
        if v119 != core::ptr::null_mut__ {
          v119[0] = 1;
          v119[1] = 0;
          v119[2] = 0;
          v119[3] = 0;
          v119[4] = 0;
          v119[5] = 0;
          v119[6] = 0;
          v119[7] = 0;
          v119[8] = 1;
          v119[9] = 0;
          v119[10] = 0;
          v119[0xb] = 0;
          v119[0xc] = 0;
          v119[0xd] = 0;
          v119[0xe] = 0;
          v119[0xf] = 0;
          v119[0x10] = 1;
          v119[0x11] = 0;
          v119[0x12] = 0;
          v119[0x13] = 0;
          v119[0x14] = 0;
          v119[0x15] = 0;
          v119[0x16] = 0;
          v119[0x17] = 0;
          *(&mut v119[0x18] as *mut i64) = v105;
          memcpy(&mut v119[0x20],&mut v19,0x708);
          memcpy(&mut v119[0x728],&mut v21,0x708);
          v55 = v117;
          v54 = v118;
          if v111[6] == 0 {
            /* kuna: unstructured goto to label_101c2dfe8 */ panic!("kuna: unstructured goto to label_101c2dfe8");
          }
// label_101c2dd64:
          v109 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v111[6]);
          v112 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v111[7]) as *mut u64;
          v114 = v111[8] as *mut u64;
          v108 = v111[9] as *mut u64;
          v117 = v55;
          v118 = v54;
          if v108 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101c2dff4 */ panic!("kuna: unstructured goto to label_101c2dff4");
          }
          /* kuna: unstructured goto to label_101c2e1ac */ panic!("kuna: unstructured goto to label_101c2e1ac");
        }
        /* kuna: unstructured goto to label_101c30de8 */ panic!("kuna: unstructured goto to label_101c30de8");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x100,8) as *mut u64;
      if v59 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x100); // return-dupe
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v17 = 0x20 as *mut u64;
      v164 = v59;
      v165 = core::ptr::null_mut__;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x210,8) as *mut u64;
      if v59 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
      }
      v22 = 0x21;
      v168 = v59;
      v161 = &mut v14;
      v159 = &mut v23;
      *v59 = 0;
      v59[1] = v106 as u64;
      v14 = 1;
      v82 = v100;
      loop {
        loop {
          v107 = v14 - 1;
          v3 = &mut v168[v107 * 2] as *mut u32;
          v114 = *(&mut v3[2] as *mut *mut u64);
          if *v3 & 1 == 0 {
            break;
          }
          v60 = *(&mut v114[0xe2] as *mut u32);
          v55 = (v165 as i64 - v60 as u64) as *mut u64;
          v54 = v165;
          v14 = v107;
          if v165 < ((v60 as u64) as *mut u64) {
            /* kuna: unstructured goto to label_101c30d64 */ panic!("kuna: unstructured goto to label_101c30d64");
          }
          v59 = &mut v164[v55 as i64];
          v10 = &mut v164[v165 as i64];
          v23._7_1_ = ((v10 as u64) >> 0x38) as u8;
          v23._0_7_ = SUB87(v10,0);
          v195[6] = ((&mut v17 as u64) >> 0x38) as u8;
          v194 = SUB87(&mut v17,0);
          v196[6] = ((v165 as u64) >> 0x38) as u8;
          v195._7_7_ = SUB87(v165,0);
          v197._7_1_ = 0;
          v197._0_7_ = 0;
          v165 = v55;
          if v60 != 0 {
            v116 = core::ptr::null_mut__;
            v112 = (v60 as u64 * 8) as *mut u64;
            v11 = v59;
            loop {
              v181 = ((v11 as u64) >> 0x20) as u32;
              v18 = v11 as u32;
              v117 = *((v59 as i64 + v116 as i64) as *mut *mut u64);
              if v116 == 0x100 as *mut i64 {
                __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
                v11 = CONCAT44(v181,v18) as *mut u64;
              }
              *((&mut v15 as i64 + v116 as i64) as *mut *mut u64) = v117;
              v116 = &mut v116[1];
              if !(v112 as i64 - v116 as i64 != 0) {
                break;
              }
            }
            v59 = v10;
          }
          v181 = ((v59 as u64) >> 0x20) as u32;
          v18 = v59 as u32;
          __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBU_5btree9BTreeNodeINtNtBU_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB2R_5delta7DeltaIdENtB1M_11BTreeNodeIdENtBS_12ArcAllocatorEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v18);
          v20 = v60;
          memcpy(&mut v19,&mut v20,0x108);
          v163 = *v114 as *mut u64;
          v60 = *(&mut v114[1] as *mut u32);
          if v60 != 0 {
            v108 = &mut v114[v60 as u64 * 7 + 2];
            v105 = 0x700;
            v55 = &mut v114[4];
            v117 = &mut v15;
            loop {
              v118 = v55[-2] as *mut u64;
              v8 = *(&mut v55[4] as *mut u8);
              v116 = (v8 as u64) as *mut i64;
              if v8 != 2 {
                v181 = (*v55 >> 0x20) as u32;
                v18 = *v55 as u32;
                v23._7_1_ = (v55[1] >> 0x38) as u8;
                v23._0_7_ = SUB87(v55[1],0);
                v195[6] = (v55[2] >> 0x38) as u8;
                v194 = SUB87(v55[2],0);
                v196[6] = (v55[3] >> 0x38) as u8;
                v195._7_7_ = v55[3] as [u8; 7];
                v112 = v55[-1] as *mut u64;
              }
              v21 = CONCAT44(v181,v18);
              v175 = v23._7_1_;
              v174 = v23._0_7_;
              v179 = v196[6];
              v178 = v195._7_7_;
              v177 = v195[6];
              v176 = v194;
              if v105 == 0 {
                __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
              }
              *v117 = v118 as u64;
              v117[1] = v112 as u64;
              v117[2] = v21;
              v117[3] = CONCAT17(v175,v174);
              v117[4] = CONCAT17(v177,v176);
              v117[5] = CONCAT17(v179,v178);
              *(&mut v117[6] as *mut u8) = v8;
              v117 = &mut v117[7];
              v105 -= 0x38;
              v114 = &mut v55[7];
              v54 = &mut v55[5];
              v55 = v114;
              if !(v54 != v108) {
                break;
              }
            }
          }
          v20 = v60;
          memcpy(&mut v18,&mut v20,0x708);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe30,8) as *mut u64;
          if v59 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101c30de8 */ panic!("kuna: unstructured goto to label_101c30de8");
          }
          *v59 = 1;
          v59[1] = 1;
          v59[2] = 0;
          v59[3] = v163 as u64;
          memcpy(&mut v59[4],&mut v18,0x708);
          memcpy(&mut v59[0xe5],&mut v19,0x108);
          v82 = v101;
          if v165 == v17 {
// label_101c2dca8:
            v108 = v165;
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v17);
            v82 = v104;
            v165 = v108;
          }
// label_101c2d880:
          v164[v165 as i64] = v59 as u64;
          v165 = (v165 as i64 + 1) as *mut u64;
          if v14 == 0 {
            /* kuna: unstructured goto to label_101c2dcd0 */ panic!("kuna: unstructured goto to label_101c2dcd0");
          }
        }
        if *v114 == 1 {
          v4 = *(&mut v114[2] as *mut u32);
          v60 = v4;
          if 0x20 <= v4 {
            v60 = 0x20;
          }
          if v4 != 0 { // branch-flip
            v55 = &mut v114[5];
            v108 = v159;
            loop {
              v8 = *(&mut v55[4] as *mut u8);
              if v8 != 2 {
                v185 = (*v55 >> 0x20) as u32;
                v20 = *v55 as u32;
                v15._7_1_ = (v55[1] >> 0x38) as u8;
                v15._0_7_ = SUB87(v55[1],0);
                v26._0_8_ = v55[3] as u64;
                v186 = (v55[2] >> 0x38) as u8;
                v36._0_7_ = SUB87(v55[2],0);
                v82 = v55[-1];
              }
              v19 = CONCAT44(v185,v20);
              v13._7_1_ = v15._7_1_;
              v13._0_7_ = v15._0_7_;
              v183 = v186;
              v182 = v36._0_7_;
              v184 = v26._0_8_ as u64;
              *v108 = v55[-2];
              v108[1] = v82;
              v108[2] = v19;
              v108[3] = CONCAT17(v15._7_1_,v15._0_7_);
              v108[4] = CONCAT17(v186,v36._0_7_);
              v108[5] = v26._0_8_ as u64;
              *(&mut v108[6] as *mut u8) = v8;
              v108 = &mut v108[7];
              v54 = &mut v55[7];
              v57 = &mut v55[5];
              v55 = v54;
              if !(v57 != (v114 as i64 + (v60 * 0x38) as u64 + 0x18) as *mut u64) {
                break;
              }
            }
            v18 = SUB164(ZEXT816((v60 * 0x38) as u64 - 0x38 >> 3) * ZEXT816(0x2492492492492493),8) + 1;
            v4 = *(&mut v114[0xe3] as *mut u32);
            v60 = v4;
            if 0x20 <= v4 {
              v60 = 0x20;
            }
            if v4 == 0 {
              /* kuna: unstructured goto to label_101c2dc18 */ panic!("kuna: unstructured goto to label_101c2dc18");
            }
// label_101c2dba0:
            v108 = &mut v114[0xe4];
            v82 = (v60 * 0x38) as u64;
            v55 = &mut v15;
            loop {
              v8 = *(&mut v108[6] as *mut u8);
              v65 = v108[1];
              *v55 = *v108;
              v55[1] = v65;
              v54 = &mut v108[2];
              v65 = v108[3];
              v85 = v108[4];
              v120 = v108[5];
              v108 = &mut v108[7];
              v55[2] = *v54;
              v55[3] = v65;
              v55[4] = v85;
              v55[5] = v120;
              *(&mut v55[6] as *mut u8) = v8;
              v55 = &mut v55[7];
              v82 -= 0x38;
              if !(v82 != 0) {
                break;
              }
            }
            v20 = SUB164(ZEXT816((v60 * 0x38) as u64 - 0x38 >> 3) * ZEXT816(0x2492492492492493),8) + 1;
          }
          else {
            v18 = 0;
            v4 = *(&mut v114[0xe3] as *mut u32);
            v60 = v4;
            if 0x20 <= v4 {
              v60 = 0x20;
            }
            if v4 != 0 {
              /* kuna: unstructured goto to label_101c2dba0 */ panic!("kuna: unstructured goto to label_101c2dba0");
            }
// label_101c2dc18:
            v20 = 0;
          }
          v82 = v114[1];
          v14 = v107;
          memcpy(&mut v19,&mut v18,0x708);
          memcpy(&mut v21,&mut v20,0x708);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe30,8) as *mut u64;
          if v59 != core::ptr::null_mut__ {
            *v59 = 1;
            v59[1] = 1;
            v59[2] = 1;
            v59[3] = v82;
            memcpy(&mut v59[4],&mut v19,0x708);
            memcpy(&mut v59[0xe5],&mut v21,0x708);
            v82 = v103;
            if v165 == v17 {
              /* kuna: unstructured goto to label_101c2dca8 */ panic!("kuna: unstructured goto to label_101c2dca8");
            }
            /* kuna: unstructured goto to label_101c2d880 */ panic!("kuna: unstructured goto to label_101c2d880");
          }
          /* kuna: unstructured goto to label_101c30de8 */ panic!("kuna: unstructured goto to label_101c30de8");
        }
        v3[0] = 1;
        v3[1] = 0;
        *(&mut v3[2] as *mut *mut u64) = &mut v114[1];
        v107 = *(&mut v114[0xe3] as *mut u32) as u64;
        v82 = v14;
        if v22 - v14 < v107 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v22,v14,v107,8,0x10);
          v82 = v14;
        }
        v186 = ((v168 as u64) >> 0x38) as u8;
        v36._0_7_ = SUB87(v168,0);
        v185 = ((v161 as u64) >> 0x20) as u32;
        v20 = v161 as u32;
        v15._7_1_ = (v82 >> 0x38) as u8;
        v15._0_7_ = SUB87(v82,0);
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_3rev3RevINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB1I_4seal14ObservedSealIdNtB1G_16StorageAllocatorEEEENCINvMs9_B2s_B2p_10reallocateNtNtB2u_9allocator12ArcAllocatorE0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB5e_8for_each4callINtNvMs9_B2s_IB2q_ppE10reallocate5VisitB3h_B3K_ENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB7c_3VecB6h_E14extend_trustedBN_E0E0ECsf6Ugp14WWaS_9delta_app(&mut v114[0xe4],&mut (&mut v114[0xe4])[v107],&mut v20);
        v82 = v102;
        if !(v14 != 0) {
          break;
        }
      }
// label_101c2dcd0:
      if v165 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30e00 */ panic!("kuna: unstructured goto to label_101c30e00");
      }
      v165 = (v165 as i64 + -1) as *mut u64;
      v119 = v164[v165 as i64] as *mut u8;
      v108 = v165;
      v59 = v164;
      if v22 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v168,v22 << 4,8);
        v108 = v165;
        v59 = v164;
      }
      while v108 != core::ptr::null_mut__ {
        v105 = *(*v59 as *mut i64);
        *(*v59 as *mut i64) = v105 + -1;
        LORelease();
        if v105 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB2i_5delta7DeltaIdENtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2i_(v59);
        }
        v59 = &mut v59[1];
        v108 = (v108 as i64 + -1) as *mut u64;
      }
      if v17 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v164,(v17 as i64) << 3,8);
      }
      v55 = v117;
      v54 = v118;
      if v111[6] != 0 {
        /* kuna: unstructured goto to label_101c2dd64 */ panic!("kuna: unstructured goto to label_101c2dd64");
      }
// label_101c2dfe8:
      v109 = 0;
      v108 = v111[9] as *mut u64;
      v117 = v55;
      v118 = v54;
      if v108 == core::ptr::null_mut__ {
// label_101c2e1ac:
        v82 = v111[10];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v156 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
        if v156 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101c30df4 */ panic!("kuna: unstructured goto to label_101c30df4");
        }
        *v156 = v155;
        v156[1] = v154 as u64;
        v156[2] = v152;
        v156[3] = v151 as u64;
        v156[4] = v53 as u64;
        v156[5] = v119 as u64;
        v156[6] = v109;
        v156[7] = v112 as u64;
        v156[8] = v114 as u64;
        v156[9] = v108 as u64;
        v156[10] = v82;
        v117 = v55;
        v118 = v54;
        /* kuna: unstructured goto to label_101c2e1e8 */ panic!("kuna: unstructured goto to label_101c2e1e8");
      }
// label_101c2dff4:
      v105 = *v162;
      v156 = v111;
      v55 = v161;
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,v108);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(v108,v105);
      v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v116 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105) as *mut i64;
      if v108[1] != 0 { // branch-flip
        v117 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[1]) as *mut u64;
        v150 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[2]) as *mut u64;
        v149 = v108[3];
        if v108[4] == 0 {
          /* kuna: unstructured goto to label_101c2e090 */ panic!("kuna: unstructured goto to label_101c2e090");
        }
// label_101c2e068:
        v118 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryNtB8_11BTreeNodeIdB1E_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v108[4]) as *mut u64;
        v105 = *v162;
      }
      else {
        v117 = core::ptr::null_mut__;
        if v108[4] != 0 {
          /* kuna: unstructured goto to label_101c2e068 */ panic!("kuna: unstructured goto to label_101c2e068");
        }
// label_101c2e090:
        v118 = core::ptr::null_mut__;
        v105 = *v162;
      }
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut v108[5]);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut v108[5],v105);
      v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v54 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryuNtB6_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105) as *mut u64;
      if v108[6] != 0 { // branch-flip
        v82 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[6]);
        v148 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[7]) as *mut u64;
        v57 = v108[8] as *mut u64;
        if v108[9] == 0 {
          /* kuna: unstructured goto to label_101c2e154 */ panic!("kuna: unstructured goto to label_101c2e154");
        }
// label_101c2e118:
        v55 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryuNtB8_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v108[9]) as *mut u64;
        v107 = v108[10];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v108 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      }
      else {
        v82 = 0;
        v57 = v114;
        if v108[9] != 0 {
          /* kuna: unstructured goto to label_101c2e118 */ panic!("kuna: unstructured goto to label_101c2e118");
        }
// label_101c2e154:
        v55 = core::ptr::null_mut__;
        v107 = v108[10];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v108 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      }
      if v108 != core::ptr::null_mut__ {
        *v108 = v116 as u64;
        v108[1] = v117 as u64;
        v108[2] = v150 as u64;
        v108[3] = v149;
        v108[4] = v118 as u64;
        v108[5] = v54 as u64;
        v108[6] = v82;
        v108[7] = v148 as u64;
        v108[8] = v57 as u64;
        v108[9] = v55 as u64;
        v108[10] = v107;
        v159 = v118;
        v161 = v114;
        v163 = v112;
        /* kuna: unstructured goto to label_101c2e1ac */ panic!("kuna: unstructured goto to label_101c2e1ac");
      }
      /* kuna: unstructured goto to label_101c30df4 */ panic!("kuna: unstructured goto to label_101c30df4");
    }
    v157 = 0;
    v111 = a1[4] as *mut u64;
    v158 = v53;
    if v111 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101c2d688 */ panic!("kuna: unstructured goto to label_101c2d688");
    }
// label_101c2df38:
    v156 = core::ptr::null_mut__;
// label_101c2e1e8:
    v105 = *v162;
    v55 = v161;
    if v105 == 0 {
      /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
    }
    v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut a1[5]);
    if v52 != 0 {
      /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
    }
    v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut a1[5],v105);
    v106 = *((SUB168(v9._0_16_,0) + 0x10) as *mut *mut i64);
    if v106 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
    }
    *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
    if *v106 != 1 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x100,8) as *mut u64;
      if v53 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x100);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
      }
      v17 = 0x20 as *mut u64;
      v164 = v53;
      v165 = core::ptr::null_mut__;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x210,8) as *mut u64;
      if v53 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
      }
      v163 = &mut v14;
      v22 = 0x21;
      v168 = v53;
      v161 = &mut v23;
      *v53 = 0;
      v53[1] = v106 as u64;
      v117 = &mut v15;
      v116 = 0x1 as *mut i64;
      v14 = 1;
      v82 = v87;
      loop {
        loop {
          v107 = v14 - 1;
          v3 = &mut v168[v107 * 2] as *mut u32;
          v119 = *(&mut v3[2] as *mut *mut u8);
          if *v3 & 1 == 0 {
            break;
          }
          v60 = *(&mut v119[0x610] as *mut u32);
          v55 = (v165 as i64 - v60 as u64) as *mut u64;
          v54 = v165;
          v14 = v107;
          if v165 < ((v60 as u64) as *mut u64) {
            /* kuna: unstructured goto to label_101c30d64 */ panic!("kuna: unstructured goto to label_101c30d64");
          }
          v108 = &mut v164[v55 as i64];
          v111 = &mut v164[v165 as i64];
          v23._7_1_ = ((v111 as u64) >> 0x38) as u8;
          v23._0_7_ = SUB87(v111,0);
          v195[6] = ((&mut v17 as u64) >> 0x38) as u8;
          v194 = SUB87(&mut v17,0);
          v196[6] = ((v165 as u64) >> 0x38) as u8;
          v195._7_7_ = SUB87(v165,0);
          v197._7_1_ = 0;
          v197._0_7_ = 0;
          v165 = v55;
          if v60 != 0 {
            v114 = core::ptr::null_mut__;
            v112 = (v60 as u64 * 8) as *mut u64;
            v55 = v108;
            loop {
              v181 = ((v55 as u64) >> 0x20) as u32;
              v18 = v55 as u32;
              v109 = *((v108 as i64 + v114 as i64) as *mut u64);
              if v114 == 0x100 as *mut u64 {
                __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
                v55 = CONCAT44(v181,v18) as *mut u64;
              }
              *((v117 as i64 + v114 as i64) as *mut u64) = v109;
              v114 = &mut v114[1];
              if !(v112 as i64 - v114 as i64 != 0) {
                break;
              }
            }
            v108 = v111;
          }
          v181 = ((v108 as u64) >> 0x20) as u32;
          v18 = v108 as u32;
          __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBU_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB2c_5delta7DeltaIdENtBS_12ArcAllocatorEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v18);
          v20 = v60;
          memcpy(&mut v19,&mut v20,0x108);
          v118 = *(v119 as *mut *mut u64);
          v60 = *(&mut v119[8] as *mut u32);
          if v60 != 0 {
            v112 = (v60 as u64 * 0x30) as *mut u64;
            v119 = &mut v119[0x38];
            v105 = 0x600;
            v114 = v117;
            loop {
              v8 = *v119;
              v111 = (v8 as u64) as *mut u64;
              if v8 != 2 {
                v181 = ((*(&mut v119[-0x20] as *mut u64) as u64) >> 0x20) as u32;
                v18 = *(&mut v119[-0x20] as *mut u64) as u32;
                v23._7_1_ = ((*(&mut v119[-0x18] as *mut u64) as u64) >> 0x38) as u8;
                v23._0_7_ = SUB87(*(&mut v119[-0x18] as *mut u64),0);
                v195[6] = ((*(&mut v119[-0x10] as *mut u64) as u64) >> 0x38) as u8;
                v194 = SUB87(*(&mut v119[-0x10] as *mut u64),0);
                v196[6] = ((*(&mut v119[-8] as *mut u64) as u64) >> 0x38) as u8;
                v195._7_7_ = *(&mut v119[-8] as *mut u64) as [u8; 7];
                v109 = *(&mut v119[-0x28] as *mut u64);
              }
              v21 = CONCAT44(v181,v18);
              v175 = v23._7_1_;
              v174 = v23._0_7_;
              v179 = v196[6];
              v178 = v195._7_7_;
              v177 = v195[6];
              v176 = v194;
              if v105 == 0 {
                __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
              }
              *v114 = v109;
              v114[1] = v21;
              v114[2] = CONCAT17(v175,v174);
              v114[3] = CONCAT17(v177,v176);
              v114[4] = CONCAT17(v179,v178);
              *(&mut v114[5] as *mut u8) = v8;
              v114 = &mut v114[6];
              v105 -= 0x30;
              v119 = &mut v119[0x30];
              if !((v112 as i64 + v105) as *mut u8 != 0x600 as *mut u8) {
                break;
              }
            }
          }
          v20 = v60;
          memcpy(&mut v18,&mut v20,0x608);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut u64;
          if v53 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101c30d74 */ panic!("kuna: unstructured goto to label_101c30d74");
          }
          *v53 = 1;
          v53[1] = 1;
          v53[2] = 0;
          v53[3] = v118 as u64;
          memcpy(&mut v53[4],&mut v18,0x608);
          memcpy(&mut v53[0xc5],&mut v19,0x108);
          v82 = v88;
          if v165 == v17 {
// label_101c2e734:
            v108 = v165;
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v17);
            v82 = v91;
            v165 = v108;
          }
// label_101c2e334:
          v164[v165 as i64] = v53 as u64;
          v165 = (v165 as i64 + 1) as *mut u64;
          if v14 == 0 {
            /* kuna: unstructured goto to label_101c2e75c */ panic!("kuna: unstructured goto to label_101c2e75c");
          }
        }
        if *(v119 as *mut i64) == 1 {
          v4 = *(&mut v119[0x10] as *mut u32);
          v60 = v4;
          if 0x20 <= v4 {
            v60 = 0x20;
          }
          if v4 != 0 { // branch-flip
            v58 = &mut v119[0x20];
            v65 = (v60 * 0x30) as u64;
            v108 = v161;
            loop {
              v8 = v58[0x20];
              if v8 != 2 {
                v185 = ((*(v58 as *mut u64) as u64) >> 0x20) as u32;
                v20 = *(v58 as *mut u64) as u32;
                v15._7_1_ = ((*(&mut v58[8] as *mut u64) as u64) >> 0x38) as u8;
                v15._0_7_ = SUB87(*(&mut v58[8] as *mut u64),0);
                v26._0_8_ = *(&mut v58[0x18] as *mut [u8; 8]);
                v186 = ((*(&mut v58[0x10] as *mut u64) as u64) >> 0x38) as u8;
                v36._0_7_ = SUB87(*(&mut v58[0x10] as *mut u64),0);
                v82 = *(&mut v58[-8] as *mut u64);
              }
              v19 = CONCAT44(v185,v20);
              v13._7_1_ = v15._7_1_;
              v13._0_7_ = v15._0_7_;
              v183 = v186;
              v182 = v36._0_7_;
              v184 = v26._0_8_ as u64;
              *v108 = v82;
              v108[1] = v19;
              v108[2] = CONCAT17(v15._7_1_,v15._0_7_);
              v108[3] = CONCAT17(v186,v36._0_7_);
              v108[4] = v26._0_8_ as u64;
              *(&mut v108[5] as *mut u8) = v8;
              v108 = &mut v108[6];
              v58 = &mut v58[0x30];
              v65 -= 0x30;
              if !(v65 != 0) {
                break;
              }
            }
            v18 = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
            v4 = *(&mut v119[0x618] as *mut u32);
            v60 = v4;
            if 0x20 <= v4 {
              v60 = 0x20;
            }
            if v4 == 0 {
              /* kuna: unstructured goto to label_101c2e6a4 */ panic!("kuna: unstructured goto to label_101c2e6a4");
            }
// label_101c2e62c:
            v108 = &mut v119[0x620] as *mut u64;
            v82 = (v60 * 0x30) as u64;
            v55 = v117;
            loop {
              v8 = *(&mut v108[5] as *mut u8);
              *v55 = *v108;
              v54 = &mut v108[1];
              v65 = v108[2];
              v85 = v108[3];
              v120 = v108[4];
              v108 = &mut v108[6];
              v55[1] = *v54;
              v55[2] = v65;
              v55[3] = v85;
              v55[4] = v120;
              *(&mut v55[5] as *mut u8) = v8;
              v55 = &mut v55[6];
              v82 -= 0x30;
              if !(v82 != 0) {
                break;
              }
            }
            v20 = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
          }
          else {
            v18 = 0;
            v4 = *(&mut v119[0x618] as *mut u32);
            v60 = v4;
            if 0x20 <= v4 {
              v60 = 0x20;
            }
            if v4 != 0 {
              /* kuna: unstructured goto to label_101c2e62c */ panic!("kuna: unstructured goto to label_101c2e62c");
            }
// label_101c2e6a4:
            v20 = 0;
          }
          v56 = *(&mut v119[8] as *mut u64);
          v14 = v107;
          memcpy(&mut v19,&mut v18,0x608);
          memcpy(&mut v21,&mut v20,0x608);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut u64;
          if v53 != core::ptr::null_mut__ {
            *v53 = 1;
            v53[1] = 1;
            v53[2] = 1;
            v53[3] = v56;
            memcpy(&mut v53[4],&mut v19,0x608);
            memcpy(&mut v53[0xc5],&mut v21,0x608);
            v82 = v90;
            if v165 == v17 {
              /* kuna: unstructured goto to label_101c2e734 */ panic!("kuna: unstructured goto to label_101c2e734");
            }
            /* kuna: unstructured goto to label_101c2e334 */ panic!("kuna: unstructured goto to label_101c2e334");
          }
          /* kuna: unstructured goto to label_101c30d74 */ panic!("kuna: unstructured goto to label_101c30d74");
        }
        v3[0] = 1;
        v3[1] = 0;
        *(&mut v3[2] as *mut *mut u8) = &mut v119[8];
        v107 = *(&mut v119[0x618] as *mut u32) as u64;
        v82 = v14;
        if v22 - v14 < v107 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v22,v14,v107,8,0x10);
          v82 = v14;
        }
        v186 = ((v168 as u64) >> 0x38) as u8;
        v36._0_7_ = SUB87(v168,0);
        v185 = ((v163 as u64) >> 0x20) as u32;
        v20 = v163 as u32;
        v15._7_1_ = (v82 >> 0x38) as u8;
        v15._0_7_ = SUB87(v82,0);
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_3rev3RevINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB1I_4seal14ObservedSealIdNtB1G_16StorageAllocatorEEEENCINvMs9_B2s_B2p_10reallocateNtNtB2u_9allocator12ArcAllocatorE0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB5e_8for_each4callINtNvMs9_B2s_IB2q_ppE10reallocate5VisitB3h_B3K_ENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB7c_3VecB6h_E14extend_trustedBN_E0E0ECsf6Ugp14WWaS_9delta_app(&mut v119[0x620],&mut (&mut v119[0x620])[v107 * 8],&mut v20);
        v82 = v89;
        if !(v14 != 0) {
          break;
        }
      }
// label_101c2e75c:
      if v165 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30e00 */ panic!("kuna: unstructured goto to label_101c30e00");
      }
      v165 = (v165 as i64 + -1) as *mut u64;
      v154 = v164[v165 as i64] as *mut u64;
      v108 = v165;
      v53 = v164;
      if v22 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v168,v22 << 4,8);
        v108 = v165;
        v53 = v164;
      }
      while v108 != core::ptr::null_mut__ {
        v105 = *(*v53 as *mut i64);
        *(*v53 as *mut i64) = v105 + -1;
        LORelease();
        if v105 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB2i_5delta7DeltaIdENtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2i_(v53);
        }
        v53 = &mut v53[1];
        v108 = (v108 as i64 + -1) as *mut u64;
      }
      if v17 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v164,(v17 as i64) << 3,8);
      }
      if a1[6] == 0 {
        /* kuna: unstructured goto to label_101c2eae4 */ panic!("kuna: unstructured goto to label_101c2eae4");
      }
// label_101c2e7f4:
      v155 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[6]);
      v145 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[7]);
      v144 = a1[8];
      v108 = a1[9] as *mut u64;
      if v108 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c2eaf0 */ panic!("kuna: unstructured goto to label_101c2eaf0");
      }
// label_101c2e810:
      v105 = *v162;
      v55 = v161;
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,v108);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(v108,v105);
      v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v56 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105);
      if v108[1] != 0 { // branch-flip
        v111 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[1]) as *mut u64;
        v163 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[2]) as *mut u64;
        v114 = v108[3] as *mut u64;
        if v108[4] == 0 {
          /* kuna: unstructured goto to label_101c2e940 */ panic!("kuna: unstructured goto to label_101c2e940");
        }
// label_101c2e884:
        v116 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryNtB8_11BTreeNodeIdB1E_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v108[4]) as *mut i64;
        v105 = *v162;
      }
      else {
        v111 = core::ptr::null_mut__;
        if v108[4] != 0 {
          /* kuna: unstructured goto to label_101c2e884 */ panic!("kuna: unstructured goto to label_101c2e884");
        }
// label_101c2e940:
        v116 = core::ptr::null_mut__;
        v105 = *v162;
      }
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut v108[5]);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut v108[5],v105);
      v52 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v52 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v117 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryuNtB6_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v52) as *mut u64;
      if v108[6] != 0 { // branch-flip
        v118 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[6]) as *mut u64;
        v105 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[7]);
        v112 = v108[8] as *mut u64;
        if v108[9] == 0 {
          /* kuna: unstructured goto to label_101c2e9ec */ panic!("kuna: unstructured goto to label_101c2e9ec");
        }
// label_101c2e9b8:
        v119 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryuNtB8_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v108[9]) as *mut u8;
        v108 = v108[10] as *mut u64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v153 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      }
      else {
        v118 = core::ptr::null_mut__;
        if v108[9] != 0 {
          /* kuna: unstructured goto to label_101c2e9b8 */ panic!("kuna: unstructured goto to label_101c2e9b8");
        }
// label_101c2e9ec:
        v119 = core::ptr::null_mut__;
        v108 = v108[10] as *mut u64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v153 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      }
      if v153 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30df4 */ panic!("kuna: unstructured goto to label_101c30df4");
      }
      *v153 = v56;
      v153[1] = v111 as u64;
      v153[2] = v163 as u64;
      v153[3] = v114 as u64;
      v153[4] = v116 as u64;
      v153[5] = v117 as u64;
      v153[6] = v118 as u64;
      v153[7] = v105;
      v153[8] = v112 as u64;
      v153[9] = v119 as u64;
      v153[10] = v108 as u64;
      v105 = *v162;
    }
    else {
      v4 = *(&mut v106[2] as *mut u32);
      v60 = v4;
      if 0x20 <= v4 {
        v60 = 0x20;
      }
      if v4 != 0 { // branch-flip
        v63 = &mut v23;
        v64 = &mut v106[4];
        v82 = (v60 * 0x30) as u64;
        v105 = v86;
        loop {
          v5 = *(&mut v64[4] as *mut u8);
          if v5 != 0x2 {
            v185 = ((*v64 as u64) >> 0x20) as u32;
            v20 = *v64 as u32;
            v15._7_1_ = ((v64[1] as u64) >> 0x38) as u8;
            v15._0_7_ = SUB87(v64[1],0);
            v26._0_8_ = v64[3] as u64;
            v186 = ((v64[2] as u64) >> 0x38) as u8;
            v36._0_7_ = SUB87(v64[2],0);
            v105 = v64[-1];
          }
          v19 = CONCAT44(v185,v20);
          v13._7_1_ = v15._7_1_;
          v13._0_7_ = v15._0_7_;
          v183 = v186;
          v182 = v36._0_7_;
          v184 = v26._0_8_ as u64;
          *v63 = v105;
          v63[1] = v19;
          v63[2] = CONCAT17(v15._7_1_,v15._0_7_);
          v63[3] = CONCAT17(v186,v36._0_7_);
          v63[4] = v26._0_8_ as i64;
          *(&mut v63[5] as *mut u8) = v5;
          v63 = &mut v63[6];
          v64 = &mut v64[6];
          v82 -= 0x30;
          if !(v82 != 0) {
            break;
          }
        }
        v18 = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
        v4 = *(&mut v106[0xc3] as *mut u32);
        v60 = v4;
        if 0x20 <= v4 {
          v60 = 0x20;
        }
        if v4 == 0 {
          /* kuna: unstructured goto to label_101c2ea4c */ panic!("kuna: unstructured goto to label_101c2ea4c");
        }
// label_101c2e8c8:
        v63 = &mut v106[0xc4];
        v64 = &mut v15;
        v82 = (v60 * 0x30) as u64;
        loop {
          v6 = *(&mut v63[5] as *mut u8);
          *v64 = *v63;
          v1 = &mut v63[1];
          v105 = v63[2];
          v52 = v63[3];
          v123 = v63[4];
          v63 = &mut v63[6];
          v64[1] = *v1;
          v64[2] = v105;
          v64[3] = v52;
          v64[4] = v123;
          *(&mut v64[5] as *mut u8) = v6;
          v64 = &mut v64[6];
          v82 -= 0x30;
          if !(v82 != 0) {
            break;
          }
        }
        v20 = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
      }
      else {
        v18 = 0;
        v4 = *(&mut v106[0xc3] as *mut u32);
        v60 = v4;
        if 0x20 <= v4 {
          v60 = 0x20;
        }
        if v4 != 0 {
          /* kuna: unstructured goto to label_101c2e8c8 */ panic!("kuna: unstructured goto to label_101c2e8c8");
        }
// label_101c2ea4c:
        v20 = 0;
      }
      v105 = v106[1];
      memcpy(&mut v19,&mut v18,0x608);
      memcpy(&mut v21,&mut v20,0x608);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v154 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut u64;
      if v154 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30d74 */ panic!("kuna: unstructured goto to label_101c30d74");
      }
      *v154 = 1;
      v154[1] = 1;
      v154[2] = 1;
      v154[3] = v105;
      memcpy(&mut v154[4],&mut v19,0x608);
      memcpy(&mut v154[0xc5],&mut v21,0x608);
      if a1[6] != 0 {
        /* kuna: unstructured goto to label_101c2e7f4 */ panic!("kuna: unstructured goto to label_101c2e7f4");
      }
// label_101c2eae4:
      v155 = 0;
      v108 = a1[9] as *mut u64;
      if v108 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c2e810 */ panic!("kuna: unstructured goto to label_101c2e810");
      }
// label_101c2eaf0:
      v153 = core::ptr::null_mut__;
      v105 = *v162;
    }
    v55 = v161;
    if v105 == 0 {
      /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
    }
    v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut a1[10]);
    if v52 != 0 {
      /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
    }
    v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut a1[10],v105);
    v106 = *((SUB168(v9._0_16_,0) + 0x10) as *mut *mut i64);
    if v106 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
    }
    *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
    if *v106 == 1 {
      v20 = 0;
      __RNvXsp_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB5_8ArrayVecINtNtCs3D23YHuNlAj_7deltadb14fragment_index12AliasSummaryNtNtBX_5delta7DeltaIdEKj20_ENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v106[2]);
      v19 &= 0xffffffff00000000;
      __RNvXsp_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB5_8ArrayVecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBX_5delta7DeltaIdEKj20_ENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsf6Ugp14WWaS_9delta_app(&mut v19,&mut v106[0x243]);
      v82 = v106[1];
      memcpy(&mut v18,&mut v20,0x1208);
      memcpy(&mut v21,&mut v19,0xf08);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v159 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8) as *mut u64;
      if v159 != core::ptr::null_mut__ {
        *v159 = 1;
        v159[1] = 1;
        v159[2] = 1;
        v159[3] = v82;
        memcpy(&mut v159[4],&mut v18,0x1208);
        memcpy(&mut v159[0x245],&mut v21,0xf08);
        /* kuna: unstructured goto to label_101c2f0e4 */ panic!("kuna: unstructured goto to label_101c2f0e4");
      }
      /* kuna: unstructured goto to label_101c30d8c */ panic!("kuna: unstructured goto to label_101c30d8c");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x100,8) as *mut u64;
    if v53 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x100);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
    }
    v25 = 0x20 as *mut u64;
    v171 = v53;
    v172 = core::ptr::null_mut__;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x210,8) as *mut u64;
    if v53 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
    }
    v44 = 0x21;
    v173 = v53;
    v111 = &mut v15;
    *v53 = 0;
    v53[1] = v106 as u64;
    v24 = 1;
    loop {
      loop {
        v105 = v24 + -1;
        v3 = &mut v173[v105 * 2] as *mut u32;
        v106 = *(&mut v3[2] as *mut *mut i64);
        if *v3 & 1 == 0 {
          break;
        }
        v60 = *(&mut v106[0x242] as *mut u32);
        v108 = (v60 as u64) as *mut u64;
        v55 = (v172 as i64 - v108 as i64) as *mut u64;
        v54 = v172;
        v24 = v105;
        if v172 < v108 {
          /* kuna: unstructured goto to label_101c30d64 */ panic!("kuna: unstructured goto to label_101c30d64");
        }
        v54 = &mut v171[v55 as i64];
        v112 = &mut v171[v172 as i64];
        v23._7_1_ = ((v112 as u64) >> 0x38) as u8;
        v23._0_7_ = SUB87(v112,0);
        v195[6] = ((&mut v25 as u64) >> 0x38) as u8;
        v194 = SUB87(&mut v25,0);
        v196[6] = ((v172 as u64) >> 0x38) as u8;
        v195._7_7_ = SUB87(v172,0);
        v197._7_1_ = 0;
        v197._0_7_ = 0;
        v172 = v55;
        if v60 != 0 {
          v116 = core::ptr::null_mut__;
          v114 = (v108 as i64 * 8) as *mut u64;
          v55 = v54;
          loop {
            v181 = ((v55 as u64) >> 0x20) as u32;
            v18 = v55 as u32;
            v117 = *((v54 as i64 + v116 as i64) as *mut *mut u64);
            if v116 == 0x100 as *mut i64 {
              __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
              v55 = CONCAT44(v181,v18) as *mut u64;
            }
            *((v111 as i64 + v116 as i64) as *mut *mut u64) = v117;
            v116 = &mut v116[1];
            if !(v114 as i64 - v116 as i64 != 0) {
              break;
            }
          }
          v54 = v112;
        }
        v181 = ((v54 as u64) >> 0x20) as u32;
        v18 = v54 as u32;
        __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBU_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB2c_5delta7DeltaIdENtBS_12ArcAllocatorEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v18);
        v20 = v60;
        memcpy(&mut v19,&mut v20,0x108);
        v163 = *v106 as *mut u64;
        v60 = *(&mut v106[1] as *mut u32);
        if v60 != 0 {
          v55 = core::ptr::null_mut__;
          loop {
            v58 = (v106 as i64 + v55 as i64) as *mut u8;
            v8 = v58[0x68];
            v119 = (v8 as u64) as *mut u8;
            if v8 != 2 {
              v17 = *(&mut v58[0x20] as *mut *mut u64);
              v164 = *(&mut v58[0x28] as *mut *mut u64);
              v165 = *(&mut v58[0x30] as *mut *mut u64);
              v166 = *(&mut v58[0x38] as *mut u64);
              v114 = (v58[0x40] as u64) as *mut u64;
              v118 = *(&mut v58[0x10] as *mut *mut u64);
              v47 = *(&mut v58[0x48] as *mut i64);
              v192 = *(&mut v58[0x50] as *mut *mut u64);
              v45 = *(&mut v58[0x58] as *mut u64);
              v193 = *(&mut v58[0x60] as *mut u64);
              v108 = *(&mut v58[0x18] as *mut *mut u64);
            }
            v7 = v58[0x98];
            v112 = (v7 as u64) as *mut u64;
            if v7 != 2 {
              v58 = (v106 as i64 + v55 as i64) as *mut u8;
              v22 = *(&mut v58[0x78] as *mut i64);
              v168 = *(&mut v58[0x80] as *mut *mut u64);
              v14 = *(&mut v58[0x88] as *mut u64);
              v169 = *(&mut v58[0x90] as *mut u64);
              v116 = *(&mut v58[0x70] as *mut *mut i64);
            }
            v23._0_7_ = SUB87((v47 as u64) >> 8,0);
            v181._3_1_ = v47 as u8;
            v194 = SUB87((v192 as u64) >> 8,0);
            v23._7_1_ = SUB81(v192,0);
            v195._7_7_ = (v45 >> 8) as [u8; 7];
            v195[6] = v45 as u8;
            v197._0_7_ = ((v193 as u64) >> 8) as [u8; 7];
            v196[6] = v193 as u8;
            v46 = v17;
            v189 = v164;
            v190 = v165;
            v191 = v166;
            v21 = CONCAT44(v181,v18);
            v175 = v23._7_1_;
            v174 = v23._0_7_;
            v177 = v195[6];
            v176 = v194;
            v178 = v195._7_7_;
            v187._8_8_ = v168 as u64;
            v187._0_8_ = v22;
            v188._8_8_ = v169;
            v188._0_8_ = v14;
            v179 = v196[6];
            v180 = v197 as [u8; 7];
            if v55 == 0x1200 as *mut u64 {
              __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
            }
            *(&mut v26[v55 as i64] as *mut *mut u64) = v46;
            *((&mut v28 as i64 + v55 as i64) as *mut *mut u64) = v189;
            *(&mut v27[v55 as i64] as *mut *mut u64) = v190;
            *(&mut v29[v55 as i64] as *mut u64) = v191;
            *((&mut v30 as i64 + v55 as i64) as *mut u64) = v21;
            *(&mut v31[v55 as i64] as *mut u64) = CONCAT17(v175,v174);
            *(&mut v32[v55 as i64] as *mut u64) = CONCAT17(v177,v176);
            *(&mut v33[v55 as i64] as *mut u64) = CONCAT17(v179,v178);
            *(&mut v34[v55 as i64] as *mut u64) = v188._0_8_;
            *(&mut v35[v55 as i64] as *mut u64) = v188._8_8_;
            *((v111 as i64 + v55 as i64) as *mut *mut u64) = v118;
            *(&mut v36[v55 as i64] as *mut *mut u64) = v108;
            (&mut v37)[v55 as i64] = v114 as u8;
            *(&mut v38[v55 as i64] as *mut u64) = CONCAT71(v180,v179);
            v39[v55 as i64] = v8;
            *(&mut v40[v55 as i64] as *mut *mut i64) = v116;
            *(&mut v41[v55 as i64] as *mut u64) = v187._0_8_;
            *(&mut v42[v55 as i64] as *mut u64) = v187._8_8_;
            v117 = &mut v55[0x12];
            v43[v55 as i64] = v7;
            v55 = v117;
            if !(v60 as u64 * 0x90 - v117 as i64 != 0) {
              break;
            }
          }
        }
        v20 = v60;
        memcpy(&mut v18,&mut v20,0x1208);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8) as *mut u64;
        if v53 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101c30d8c */ panic!("kuna: unstructured goto to label_101c30d8c");
        }
        *v53 = 1;
        v53[1] = 1;
        v53[2] = 0;
        v53[3] = v163 as u64;
        memcpy(&mut v53[4],&mut v18,0x1208);
        memcpy(&mut v53[0x245],&mut v19,0x108);
        if v172 == v25 {
// label_101c2efdc:
          v108 = v172;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v25);
          v172 = v108;
        }
// label_101c2ec60:
        v171[v172 as i64] = v53 as u64;
        v172 = (v172 as i64 + 1) as *mut u64;
        if v24 == 0 {
          /* kuna: unstructured goto to label_101c2f05c */ panic!("kuna: unstructured goto to label_101c2f05c");
        }
      }
      if *v106 == 1 {
        v20 = 0;
        v24 = v105;
        __RNvXsp_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB5_8ArrayVecINtNtCs3D23YHuNlAj_7deltadb14fragment_index12AliasSummaryNtNtBX_5delta7DeltaIdEKj20_ENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v106[2]);
        v19 &= 0xffffffff00000000;
        __RNvXsp_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB5_8ArrayVecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBX_5delta7DeltaIdEKj20_ENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsf6Ugp14WWaS_9delta_app(&mut v19,&mut v106[0x243]);
        v105 = v106[1];
        memcpy(&mut v18,&mut v20,0x1208);
        memcpy(&mut v21,&mut v19,0xf08);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8) as *mut u64;
        if v53 != core::ptr::null_mut__ {
          *v53 = 1;
          v53[1] = 1;
          v53[2] = 1;
          v53[3] = v105;
          memcpy(&mut v53[4],&mut v18,0x1208);
          memcpy(&mut v53[0x245],&mut v21,0xf08);
          if v172 == v25 {
            /* kuna: unstructured goto to label_101c2efdc */ panic!("kuna: unstructured goto to label_101c2efdc");
          }
          /* kuna: unstructured goto to label_101c2ec60 */ panic!("kuna: unstructured goto to label_101c2ec60");
        }
        /* kuna: unstructured goto to label_101c30d8c */ panic!("kuna: unstructured goto to label_101c30d8c");
      }
      v3[0] = 1;
      v3[1] = 0;
      *(&mut v3[2] as *mut *mut i64) = &mut v106[1];
      v82 = *(&mut v106[0x243] as *mut u32) as u64;
      v105 = v24;
      if ((v44 - v24) as u64) < v82 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v44,v24,v82,8,0x10);
        v105 = v24;
      }
      v186 = ((v173 as u64) >> 0x38) as u8;
      v36._0_7_ = SUB87(v173,0);
      v185 = ((&mut v24 as u64) >> 0x20) as u32;
      v20 = &mut v24 as u32;
      v15._7_1_ = ((v105 as u64) >> 0x38) as u8;
      v15._0_7_ = SUB87(v105,0);
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_3rev3RevINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB1I_4seal14ObservedSealIdNtB1G_16StorageAllocatorEEEENCINvMs9_B2s_B2p_10reallocateNtNtB2u_9allocator12ArcAllocatorE0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB5e_8for_each4callINtNvMs9_B2s_IB2q_ppE10reallocate5VisitB3h_B3K_ENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB7c_3VecB6h_E14extend_trustedBN_E0E0ECsf6Ugp14WWaS_9delta_app(&mut v106[0x244],&mut (&mut v106[0x244])[v82],&mut v20);
      if !(v24 != 0) {
        break;
      }
    }
// label_101c2f05c:
    if v172 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101c30e00 */ panic!("kuna: unstructured goto to label_101c30e00");
    }
    v172 = (v172 as i64 + -1) as *mut u64;
    v159 = v171[v172 as i64] as *mut u64;
    v108 = v172;
    v53 = v171;
    if v44 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v173,v44 << 4,8);
      v108 = v172;
      v53 = v171;
    }
    while v108 != core::ptr::null_mut__ {
      v105 = *(*v53 as *mut i64);
      *(*v53 as *mut i64) = v105 + -1;
      LORelease();
      if v105 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1D_5delta7DeltaIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB1D_(v53);
      }
      v53 = &mut v53[1];
      v108 = (v108 as i64 + -1) as *mut u64;
    }
    v161 = v111;
    if v25 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v171,(v25 as i64) << 3,8);
    }
// label_101c2f0e4:
    v55 = v161; // branch-flip
    if a1[0xb] != 0 {
      v152 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[0xb]);
      v143 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[0xc]);
      v142 = a1[0xd];
      v108 = a1[0xe] as *mut u64;
      if v108 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c2f1ac */ panic!("kuna: unstructured goto to label_101c2f1ac");
      }
// label_101c2f110:
      v105 = *v162;
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,v108);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(v108,v105);
      v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v56 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105);
      if v108[1] != 0 { // branch-flip
        v111 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[1]) as *mut u64;
        v114 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[2]) as *mut u64;
        v163 = v108[3] as *mut u64;
        if v108[4] == 0 {
          /* kuna: unstructured goto to label_101c2f1c4 */ panic!("kuna: unstructured goto to label_101c2f1c4");
        }
// label_101c2f188:
        v116 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryNtB8_11BTreeNodeIdB1E_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v108[4]) as *mut i64;
        v105 = *v162;
      }
      else {
        v111 = core::ptr::null_mut__;
        if v108[4] != 0 {
          /* kuna: unstructured goto to label_101c2f188 */ panic!("kuna: unstructured goto to label_101c2f188");
        }
// label_101c2f1c4:
        v116 = core::ptr::null_mut__;
        v105 = *v162;
      }
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut v108[5]);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut v108[5],v105);
      v52 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v52 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v117 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryuNtB6_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v52) as *mut u64;
      if v108[6] != 0 { // branch-flip
        v118 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[6]) as *mut u64;
        v105 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[7]);
        v112 = v108[8] as *mut u64;
        if v108[9] == 0 {
          /* kuna: unstructured goto to label_101c2f270 */ panic!("kuna: unstructured goto to label_101c2f270");
        }
// label_101c2f23c:
        v119 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryuNtB8_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v108[9]) as *mut u8;
        v82 = v108[10];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v151 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      }
      else {
        v118 = core::ptr::null_mut__;
        if v108[9] != 0 {
          /* kuna: unstructured goto to label_101c2f23c */ panic!("kuna: unstructured goto to label_101c2f23c");
        }
// label_101c2f270:
        v119 = core::ptr::null_mut__;
        v82 = v108[10];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v151 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      }
      if v151 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30df4 */ panic!("kuna: unstructured goto to label_101c30df4");
      }
      *v151 = v56;
      v151[1] = v111 as u64;
      v151[2] = v114 as u64;
      v151[3] = v163 as u64;
      v151[4] = v116 as u64;
      v151[5] = v117 as u64;
      v151[6] = v118 as u64;
      v151[7] = v105;
      v151[8] = v112 as u64;
      v151[9] = v119 as u64;
      v151[10] = v82;
    }
    else {
      v152 = 0;
      v108 = a1[0xe] as *mut u64;
      if v108 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c2f110 */ panic!("kuna: unstructured goto to label_101c2f110");
      }
// label_101c2f1ac:
      v151 = core::ptr::null_mut__;
    }
    __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB12_5delta7DeltaIdENtNtB12_7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v17,&mut a1[0xf]);
    __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB12_5delta7DeltaIdENtNtB12_7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v22,&mut a1[0x19]);
    v105 = *v162;
    v108 = a1;
    if v105 == 0 {
      /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
    }
    v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut a1[0x14]);
    if v52 != 0 {
      /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
    }
    v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut a1[0x14],v105);
    v106 = *((SUB168(v9._0_16_,0) + 0x10) as *mut *mut i64);
    if v106 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
    }
    v111 = &mut v19;
    *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
    if *v106 == 1 {
      v60 = *(&mut v106[2] as *mut u32);
      v18 = v60;
      if 0x20 <= v60 {
        v18 = 0x20;
      }
      if v60 != 0 { // branch-flip
        v82 = (v18 << 5) as u64;
        v53 = &mut v23;
        v59 = (v106 as i64 + 0x21) as *mut u64;
        v56 = v92;
        loop {
          v5 = *((v59 as i64 + -1) as *mut u8);
          if v5 != 0x2 {
            v56 = *((v59 as i64 + -9) as *mut u64);
            v185 = ((*v59 as u64) >> 0x20) as u32;
            v20 = *v59 as u32;
            v15._0_7_ = SUB87(v59[1],0);
            v36._0_7_ = SUB87((*((v59 as i64 + 0xf) as *mut u64) as u64) >> 8,0);
            v15._7_1_ = *((v59 as i64 + 0xf) as *mut u64) as u8;
          }
          v19 = CONCAT44(v185,v20);
          v13._0_7_ = v15._0_7_;
          v182 = v36._0_7_;
          v13._7_1_ = v15._7_1_;
          *v53 = v56;
          *(&mut v53[1] as *mut u8) = v5;
          *((v53 as i64 + 9) as *mut u64) = v19;
          *((v53 as i64 + 0x11) as *mut u64) = CONCAT17(v15._7_1_,v15._0_7_);
          v53[3] = CONCAT71(v36._0_7_,v15._7_1_);
          v53 = &mut v53[4];
          v59 = &mut v59[4];
          v82 -= 0x20;
          if !(v82 != 0) {
            break;
          }
        }
      }
      else {
        v18 = 0;
      }
      v4 = *(&mut v106[0x83] as *mut u32);
      v60 = v4;
      if 0x20 <= v4 {
        v60 = 0x20;
      }
      v20 = 0;
      if v4 != 0 {
        v82 = (v60 << 5) as u64;
        v53 = &mut v15;
        v59 = (v106 as i64 + 0x429) as *mut u64;
        loop {
          v5 = *((v59 as i64 + -1) as *mut u8);
          if v5 == 0x2 {
            /* kuna: unstructured goto to label_101c2fa40 */ panic!("kuna: unstructured goto to label_101c2fa40");
          }
          *v53 = *((v59 as i64 + -9) as *mut u64);
          *(&mut v53[1] as *mut u8) = v5;
          v56 = v59[1];
          *((v53 as i64 + 9) as *mut u64) = *v59;
          *((v53 as i64 + 0x11) as *mut u64) = v56;
          v53[3] = *((v59 as i64 + 0xf) as *mut u64);
          v53 = &mut v53[4];
          v20 += 1;
          v59 = &mut v59[4];
          v82 -= 0x20;
          if !(v82 != 0) {
            break;
          }
        }
        v20 = v60;
      }
// label_101c2fa40:
      v105 = v106[1];
      memcpy(&mut v19,&mut v18,0x408);
      memcpy(&mut v21,&mut v20,0x408);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v150 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8) as *mut u64;
      if v150 != core::ptr::null_mut__ {
        *v150 = 1;
        v150[1] = 1;
        v150[2] = 1;
        v150[3] = v105;
        memcpy(&mut v150[4],&mut v19,0x408);
        memcpy(&mut v150[0x85],&mut v21,0x408);
        if a1[0x15] == 0 {
          /* kuna: unstructured goto to label_101c2fad4 */ panic!("kuna: unstructured goto to label_101c2fad4");
        }
// label_101c2f8c0:
        v149 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[0x15]);
        v141 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB8_5btree11BTreeNodeIdNtNtB1f_7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[0x16]);
        v140 = a1[0x17];
        v108 = a1[0x18] as *mut u64;
        v82 = v149;
        v56 = v141;
        /* kuna: unstructured goto to label_101c2f8d8 */ panic!("kuna: unstructured goto to label_101c2f8d8");
      }
      /* kuna: unstructured goto to label_101c30dd0 */ panic!("kuna: unstructured goto to label_101c30dd0");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x100,8) as *mut u64;
    if v53 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x100);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
    }
    v46 = 0x20 as *mut u64;
    v189 = v53;
    v190 = core::ptr::null_mut__;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x210,8) as *mut u64;
    if v53 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
    }
    v163 = &mut v45;
    v47 = 0x21;
    v192 = v53;
    *v53 = 0;
    v53[1] = v106 as u64;
    v161 = &mut v23;
    v45 = 1;
    v82 = v93;
    loop {
      loop {
        v107 = v45 - 1;
        v3 = &mut v192[v107 * 2] as *mut u32;
        v116 = *(&mut v3[2] as *mut *mut i64);
        if *v3 & 1 == 0 {
          break;
        }
        v60 = *(&mut v116[0x82] as *mut u32);
        v55 = (v190 as i64 - v60 as u64) as *mut u64;
        v54 = v190;
        v45 = v107;
        if v190 < ((v60 as u64) as *mut u64) {
          /* kuna: unstructured goto to label_101c30d64 */ panic!("kuna: unstructured goto to label_101c30d64");
        }
        v112 = &mut v189[v55 as i64];
        v54 = &mut v189[v190 as i64];
        v23._7_1_ = ((v54 as u64) >> 0x38) as u8;
        v23._0_7_ = SUB87(v54,0);
        v195[6] = ((&mut v46 as u64) >> 0x38) as u8;
        v194 = SUB87(&mut v46,0);
        v196[6] = ((v190 as u64) >> 0x38) as u8;
        v195._7_7_ = SUB87(v190,0);
        v197._7_1_ = 0;
        v197._0_7_ = 0;
        v190 = v55;
        if v60 != 0 {
          v105 = 0;
          v108 = (v60 as u64 * 8) as *mut u64;
          v55 = v112;
          loop {
            v181 = ((v55 as u64) >> 0x20) as u32;
            v18 = v55 as u32;
            v118 = *((v112 as i64 + v105) as *mut *mut u64);
            if v105 == 0x100 {
              __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
              v55 = CONCAT44(v181,v18) as *mut u64;
            }
            *((&mut v15 as i64 + v105) as *mut *mut u64) = v118;
            v105 += 8;
            if !(v108 as i64 - v105 != 0) {
              break;
            }
          }
          v112 = v54;
        }
        v181 = ((v112 as u64) >> 0x20) as u32;
        v18 = v112 as u32;
        __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBU_5btree9BTreeNodeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtBS_12ArcAllocatorEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v18);
        v20 = v60;
        memcpy(&mut v19,&mut v20,0x108);
        v114 = *v116 as *mut u64;
        v60 = *(&mut v116[1] as *mut u32);
        if v60 != 0 {
          v112 = (v60 as u64 * 0x20) as *mut u64;
          v116 = (v116 as i64 + 0x19) as *mut i64;
          v105 = 0x400;
          v119 = &mut v15 as *mut u8;
          loop {
            v8 = *((v116 as i64 + -1) as *mut u8);
            v118 = (v8 as u64) as *mut u64;
            if v8 != 2 {
              v108 = *((v116 as i64 + -9) as *mut *mut u64);
              v181 = ((*v116 as u64) >> 0x20) as u32;
              v18 = *v116 as u32;
              v23._0_7_ = SUB87(v116[1],0);
              v194 = SUB87((*((v116 as i64 + 0xf) as *mut u64) as u64) >> 8,0);
              v23._7_1_ = *((v116 as i64 + 0xf) as *mut u64) as u8;
            }
            v21 = CONCAT44(v181,v18);
            v174 = v23._0_7_;
            v176 = v194;
            v175 = v23._7_1_;
            if v105 == 0 {
              __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
            }
            *(v119 as *mut *mut u64) = v108;
            v119[8] = v8;
            *(&mut v119[9] as *mut u64) = v21;
            *(&mut v119[0x11] as *mut u64) = CONCAT17(v175,v174);
            *(&mut v119[0x18] as *mut u64) = CONCAT71(v176,v175);
            v119 = &mut v119[0x20];
            v105 -= 0x20;
            v116 = &mut v116[4];
            if !((v112 as i64 + v105) as *mut u8 != 0x400 as *mut u8) {
              break;
            }
          }
        }
        v20 = v60;
        memcpy(&mut v18,&mut v20,0x408);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8) as *mut u64;
        if v53 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101c30dd0 */ panic!("kuna: unstructured goto to label_101c30dd0");
        }
        *v53 = 1;
        v53[1] = 1;
        v53[2] = 0;
        v53[3] = v114 as u64;
        memcpy(&mut v53[4],&mut v18,0x408);
        memcpy(&mut v53[0x85],&mut v19,0x108);
        v82 = v94;
        if v190 == v46 {
// label_101c2f800:
          v108 = v190;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v46);
          v82 = v97;
          v190 = v108;
        }
// label_101c2f41c:
        v189[v190 as i64] = v53 as u64;
        v55 = (v190 as i64 + 1) as *mut u64;
        v108 = v190;
        v190 = v55;
        if v45 == 0 {
          /* kuna: unstructured goto to label_101c2f828 */ panic!("kuna: unstructured goto to label_101c2f828");
        }
      }
      if *v116 == 1 {
        v60 = *(&mut v116[2] as *mut u32);
        v18 = v60;
        if 0x20 <= v60 {
          v18 = 0x20;
        }
        if v60 != 0 { // branch-flip
          v65 = (v18 << 5) as u64;
          v53 = (v116 as i64 + 0x21) as *mut u64;
          v108 = v161;
          loop {
            v8 = *((v53 as i64 + -1) as *mut u8);
            if v8 != 2 {
              v82 = *((v53 as i64 + -9) as *mut u64);
              v185 = ((*v53 as u64) >> 0x20) as u32;
              v20 = *v53 as u32;
              v15._0_7_ = SUB87(v53[1],0);
              v36._0_7_ = SUB87((*((v53 as i64 + 0xf) as *mut u64) as u64) >> 8,0);
              v15._7_1_ = *((v53 as i64 + 0xf) as *mut u64) as u8;
            }
            v19 = CONCAT44(v185,v20);
            v13._0_7_ = v15._0_7_;
            v182 = v36._0_7_;
            v13._7_1_ = v15._7_1_;
            *v108 = v82;
            *(&mut v108[1] as *mut u8) = v8;
            *((v108 as i64 + 9) as *mut u64) = v19;
            *((v108 as i64 + 0x11) as *mut u64) = CONCAT17(v15._7_1_,v15._0_7_);
            v108[3] = CONCAT71(v36._0_7_,v15._7_1_);
            v108 = &mut v108[4];
            v53 = &mut v53[4];
            v65 -= 0x20;
            if !(v65 != 0) {
              break;
            }
          }
        }
        else {
          v18 = 0;
        }
        v20 = *(&mut v116[0x83] as *mut u32);
        v60 = v20;
        if 0x20 <= v20 {
          v60 = 0x20;
        }
        if v20 != 0 {
          v20 = 0;
          v82 = (v60 << 5) as u64;
          v53 = (v116 as i64 + 0x429) as *mut u64;
          v58 = &mut v15 as *mut u8;
          loop {
            v8 = *((v53 as i64 + -1) as *mut u8);
            if v8 == 2 {
              /* kuna: unstructured goto to label_101c2f774 */ panic!("kuna: unstructured goto to label_101c2f774");
            }
            *(v58 as *mut u64) = *((v53 as i64 + -9) as *mut u64);
            v58[8] = v8;
            v56 = v53[1];
            *(&mut v58[9] as *mut u64) = *v53;
            *(&mut v58[0x11] as *mut u64) = v56;
            *(&mut v58[0x18] as *mut u64) = *((v53 as i64 + 0xf) as *mut u64);
            v58 = &mut v58[0x20];
            v20 += 1;
            v53 = &mut v53[4];
            v82 -= 0x20;
            if !(v82 != 0) {
              break;
            }
          }
          v20 = v60;
        }
// label_101c2f774:
        v112 = v116[1] as *mut u64;
        v45 = v107;
        memcpy(&mut v19,&mut v18,0x408);
        memcpy(&mut v21,&mut v20,0x408);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8) as *mut u64;
        if v53 != core::ptr::null_mut__ {
          *v53 = 1;
          v53[1] = 1;
          v53[2] = 1;
          v53[3] = v112 as u64;
          memcpy(&mut v53[4],&mut v19,0x408);
          memcpy(&mut v53[0x85],&mut v21,0x408);
          v82 = v96;
          if v190 == v46 {
            /* kuna: unstructured goto to label_101c2f800 */ panic!("kuna: unstructured goto to label_101c2f800");
          }
          /* kuna: unstructured goto to label_101c2f41c */ panic!("kuna: unstructured goto to label_101c2f41c");
        }
        /* kuna: unstructured goto to label_101c30dd0 */ panic!("kuna: unstructured goto to label_101c30dd0");
      }
      v3[0] = 1;
      v3[1] = 0;
      *(&mut v3[2] as *mut *mut i64) = &mut v116[1];
      v107 = *(&mut v116[0x83] as *mut u32) as u64;
      v82 = v45;
      if v47 - v45 < v107 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v47,v45,v107,8,0x10);
        v82 = v45;
      }
      v186 = ((v192 as u64) >> 0x38) as u8;
      v36._0_7_ = SUB87(v192,0);
      v185 = ((v163 as u64) >> 0x20) as u32;
      v20 = v163 as u32;
      v15._7_1_ = (v82 >> 0x38) as u8;
      v15._0_7_ = SUB87(v82,0);
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_3rev3RevINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB1I_4seal14ObservedSealIdNtB1G_16StorageAllocatorEEEENCINvMs9_B2s_B2p_10reallocateNtNtB2u_9allocator12ArcAllocatorE0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB5e_8for_each4callINtNvMs9_B2s_IB2q_ppE10reallocate5VisitB3h_B3K_ENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB7c_3VecB6h_E14extend_trustedBN_E0E0ECsf6Ugp14WWaS_9delta_app(&mut v116[0x84],&mut (&mut v116[0x84])[v107],&mut v20);
      v82 = v95;
      if !(v45 != 0) {
        break;
      }
    }
// label_101c2f828:
    v117 = 0x1 as *mut u64;
    if v190 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101c30e00 */ panic!("kuna: unstructured goto to label_101c30e00");
    }
    v190 = (v190 as i64 + -1) as *mut u64;
    v150 = v189[v190 as i64] as *mut u64;
    v108 = v190;
    v53 = v189;
    if v47 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v47 << 4,8);
      v108 = v190;
      v53 = v189;
    }
    while v108 != core::ptr::null_mut__ {
      v105 = *(*v53 as *mut i64);
      *(*v53 as *mut i64) = v105 + -1;
      LORelease();
      if v105 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1C_(v53);
      }
      v53 = &mut v53[1];
      v108 = (v108 as i64 + -1) as *mut u64;
    }
    if v46 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v189,(v46 as i64) << 3,8);
    }
    if a1[0x15] != 0 {
      /* kuna: unstructured goto to label_101c2f8c0 */ panic!("kuna: unstructured goto to label_101c2f8c0");
    }
// label_101c2fad4:
    v149 = 0;
    v108 = a1[0x18] as *mut u64;
    v82 = v149;
    v56 = v141;
// label_101c2f8d8:
    v55 = v161; // branch-flip
    if v108 != core::ptr::null_mut__ {
      v105 = *v162;
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,v108);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(v108,v105);
      v52 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v52 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v111 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v52) as *mut u64;
      if v108[1] != 0 { // branch-flip
        v112 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[1]) as *mut u64;
        v105 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v108[2]);
        v114 = v108[3] as *mut u64;
        if v108[4] == 0 {
          /* kuna: unstructured goto to label_101c2f96c */ panic!("kuna: unstructured goto to label_101c2f96c");
        }
// label_101c2f950:
        v56 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryNtB8_11BTreeNodeIdB1E_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v108[4]);
      }
      else {
        v112 = core::ptr::null_mut__;
        if v108[4] != 0 {
          /* kuna: unstructured goto to label_101c2f950 */ panic!("kuna: unstructured goto to label_101c2f950");
        }
// label_101c2f96c:
        v56 = 0;
      }
      __RINvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB6_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB8_5btree11BTreeNodeIdNtNtB1h_7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v20,&mut v108[5]);
      v108 = v108[10] as *mut u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v148 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      if v148 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30df4 */ panic!("kuna: unstructured goto to label_101c30df4");
      }
      *v148 = v111 as u64;
      v148[1] = v112 as u64;
      v148[2] = v105;
      v148[3] = v114 as u64;
      v148[4] = v56;
      v148[5] = CONCAT44(v185,v20);
      v148[6] = CONCAT17(v15._7_1_,v15._0_7_);
      v148[7] = CONCAT17(v186,v36._0_7_);
      v148[8] = v26._0_8_;
      v148[9] = v28;
      v148[10] = v108 as u64;
      v105 = *v162;
      if v105 != 0 {
        /* kuna: unstructured goto to label_101c2faf4 */ panic!("kuna: unstructured goto to label_101c2faf4");
      }
// label_101c30ba0:
      v161 = v55;
      v134 = v12;
      v133 = v110;
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107dd69ec,0x1c,0x1095f1420);
// label_101c30bb8:
      v110 = 0;
      v58 = &mut v119[0x48];
      v105 = *(v58 as *mut i64);
      v56 = v138;
      v57 = v139;
      v116 = v162;
      v12 = v129;
// label_101c30bcc:
      if v105 != 0 { // branch-flip
        v113 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryuNtB8_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(v58);
        v115 = *(&mut v119[0x50] as *mut u64);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
        v12 = v129;
      }
      else {
        v113 = 0;
        v115 = *(&mut v119[0x50] as *mut u64);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
      }
      if v59 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30df4 */ panic!("kuna: unstructured goto to label_101c30df4");
      }
      *v59 = v117 as u64;
      v59[1] = v118 as u64;
      v59[2] = v160 as u64;
      v59[3] = v130;
      v59[4] = v161 as u64;
      v59[5] = v108 as u64;
      v59[6] = v110;
      v59[7] = v12;
      v59[8] = v128;
      v59[9] = v113;
      v59[10] = v115;
    }
    else {
      v148 = core::ptr::null_mut__;
      v105 = *v162;
      v141 = v56;
      v149 = v82;
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
// label_101c2faf4:
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut a1[0x1e]);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut a1[0x1e],v105);
      v106 = *((SUB168(v9._0_16_,0) + 0x10) as *mut *mut i64);
      if v106 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      if *v106 == 1 {
        v4 = *(&mut v106[2] as *mut u32);
        v60 = v4;
        if 0x20 <= v4 {
          v60 = 0x20;
        }
        if v4 != 0 { // branch-flip
          v108 = &mut v23;
          v63 = &mut v106[7];
          v82 = (v60 * 0x28) as u64;
          loop {
            v5 = *(v63 as *mut u8);
            if v5 != 0x2 {
              v185 = ((v63[-4] as u64) >> 0x20) as u32;
              v20 = v63[-4] as u32;
              v15._7_1_ = ((v63[-3] as u64) >> 0x38) as u8;
              v15._0_7_ = SUB87(v63[-3],0);
              v26._0_8_ = v63[-1] as u64;
              v186 = ((v63[-2] as u64) >> 0x38) as u8;
              v36._0_7_ = SUB87(v63[-2],0);
            }
            v19 = CONCAT44(v185,v20);
            v13._7_1_ = v15._7_1_;
            v13._0_7_ = v15._0_7_;
            v183 = v186;
            v182 = v36._0_7_;
            v184 = v26._0_8_ as u64;
            *v108 = v19;
            v108[1] = CONCAT17(v15._7_1_,v15._0_7_);
            v108[2] = CONCAT17(v186,v36._0_7_);
            v108[3] = v26._0_8_ as u64;
            *(&mut v108[4] as *mut u8) = v5;
            v108 = &mut v108[5];
            v63 = &mut v63[5];
            v82 -= 0x28;
            if !(v82 != 0) {
              break;
            }
          }
          v18 = (((v60 * 0x28) as u64 - 0x28) / 0x28) as i32 + 1;
          v4 = *(&mut v106[0xa3] as *mut u32);
          v60 = v4;
          if 0x20 <= v4 {
            v60 = 0x20;
          }
          if v4 == 0 {
            /* kuna: unstructured goto to label_101c30188 */ panic!("kuna: unstructured goto to label_101c30188");
          }
// label_101c30110:
          v63 = &mut v15;
          v64 = &mut v106[0xa8];
          v82 = (v60 * 0x28) as u64;
          loop {
            v6 = *(v64 as *mut u8);
            v105 = v64[-3];
            *v63 = v64[-4];
            v63[1] = v105;
            v105 = v64[-1];
            v63[2] = v64[-2];
            v63[3] = v105;
            *(&mut v63[4] as *mut u8) = v6;
            v63 = &mut v63[5];
            v64 = &mut v64[5];
            v82 -= 0x28;
            if !(v82 != 0) {
              break;
            }
          }
          v20 = (((v60 * 0x28) as u64 - 0x28) / 0x28) as i32 + 1;
        }
        else {
          v18 = 0;
          v4 = *(&mut v106[0xa3] as *mut u32);
          v60 = v4;
          if 0x20 <= v4 {
            v60 = 0x20;
          }
          if v4 != 0 {
            /* kuna: unstructured goto to label_101c30110 */ panic!("kuna: unstructured goto to label_101c30110");
          }
// label_101c30188:
          v20 = 0;
        }
        v82 = v106[1];
        memcpy(&mut v19,&mut v18,0x508);
        memcpy(&mut v21,&mut v20,0x508);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut u64;
        if v57 != core::ptr::null_mut__ {
          *v57 = 1;
          v57[1] = 1;
          v57[2] = 1;
          v57[3] = v82;
          memcpy(&mut v57[4],&mut v19,0x508);
          memcpy(&mut v57[0xa5],&mut v21,0x508);
          v137 = v73;
          v136 = v81;
          if a1[0x1f] != 0 {
            /* kuna: unstructured goto to label_101c3021c */ panic!("kuna: unstructured goto to label_101c3021c");
          }
// label_101c300d0:
          v56 = 0;
          v163 = a1[0x22] as *mut u64;
          /* kuna: unstructured goto to label_101c300d8 */ panic!("kuna: unstructured goto to label_101c300d8");
        }
        /* kuna: unstructured goto to label_101c30ddc */ panic!("kuna: unstructured goto to label_101c30ddc");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x100,8) as *mut u64;
      if v53 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x100);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
      }
      v46 = 0x20 as *mut u64;
      v189 = v53;
      v190 = core::ptr::null_mut__;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x210,8) as *mut u64;
      if v53 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
      }
      v47 = 0x21;
      v192 = v53;
      v161 = &mut v23;
      *v53 = 0;
      v53[1] = v106 as u64;
      v117 = &mut v15;
      v116 = 0x1 as *mut i64;
      v45 = 1;
      loop {
        loop {
          v82 = v45 - 1;
          v3 = &mut v192[v82 * 2] as *mut u32;
          v119 = *(&mut v3[2] as *mut *mut u8);
          if *v3 & 1 == 0 {
            break;
          }
          v60 = *(&mut v119[0x510] as *mut u32);
          v55 = (v190 as i64 - v60 as u64) as *mut u64;
          v54 = v190;
          v45 = v82;
          if v190 < ((v60 as u64) as *mut u64) {
            /* kuna: unstructured goto to label_101c30d64 */ panic!("kuna: unstructured goto to label_101c30d64");
          }
          v108 = &mut v189[v55 as i64];
          v112 = &mut v189[v190 as i64];
          v23._7_1_ = ((v112 as u64) >> 0x38) as u8;
          v23._0_7_ = SUB87(v112,0);
          v195[6] = ((&mut v46 as u64) >> 0x38) as u8;
          v194 = SUB87(&mut v46,0);
          v196[6] = ((v190 as u64) >> 0x38) as u8;
          v195._7_7_ = SUB87(v190,0);
          v197._7_1_ = 0;
          v197._0_7_ = 0;
          v190 = v55;
          if v60 != 0 {
            v114 = core::ptr::null_mut__;
            v55 = v108;
            loop {
              v181 = ((v55 as u64) >> 0x20) as u32;
              v18 = v55 as u32;
              v56 = *((v108 as i64 + v114 as i64) as *mut u64);
              if v114 == 0x100 as *mut u64 {
                __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
                v55 = CONCAT44(v181,v18) as *mut u64;
              }
              *((v117 as i64 + v114 as i64) as *mut u64) = v56;
              v114 = &mut v114[1];
              if !(v60 as u64 * 8 - v114 as i64 != 0) {
                break;
              }
            }
            v108 = v112;
          }
          v181 = ((v108 as u64) >> 0x20) as u32;
          v18 = v108 as u32;
          __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBU_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB2c_5delta7DeltaIdENtBS_12ArcAllocatorEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v18);
          v20 = v60;
          memcpy(&mut v19,&mut v20,0x108);
          v118 = *(v119 as *mut *mut u64);
          v60 = *(&mut v119[8] as *mut u32);
          if v60 != 0 {
            v112 = (v60 as u64 * 0x28) as *mut u64;
            v119 = &mut v119[0x30];
            v105 = 0x500;
            v114 = v117;
            loop {
              v8 = *v119;
              if v8 != 2 {
                v181 = ((*(&mut v119[-0x20] as *mut u64) as u64) >> 0x20) as u32;
                v18 = *(&mut v119[-0x20] as *mut u64) as u32;
                v23._7_1_ = ((*(&mut v119[-0x18] as *mut u64) as u64) >> 0x38) as u8;
                v23._0_7_ = SUB87(*(&mut v119[-0x18] as *mut u64),0);
                v195[6] = ((*(&mut v119[-0x10] as *mut u64) as u64) >> 0x38) as u8;
                v194 = SUB87(*(&mut v119[-0x10] as *mut u64),0);
                v196[6] = ((*(&mut v119[-8] as *mut u64) as u64) >> 0x38) as u8;
                v195._7_7_ = *(&mut v119[-8] as *mut u64) as [u8; 7];
              }
              v21 = CONCAT44(v181,v18);
              v175 = v23._7_1_;
              v174 = v23._0_7_;
              v179 = v196[6];
              v178 = v195._7_7_;
              v177 = v195[6];
              v176 = v194;
              if v105 == 0 {
                __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
              }
              *v114 = v21;
              v114[1] = CONCAT17(v175,v174);
              v114[2] = CONCAT17(v177,v176);
              v114[3] = CONCAT17(v179,v178);
              *(&mut v114[4] as *mut u8) = v8;
              v114 = &mut v114[5];
              v105 -= 0x28;
              v119 = &mut v119[0x28];
              if !((v112 as i64 + v105) as *mut u8 != 0x500 as *mut u8) {
                break;
              }
            }
          }
          v20 = v60;
          memcpy(&mut v18,&mut v20,0x508);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut u64;
          if v53 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101c30ddc */ panic!("kuna: unstructured goto to label_101c30ddc");
          }
          *v53 = 1;
          v53[1] = 1;
          v53[2] = 0;
          v53[3] = v118 as u64;
          memcpy(&mut v53[4],&mut v18,0x508);
          memcpy(&mut v53[0xa5],&mut v19,0x108);
          v137 = v66;
          v136 = v74;
          if v190 == v46 {
// label_101c30010:
            v108 = v190;
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v46);
            v137 = v69;
            v136 = v77;
            v190 = v108;
          }
// label_101c2fc30:
          v189[v190 as i64] = v53 as u64;
          v190 = (v190 as i64 + 1) as *mut u64;
          if v45 == 0 {
            /* kuna: unstructured goto to label_101c30038 */ panic!("kuna: unstructured goto to label_101c30038");
          }
        }
        if *(v119 as *mut i64) == 1 {
          v4 = *(&mut v119[0x10] as *mut u32);
          v60 = v4;
          if 0x20 <= v4 {
            v60 = 0x20;
          }
          if v4 != 0 { // branch-flip
            v58 = &mut v119[0x38];
            v107 = (v60 * 0x28) as u64;
            v108 = v161;
            loop {
              v8 = *v58;
              if v8 != 2 {
                v185 = ((*(&mut v58[-0x20] as *mut u64) as u64) >> 0x20) as u32;
                v20 = *(&mut v58[-0x20] as *mut u64) as u32;
                v15._7_1_ = ((*(&mut v58[-0x18] as *mut u64) as u64) >> 0x38) as u8;
                v15._0_7_ = SUB87(*(&mut v58[-0x18] as *mut u64),0);
                v26._0_8_ = *(&mut v58[-8] as *mut [u8; 8]);
                v186 = ((*(&mut v58[-0x10] as *mut u64) as u64) >> 0x38) as u8;
                v36._0_7_ = SUB87(*(&mut v58[-0x10] as *mut u64),0);
              }
              v19 = CONCAT44(v185,v20);
              v13._7_1_ = v15._7_1_;
              v13._0_7_ = v15._0_7_;
              v183 = v186;
              v182 = v36._0_7_;
              v184 = v26._0_8_ as u64;
              *v108 = v19;
              v108[1] = CONCAT17(v15._7_1_,v15._0_7_);
              v108[2] = CONCAT17(v186,v36._0_7_);
              v108[3] = v26._0_8_ as u64;
              *(&mut v108[4] as *mut u8) = v8;
              v108 = &mut v108[5];
              v58 = &mut v58[0x28];
              v107 -= 0x28;
              if !(v107 != 0) {
                break;
              }
            }
            v18 = (((v60 * 0x28) as u64 - 0x28) / 0x28) as i32 + 1;
            v4 = *(&mut v119[0x518] as *mut u32);
            v60 = v4;
            if 0x20 <= v4 {
              v60 = 0x20;
            }
            if v4 == 0 {
              /* kuna: unstructured goto to label_101c2ff80 */ panic!("kuna: unstructured goto to label_101c2ff80");
            }
// label_101c2ff10:
            v58 = &mut v119[0x540];
            v107 = (v60 * 0x28) as u64;
            v108 = v117;
            loop {
              v8 = *v58;
              v65 = *(&mut v58[-0x18] as *mut u64);
              *v108 = *(&mut v58[-0x20] as *mut u64);
              v108[1] = v65;
              v65 = *(&mut v58[-8] as *mut u64);
              v108[2] = *(&mut v58[-0x10] as *mut u64);
              v108[3] = v65;
              *(&mut v108[4] as *mut u8) = v8;
              v108 = &mut v108[5];
              v58 = &mut v58[0x28];
              v107 -= 0x28;
              if !(v107 != 0) {
                break;
              }
            }
            v20 = (((v60 * 0x28) as u64 - 0x28) / 0x28) as i32 + 1;
          }
          else {
            v18 = 0;
            v4 = *(&mut v119[0x518] as *mut u32);
            v60 = v4;
            if 0x20 <= v4 {
              v60 = 0x20;
            }
            if v4 != 0 {
              /* kuna: unstructured goto to label_101c2ff10 */ panic!("kuna: unstructured goto to label_101c2ff10");
            }
// label_101c2ff80:
            v20 = 0;
          }
          v56 = *(&mut v119[8] as *mut u64);
          v45 = v82;
          memcpy(&mut v19,&mut v18,0x508);
          memcpy(&mut v21,&mut v20,0x508);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut u64;
          if v53 != core::ptr::null_mut__ {
            *v53 = 1;
            v53[1] = 1;
            v53[2] = 1;
            v53[3] = v56;
            memcpy(&mut v53[4],&mut v19,0x508);
            memcpy(&mut v53[0xa5],&mut v21,0x508);
            v137 = v68;
            v136 = v76;
            if v190 == v46 {
              /* kuna: unstructured goto to label_101c30010 */ panic!("kuna: unstructured goto to label_101c30010");
            }
            /* kuna: unstructured goto to label_101c2fc30 */ panic!("kuna: unstructured goto to label_101c2fc30");
          }
          /* kuna: unstructured goto to label_101c30ddc */ panic!("kuna: unstructured goto to label_101c30ddc");
        }
        v3[0] = 1;
        v3[1] = 0;
        *(&mut v3[2] as *mut *mut u8) = &mut v119[8];
        v107 = *(&mut v119[0x518] as *mut u32) as u64;
        v82 = v45;
        if v47 - v45 < v107 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v47,v45,v107,8,0x10);
          v82 = v45;
        }
        v186 = ((v192 as u64) >> 0x38) as u8;
        v36._0_7_ = SUB87(v192,0);
        v185 = ((&mut v45 as u64) >> 0x20) as u32;
        v20 = &mut v45 as u32;
        v15._7_1_ = (v82 >> 0x38) as u8;
        v15._0_7_ = SUB87(v82,0);
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_3rev3RevINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB1I_4seal14ObservedSealIdNtB1G_16StorageAllocatorEEEENCINvMs9_B2s_B2p_10reallocateNtNtB2u_9allocator12ArcAllocatorE0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB5e_8for_each4callINtNvMs9_B2s_IB2q_ppE10reallocate5VisitB3h_B3K_ENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB7c_3VecB6h_E14extend_trustedBN_E0E0ECsf6Ugp14WWaS_9delta_app(&mut v119[0x520],&mut (&mut v119[0x520])[v107 * 8],&mut v20);
        v137 = v67;
        v136 = v75;
        if !(v45 != 0) {
          break;
        }
      }
// label_101c30038:
      if v190 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30e00 */ panic!("kuna: unstructured goto to label_101c30e00");
      }
      v190 = (v190 as i64 + -1) as *mut u64;
      v57 = v189[v190 as i64] as *mut u64;
      v108 = v190;
      v53 = v189;
      if v47 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v47 << 4,8);
        v137 = v70;
        v136 = v78;
        v108 = v190;
        v53 = v189;
      }
      while v108 != core::ptr::null_mut__ {
        v105 = *(*v53 as *mut i64);
        *(*v53 as *mut i64) = v105 + -1;
        LORelease();
        if v105 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(v53);
          v137 = v71;
          v136 = v79;
        }
        v53 = &mut v53[1];
        v108 = (v108 as i64 + -1) as *mut u64;
      }
      if v46 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v189,(v46 as i64) << 3,8);
        v137 = v72;
        v136 = v80;
      }
      v111 = v57;
      if a1[0x1f] == 0 {
        /* kuna: unstructured goto to label_101c300d0 */ panic!("kuna: unstructured goto to label_101c300d0");
      }
// label_101c3021c:
      v56 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[0x1f]);
      v137 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1g_5delta7DeltaIdENtNtB8_5btree11BTreeNodeIdNtNtB1g_7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut a1[0x20]);
      v136 = a1[0x21];
      v163 = a1[0x22] as *mut u64;
// label_101c300d8:
      if v163 == core::ptr::null_mut__ {
        v53 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_101c30c70 */ panic!("kuna: unstructured goto to label_101c30c70");
      }
      v105 = *v162;
      v108 = v57;
      v55 = v161;
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,v163);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(v163,v105);
      v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      v133 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105);
      if v163[1] != 0 { // branch-flip
        v135 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v163[1]);
        v132 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v163[2]);
        v131 = v163[3];
        if v163[4] == 0 {
          /* kuna: unstructured goto to label_101c302dc */ panic!("kuna: unstructured goto to label_101c302dc");
        }
// label_101c302b4:
        v134 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryNtB8_11BTreeNodeIdB1E_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v163[4]);
        v105 = *v162;
        v110 = v133;
        v12 = v134;
      }
      else {
        v135 = 0;
        if v163[4] != 0 {
          /* kuna: unstructured goto to label_101c302b4 */ panic!("kuna: unstructured goto to label_101c302b4");
        }
// label_101c302dc:
        v134 = 0;
        v105 = *v162;
        v110 = v133;
        v12 = v134;
      }
      v111 = &mut v163[4];
      if v105 == 0 {
        /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
      }
      v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut v163[5]);
      if v52 != 0 {
        /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
      }
      v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut v163[5],v105);
      v106 = *((SUB168(v9._0_16_,0) + 0x10) as *mut *mut i64);
      if v106 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
      }
      *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
      if *v106 != 1 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x100,8) as *mut u64;
        if v53 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101c30e18 */ panic!("kuna: unstructured goto to label_101c30e18");
        }
        v46 = 0x20 as *mut u64;
        v189 = v53;
        v190 = core::ptr::null_mut__;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x210,8) as *mut u64;
        if v53 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
        }
        v47 = 0x21;
        v192 = v53;
        v161 = &mut v45;
        v160 = &mut v23;
        *v53 = 0;
        v53[1] = v106 as u64;
        v45 = 1;
        loop {
          loop {
            v82 = v45 - 1;
            v3 = &mut v192[v82 * 2] as *mut u32;
            v106 = *(&mut v3[2] as *mut *mut i64);
            if *v3 & 1 == 0 {
              break;
            }
            v60 = *(&mut v106[0xc2] as *mut u32);
            v55 = (v190 as i64 - v60 as u64) as *mut u64;
            v54 = v190;
            v45 = v82;
            if v190 < ((v60 as u64) as *mut u64) {
              /* kuna: unstructured goto to label_101c30d64 */ panic!("kuna: unstructured goto to label_101c30d64");
            }
            v53 = &mut v189[v55 as i64];
            v59 = &mut v189[v190 as i64];
            v23._7_1_ = ((v59 as u64) >> 0x38) as u8;
            v23._0_7_ = SUB87(v59,0);
            v195[6] = ((&mut v46 as u64) >> 0x38) as u8;
            v194 = SUB87(&mut v46,0);
            v196[6] = ((v190 as u64) >> 0x38) as u8;
            v195._7_7_ = SUB87(v190,0);
            v197._7_1_ = 0;
            v197._0_7_ = 0;
            v190 = v55;
            if v60 != 0 {
              v114 = core::ptr::null_mut__;
              v10 = v53;
              loop {
                v181 = ((v10 as u64) >> 0x20) as u32;
                v18 = v10 as u32;
                v116 = *((v53 as i64 + v114 as i64) as *mut *mut i64);
                if v114 == 0x100 as *mut u64 {
                  __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
                  v10 = CONCAT44(v181,v18) as *mut u64;
                }
                *((&mut v15 as i64 + v114 as i64) as *mut *mut i64) = v116;
                v114 = &mut v114[1];
                if !(v60 as u64 * 8 - v114 as i64 != 0) {
                  break;
                }
              }
              v53 = v59;
            }
            v181 = ((v53 as u64) >> 0x20) as u32;
            v18 = v53 as u32;
            __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBU_5btree9BTreeNodeINtNtBU_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB2R_5delta7DeltaIdENtB1M_11BTreeNodeIdENtBS_12ArcAllocatorEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v18);
            v20 = v60;
            memcpy(&mut v19,&mut v20,0x108);
            v105 = *v106;
            v60 = *(&mut v106[1] as *mut u32);
            if v60 != 0 {
              v118 = 0x600 as *mut u64;
              v116 = &mut v15;
              v63 = &mut v106[3];
              loop {
                v114 = &mut v63[-1] as *mut u64;
                v117 = *v114 as *mut u64;
                v5 = *(&mut v63[4] as *mut u8);
                if v5 != 0x2 {
                  v181 = ((*v63 as u64) >> 0x20) as u32;
                  v18 = *v63 as u32;
                  v23._7_1_ = ((v63[1] as u64) >> 0x38) as u8;
                  v23._0_7_ = SUB87(v63[1],0);
                  v195[6] = ((v63[2] as u64) >> 0x38) as u8;
                  v194 = SUB87(v63[2],0);
                  v196[6] = ((v63[3] as u64) >> 0x38) as u8;
                  v195._7_7_ = v63[3] as [u8; 7];
                }
                v21 = CONCAT44(v181,v18);
                v175 = v23._7_1_;
                v174 = v23._0_7_;
                v179 = v196[6];
                v178 = v195._7_7_;
                v177 = v195[6];
                v176 = v194;
                if v118 == core::ptr::null_mut__ {
                  __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
                }
                *v116 = v117 as i64;
                v116[1] = v21;
                v116[2] = CONCAT17(v175,v174);
                v116[3] = CONCAT17(v177,v176);
                v116[4] = CONCAT17(v179,v178);
                *(&mut v116[5] as *mut u8) = v5;
                v116 = &mut v116[6];
                v118 = &mut v118[-6];
                v64 = &mut v63[6];
                v1 = &mut v63[5];
                v63 = v64;
                if !(v1 != &mut v106[v60 as u64 * 6 + 2]) {
                  break;
                }
              }
            }
            v20 = v60;
            memcpy(&mut v18,&mut v20,0x608);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut u64;
            if v53 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_101c30d74 */ panic!("kuna: unstructured goto to label_101c30d74");
            }
            *v53 = 1;
            v53[1] = 1;
            v53[2] = 0;
            v53[3] = v105;
            memcpy(&mut v53[4],&mut v18,0x608);
            memcpy(&mut v53[0xc5],&mut v19,0x108);
            if v190 == v46 {
// label_101c30854:
              v55 = v190;
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v46);
              v190 = v55;
            }
// label_101c30434:
            v189[v190 as i64] = v53 as u64;
            v190 = (v190 as i64 + 1) as *mut u64;
            if v45 == 0 {
              /* kuna: unstructured goto to label_101c3087c */ panic!("kuna: unstructured goto to label_101c3087c");
            }
          }
          if *v106 == 1 {
            v4 = *(&mut v106[2] as *mut u32);
            v60 = v4;
            if 0x20 <= v4 {
              v60 = 0x20;
            }
            if v4 != 0 { // branch-flip
              v63 = &mut v106[4];
              v55 = v160;
              loop {
                v8 = *(&mut v63[4] as *mut u8);
                if v8 != 2 {
                  v185 = ((*v63 as u64) >> 0x20) as u32;
                  v20 = *v63 as u32;
                  v15._7_1_ = ((v63[1] as u64) >> 0x38) as u8;
                  v15._0_7_ = SUB87(v63[1],0);
                  v26._0_8_ = v63[3] as u64;
                  v186 = ((v63[2] as u64) >> 0x38) as u8;
                  v36._0_7_ = SUB87(v63[2],0);
                }
                v19 = CONCAT44(v185,v20);
                v13._7_1_ = v15._7_1_;
                v13._0_7_ = v15._0_7_;
                v183 = v186;
                v182 = v36._0_7_;
                v184 = v26._0_8_ as u64;
                *v55 = v63[-1];
                v55[1] = v19;
                v55[2] = CONCAT17(v15._7_1_,v15._0_7_);
                v55[3] = CONCAT17(v186,v36._0_7_);
                v55[4] = v26._0_8_ as u64;
                *(&mut v55[5] as *mut u8) = v8;
                v55 = &mut v55[6];
                v64 = &mut v63[6];
                v1 = &mut v63[5];
                v63 = v64;
                if !(v1 != (v106 as i64 + (v60 * 0x30) as u64 + 0x18) as *mut i64) {
                  break;
                }
              }
              v18 = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
              v4 = *(&mut v106[0xc3] as *mut u32);
              v60 = v4;
              if 0x20 <= v4 {
                v60 = 0x20;
              }
              if v4 == 0 {
                /* kuna: unstructured goto to label_101c307c4 */ panic!("kuna: unstructured goto to label_101c307c4");
              }
// label_101c30748:
              v63 = &mut v106[0xc4];
              v107 = (v60 * 0x30) as u64;
              v64 = &mut v15;
              loop {
                v6 = *(&mut v63[5] as *mut u8);
                *v64 = *v63;
                v1 = &mut v63[1];
                v105 = v63[2];
                v52 = v63[3];
                v123 = v63[4];
                v63 = &mut v63[6];
                v64[1] = *v1;
                v64[2] = v105;
                v64[3] = v52;
                v64[4] = v123;
                *(&mut v64[5] as *mut u8) = v6;
                v64 = &mut v64[6];
                v107 -= 0x30;
                if !(v107 != 0) {
                  break;
                }
              }
              v20 = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
            }
            else {
              v18 = 0;
              v4 = *(&mut v106[0xc3] as *mut u32);
              v60 = v4;
              if 0x20 <= v4 {
                v60 = 0x20;
              }
              if v4 != 0 {
                /* kuna: unstructured goto to label_101c30748 */ panic!("kuna: unstructured goto to label_101c30748");
              }
// label_101c307c4:
              v20 = 0;
            }
            v105 = v106[1];
            v45 = v82;
            memcpy(&mut v19,&mut v18,0x608);
            memcpy(&mut v21,&mut v20,0x608);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut u64;
            if v53 != core::ptr::null_mut__ {
              *v53 = 1;
              v53[1] = 1;
              v53[2] = 1;
              v53[3] = v105;
              memcpy(&mut v53[4],&mut v19,0x608);
              memcpy(&mut v53[0xc5],&mut v21,0x608);
              if v190 == v46 {
                /* kuna: unstructured goto to label_101c30854 */ panic!("kuna: unstructured goto to label_101c30854");
              }
              /* kuna: unstructured goto to label_101c30434 */ panic!("kuna: unstructured goto to label_101c30434");
            }
            /* kuna: unstructured goto to label_101c30d74 */ panic!("kuna: unstructured goto to label_101c30d74");
          }
          v3[0] = 1;
          v3[1] = 0;
          *(&mut v3[2] as *mut *mut i64) = &mut v106[1];
          v107 = *(&mut v106[0xc3] as *mut u32) as u64;
          v82 = v45;
          if v47 - v45 < v107 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v47,v45,v107,8,0x10);
            v82 = v45;
          }
          v186 = ((v192 as u64) >> 0x38) as u8;
          v36._0_7_ = SUB87(v192,0);
          v185 = ((v161 as u64) >> 0x20) as u32;
          v20 = v161 as u32;
          v15._7_1_ = (v82 >> 0x38) as u8;
          v15._0_7_ = SUB87(v82,0);
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_3rev3RevINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB1I_4seal14ObservedSealIdNtB1G_16StorageAllocatorEEEENCINvMs9_B2s_B2p_10reallocateNtNtB2u_9allocator12ArcAllocatorE0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB5e_8for_each4callINtNvMs9_B2s_IB2q_ppE10reallocate5VisitB3h_B3K_ENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB7c_3VecB6h_E14extend_trustedBN_E0E0ECsf6Ugp14WWaS_9delta_app(&mut v106[0xc4],&mut (&mut v106[0xc4])[v107],&mut v20);
          if !(v45 != 0) {
            break;
          }
        }
// label_101c3087c:
        if v190 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101c30e00 */ panic!("kuna: unstructured goto to label_101c30e00");
        }
        v190 = (v190 as i64 + -1) as *mut u64;
        v111 = v189[v190 as i64] as *mut u64;
        v55 = v190;
        v53 = v189;
        if v47 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v47 << 4,8);
          v55 = v190;
          v53 = v189;
        }
        while v55 != core::ptr::null_mut__ {
          v105 = *(*v53 as *mut i64);
          *(*v53 as *mut i64) = v105 + -1;
          LORelease();
          if v105 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB2i_5delta7DeltaIdENtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2i_(v53);
          }
          v53 = &mut v53[1];
          v55 = (v55 as i64 + -1) as *mut u64;
        }
        if v46 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v189,(v46 as i64) << 3,8);
        }
        if v163[6] != 0 {
          /* kuna: unstructured goto to label_101c30a3c */ panic!("kuna: unstructured goto to label_101c30a3c");
        }
// label_101c30914:
        v112 = core::ptr::null_mut__;
        v119 = v163[9] as *mut u8;
        if v119 == core::ptr::null_mut__ {
          v59 = core::ptr::null_mut__;
          /* kuna: unstructured goto to label_101c30c2c */ panic!("kuna: unstructured goto to label_101c30c2c");
        }
// label_101c30a58:
        v105 = *v162;
        v110 = v133;
        v12 = v134;
        v138 = v56;
        v139 = v57;
        v55 = v161;
        if v105 == 0 {
          /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
        }
        v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,v119);
        if v52 != 0 {
          /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
        }
        v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(v119,v105);
        v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
        if v105 == 0 {
          /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
        }
        *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
        v117 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105) as *mut u64;
        if *(&mut v119[8] as *mut i64) != 0 { // branch-flip
          v118 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v119[8]) as *mut u64;
          v160 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v119[0x10]) as *mut u64;
          v130 = *(&mut v119[0x18] as *mut u64);
          if *(&mut v119[0x20] as *mut i64) == 0 {
            /* kuna: unstructured goto to label_101c30b90 */ panic!("kuna: unstructured goto to label_101c30b90");
          }
// label_101c30ad0:
          v161 = __RNCINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB8_5BTreeINtNtBa_13cow_btree_map16CowBTreeMapEntryNtB8_11BTreeNodeIdB1E_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtBa_9allocator12ArcAllocatorEs_0Csf6Ugp14WWaS_9delta_app(&mut v119[0x20]) as *mut u64;
          v105 = *v162;
          v55 = v161;
        }
        else {
          v118 = core::ptr::null_mut__;
          if *(&mut v119[0x20] as *mut i64) != 0 {
            /* kuna: unstructured goto to label_101c30ad0 */ panic!("kuna: unstructured goto to label_101c30ad0");
          }
// label_101c30b90:
          v161 = core::ptr::null_mut__;
          v105 = *v162;
          v55 = v161;
        }
        if v105 == 0 {
          /* kuna: unstructured goto to label_101c30ba0 */ panic!("kuna: unstructured goto to label_101c30ba0");
        }
        v52 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v105,&mut v119[0x28]);
        if v52 != 0 {
          /* kuna: unstructured goto to label_101c30d98 */ panic!("kuna: unstructured goto to label_101c30d98");
        }
        v9._0_16_ = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(&mut v119[0x28],v105);
        v105 = *((SUB168(v9._0_16_,0) + 0x10) as *mut i64);
        if v105 == 0 {
          /* kuna: unstructured goto to label_101c30dc4 */ panic!("kuna: unstructured goto to label_101c30dc4");
        }
        *SUB168(v9._0_16_,8) = *SUB168(v9._0_16_,8) + -1;
        v108 = __RINvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryuNtB6_11BTreeNodeIdENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(v105) as *mut u64;
        v162 = v116;
        if *(&mut v119[0x30] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_101c30bb8 */ panic!("kuna: unstructured goto to label_101c30bb8");
        }
        v110 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v119[0x30]);
        v129 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v119[0x38]);
        v128 = *(&mut v119[0x40] as *mut u64);
        v58 = &mut v119[0x48];
        v105 = *(v58 as *mut i64);
        v12 = v129;
        /* kuna: unstructured goto to label_101c30bcc */ panic!("kuna: unstructured goto to label_101c30bcc");
      }
      v4 = *(&mut v106[2] as *mut u32);
      v60 = v4;
      if 0x20 <= v4 {
        v60 = 0x20;
      }
      if v4 != 0 { // branch-flip
        v63 = v48;
        v64 = &mut v106[4];
        loop {
          v5 = *(&mut v64[4] as *mut u8);
          if v5 != 0x2 {
            v185 = ((*v64 as u64) >> 0x20) as u32;
            v20 = *v64 as u32;
            v15._7_1_ = ((v64[1] as u64) >> 0x38) as u8;
            v15._0_7_ = SUB87(v64[1],0);
            v26._0_8_ = v64[3] as u64;
            v186 = ((v64[2] as u64) >> 0x38) as u8;
            v36._0_7_ = SUB87(v64[2],0);
          }
          v9._4_4_ = v185;
          v9._0_4_ = v20;
          v9._8_7_ = v15._0_7_;
          v9[0xf] = v15._7_1_;
          v23._7_1_ = v15._7_1_;
          v23._0_7_ = v15._0_7_;
          v181 = v185;
          v18 = v20;
          v195[6] = v186;
          v194 = v36._0_7_;
          v196[6] = SUB81(v26._0_8_,7);
          v195._7_7_ = SUB87(v26._0_8_,0);
          *v63 = v64[-1];
          *(&mut v63[1] as *mut [u8; 16]) = v9._0_16_;
          v63[3] = CONCAT17(v186,v36._0_7_);
          v63[4] = v26._0_8_ as i64;
          *(&mut v63[5] as *mut u8) = v5;
          v63 = &mut v63[6];
          v1 = &mut v64[6];
          v2 = &mut v64[5];
          v64 = v1;
          if !(v2 != (v106 as i64 + (v60 * 0x30) as u64 + 0x18) as *mut i64) {
            break;
          }
        }
        v50[0] = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
        v4 = *(&mut v106[0xc3] as *mut u32);
        v60 = v4;
        if 0x20 <= v4 {
          v60 = 0x20;
        }
        if v4 == 0 {
          /* kuna: unstructured goto to label_101c309d0 */ panic!("kuna: unstructured goto to label_101c309d0");
        }
// label_101c30950:
        v63 = &mut v106[0xc4];
        v64 = v49;
        v82 = (v60 * 0x30) as u64;
        loop {
          v6 = *(&mut v63[5] as *mut u8);
          v105 = *v63;
          v9._0_16_ = *(&mut v63[1] as *mut [u8; 16]);
          v52 = v63[3];
          v123 = v63[4];
          v63 = &mut v63[6];
          *v64 = v105;
          *(&mut v64[1] as *mut [u8; 16]) = v9._0_16_;
          v64[3] = v52;
          v64[4] = v123;
          *(&mut v64[5] as *mut u8) = v6;
          v64 = &mut v64[6];
          v82 -= 0x30;
          if !(v82 != 0) {
            break;
          }
        }
        v51[0] = (((v60 * 0x30) as u64 - 0x30) / 0x30) as i32 + 1;
      }
      else {
        v50[0] = 0;
        v4 = *(&mut v106[0xc3] as *mut u32);
        v60 = v4;
        if 0x20 <= v4 {
          v60 = 0x20;
        }
        if v4 != 0 {
          /* kuna: unstructured goto to label_101c30950 */ panic!("kuna: unstructured goto to label_101c30950");
        }
// label_101c309d0:
        v51[0] = 0;
      }
      v82 = v106[1];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v111 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut u64;
      if v111 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30d74 */ panic!("kuna: unstructured goto to label_101c30d74");
      }
      *v111 = 1;
      v111[1] = 1;
      v111[2] = 1;
      v111[3] = v82;
      memcpy(&mut v111[4],v50,0x608);
      memcpy(&mut v111[0xc5],v51,0x608);
      if v163[6] == 0 {
        /* kuna: unstructured goto to label_101c30914 */ panic!("kuna: unstructured goto to label_101c30914");
      }
// label_101c30a3c:
      v112 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtB8_5btree11BTreeNodeIdB1b_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v163[6]) as *mut u64;
      v114 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapuNtNtB8_5btree11BTreeNodeIdNtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorE10reallocateNtNtB8_9allocator12ArcAllocatorECsf6Ugp14WWaS_9delta_app(&mut v163[7]) as *mut u64;
      v116 = v163[8] as *mut i64;
      v119 = v163[9] as *mut u8;
      v59 = core::ptr::null_mut__;
      if v119 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c30a58 */ panic!("kuna: unstructured goto to label_101c30a58");
      }
    }
// label_101c30c2c:
    v82 = v163[10];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
    if v53 != core::ptr::null_mut__ {
      *v53 = v133;
      v53[1] = v135;
      v53[2] = v132;
      v53[3] = v131;
      v53[4] = v134;
      v53[5] = v111 as u64;
      v53[6] = v112 as u64;
      v53[7] = v114 as u64;
      v53[8] = v116 as u64;
      v53[9] = v59 as u64;
      v53[10] = v82;
// label_101c30c70:
      *a0 = v158 as u64;
      a0[1] = v157;
      a0[2] = v147;
      a0[3] = v146;
      a0[4] = v156 as u64;
      a0[5] = v154 as u64;
      a0[6] = v155;
      a0[7] = v145;
      a0[8] = v144;
      a0[9] = v153 as u64;
      a0[10] = v159 as u64;
      a0[0xb] = v152;
      a0[0xc] = v143;
      a0[0xd] = v142;
      a0[0xe] = v151 as u64;
      a0[0x11] = v165 as u64;
      a0[0x12] = v166;
      a0[0xf] = v17 as u64;
      a0[0x10] = v164 as u64;
      a0[0x13] = v167;
      a0[0x14] = v150 as u64;
      a0[0x15] = v149;
      a0[0x16] = v141;
      a0[0x17] = v140;
      a0[0x18] = v148 as u64;
      a0[0x1b] = v14;
      a0[0x1c] = v169;
      a0[0x19] = v22;
      a0[0x1a] = v168 as u64;
      a0[0x1d] = v170;
      a0[0x1e] = v57 as u64;
      a0[0x1f] = v56;
      a0[0x20] = v137;
      a0[0x21] = v136;
      a0[0x22] = v53 as u64;
      return;
    }
    /* kuna: unstructured goto to label_101c30df4 */ panic!("kuna: unstructured goto to label_101c30df4");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x100,8) as *mut u64;
  if v53 != core::ptr::null_mut__ {
    v17 = 0x20 as *mut u64;
    v164 = v53;
    v165 = core::ptr::null_mut__;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x210,8) as *mut u64;
    if v53 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
    }
    v163 = &mut v14;
    v22 = 0x21;
    v168 = v53;
    v161 = &mut v13;
    *v53 = 0;
    v53[1] = v106 as u64;
    v114 = &mut v15;
    v159 = v16;
    v117 = 0x1 as *mut u64;
    v14 = 1;
    loop {
      loop {
        v82 = v14 - 1;
        v3 = &mut v168[v82 * 2] as *mut u32;
        v119 = *(&mut v3[2] as *mut *mut u8);
        if *v3 & 1 == 0 {
          break;
        }
        v60 = *(&mut v119[0x210] as *mut u32);
        v55 = (v165 as i64 - v60 as u64) as *mut u64;
        v54 = v165;
        v14 = v82;
        if v165 < ((v60 as u64) as *mut u64) {
          /* kuna: unstructured goto to label_101c30d64 */ panic!("kuna: unstructured goto to label_101c30d64");
        }
        v53 = &mut v164[v55 as i64];
        v59 = &mut v164[v165 as i64];
        v23._7_1_ = ((v59 as u64) >> 0x38) as u8;
        v23._0_7_ = SUB87(v59,0);
        v195[6] = ((&mut v17 as u64) >> 0x38) as u8;
        v194 = SUB87(&mut v17,0);
        v196[6] = ((v165 as u64) >> 0x38) as u8;
        v195._7_7_ = SUB87(v165,0);
        v197._7_1_ = 0;
        v197._0_7_ = 0;
        v165 = v55;
        if v60 != 0 {
          v118 = core::ptr::null_mut__;
          v112 = (v60 as u64 * 8) as *mut u64;
          v10 = v53;
          loop {
            v181 = ((v10 as u64) >> 0x20) as u32;
            v18 = v10 as u32;
            v109 = *((v53 as i64 + v118 as i64) as *mut u64);
            if v118 == 0x100 as *mut u64 {
              __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
              v10 = CONCAT44(v181,v18) as *mut u64;
            }
            *((v114 as i64 + v118 as i64) as *mut u64) = v109;
            v118 = &mut v118[1];
            if !(v112 as i64 - v118 as i64 != 0) {
              break;
            }
          }
          v53 = v59;
        }
        v181 = ((v53 as u64) >> 0x20) as u32;
        v18 = v53 as u32;
        __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBU_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB2c_5delta7DeltaIdENtBS_12ArcAllocatorEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v18);
        v20 = v60;
        memcpy(&mut v19,&mut v20,0x108);
        v116 = *(v119 as *mut *mut i64);
        v60 = *(&mut v119[8] as *mut u32);
        if v60 != 0 {
          v105 = 0;
          v119 = &mut v119[0x10];
          v112 = &mut v119[v60 as u64 * 0x10] as *mut u64;
          loop {
            v118 = &mut v119[v105] as *mut u64;
            v82 = *v118;
            v109 = v118[1];
            if v105 == 0x200 {
              __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1095efd18);
            }
            *((v114 as i64 + v105) as *mut u64) = v82;
            *(&mut v36[v105] as *mut u64) = v109;
            v105 += 0x10;
            if !(&mut v118[2] != v112) {
              break;
            }
          }
        }
        v20 = v60;
        memcpy(&mut v18,&mut v20,0x208);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf30,8) as *mut u64;
        if v53 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101c30d80 */ panic!("kuna: unstructured goto to label_101c30d80");
        }
        *v53 = 1;
        v53[1] = 1;
        v53[2] = 0;
        v53[3] = v116 as u64;
        memcpy(&mut v53[4],&mut v18,0x208);
        memcpy(&mut v53[0x45],&mut v19,0x108);
        if v165 == v17 {
// label_101c2d5ac:
          v108 = v165;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v17);
          v165 = v108;
        }
// label_101c2d268:
        v164[v165 as i64] = v53 as u64;
        v165 = (v165 as i64 + 1) as *mut u64;
        if v14 == 0 {
          /* kuna: unstructured goto to label_101c2d5d4 */ panic!("kuna: unstructured goto to label_101c2d5d4");
        }
      }
      if *(v119 as *mut i64) == 1 {
        v4 = *(&mut v119[0x10] as *mut u32);
        v60 = v4;
        if 0x20 <= v4 {
          v60 = 0x20;
        }
        if v4 != 0 { // branch-flip
          v107 = (v60 << 4) as u64 - 0x10;
          v108 = &mut v119[0x18] as *mut u64;
          v55 = v161;
          if 0x70 <= v107 {
            v107 = (v107 >> 4) + 1;
            v85 = v107 & 0x1ffffffffffffff8;
            v55 = &mut v161[v85 * 2];
            v108 = &mut v119[v85 * 0x10 + 0x18] as *mut u64;
            v54 = &mut v119[0x28] as *mut u64;
            v65 = v107 & 0x1ffffffffffffff8;
            v57 = v159;
            loop {
              v120 = v54[-1];
              v121 = *v54;
              v122 = v54[1];
              v124 = v54[2];
              v125 = v54[3];
              v126 = v54[4];
              v127 = v54[5];
              v57[-4] = v54[-2];
              v57[-3] = v120;
              v57[-2] = v121;
              v57[-1] = v122;
              v98 = &mut v57[8];
              *v57 = v124;
              v57[1] = v125;
              v57[2] = v126;
              v57[3] = v127;
              v54 = &mut v54[8];
              v65 -= 4;
              v57 = v98;
              if !(v65 != 0) {
                break;
              }
            }
            if v107 == v85 {
              /* kuna: unstructured goto to label_101c2d50c */ panic!("kuna: unstructured goto to label_101c2d50c");
            }
          }
          loop {
            v57 = &mut v108[2];
            v107 = v108[1];
            v54 = &mut v55[2];
            *v55 = *v108;
            v55[1] = v107;
            v55 = v54;
            v108 = v57;
            if !(v57 != &mut v119[(v60 << 4) as u64 + 0x18] as *mut u64) {
              break;
            }
          }
        }
        else {
          v60 = 0;
        }
// label_101c2d50c:
        v19 = CONCAT44(v19._4_4_,v60);
        v20 = 0;
        v14 = v82;
        __RNvXsp_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB5_8ArrayVecINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtBX_5delta7DeltaIdEKj20_ENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v119[0x218]);
        v56 = *(&mut v119[8] as *mut u64);
        memcpy(&mut v21,&mut v19,0x208);
        memcpy(&mut v18,&mut v20,0xd08);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf30,8) as *mut u64;
        if v53 != core::ptr::null_mut__ {
          *v53 = 1;
          v53[1] = 1;
          v53[2] = 1;
          v53[3] = v56;
          memcpy(&mut v53[4],&mut v21,0x208);
          memcpy(&mut v53[0x45],&mut v18,0xd08);
          if v165 == v17 {
            /* kuna: unstructured goto to label_101c2d5ac */ panic!("kuna: unstructured goto to label_101c2d5ac");
          }
          /* kuna: unstructured goto to label_101c2d268 */ panic!("kuna: unstructured goto to label_101c2d268");
        }
        /* kuna: unstructured goto to label_101c30d80 */ panic!("kuna: unstructured goto to label_101c30d80");
      }
      v3[0] = 1;
      v3[1] = 0;
      *(&mut v3[2] as *mut *mut u8) = &mut v119[8];
      v107 = *(&mut v119[0x218] as *mut u32) as u64;
      v82 = v14;
      if v22 - v14 < v107 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v22,v14,v107,8,0x10);
        v82 = v14;
      }
      v186 = ((v168 as u64) >> 0x38) as u8;
      v36._0_7_ = SUB87(v168,0);
      v185 = ((v163 as u64) >> 0x20) as u32;
      v20 = v163 as u32;
      v15._7_1_ = (v82 >> 0x38) as u8;
      v15._0_7_ = SUB87(v82,0);
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_3rev3RevINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB1I_4seal14ObservedSealIdNtB1G_16StorageAllocatorEEEENCINvMs9_B2s_B2p_10reallocateNtNtB2u_9allocator12ArcAllocatorE0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB5e_8for_each4callINtNvMs9_B2s_IB2q_ppE10reallocate5VisitB3h_B3K_ENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB7c_3VecB6h_E14extend_trustedBN_E0E0ECsf6Ugp14WWaS_9delta_app(&mut v119[0x220],&mut (&mut v119[0x220])[v107 * 8],&mut v20);
      if !(v14 != 0) {
        break;
      }
    }
// label_101c2d5d4:
    if v165 != core::ptr::null_mut__ {
      v165 = (v165 as i64 + -1) as *mut u64;
      v53 = v164[v165 as i64] as *mut u64;
      v108 = v165;
      if v22 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v168,v22 << 4,8);
        v108 = v165;
      }
      if v108 != core::ptr::null_mut__ {
        v109 = 0xffffffffffffffff;
        v59 = v164;
        loop {
          v105 = *(*v59 as *mut i64);
          *(*v59 as *mut i64) = v105 + -1;
          LORelease();
          if v105 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1D_5delta7DeltaIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB1D_(v59);
          }
          v59 = &mut v59[1];
          v108 = (v108 as i64 + -1) as *mut u64;
          if !(v108 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      v108 = core::ptr::null_mut__;
      if v17 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v164,(v17 as i64) << 3,8);
      }
      v82 = a1[1];
      v106 = v162;
      v158 = v53;
      /* kuna: unstructured goto to label_101c2df28 */ panic!("kuna: unstructured goto to label_101c2df28");
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_at_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodes_,0x23,0x1095e80f0); // crossjump-dupe
  }
  /* kuna: unstructured goto to label_101c30e18 */ panic!("kuna: unstructured goto to label_101c30e18");
// label_101c30d64:
  __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v55,v54,v54,0x1095e9808);
// label_101c30d74:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc30);
// label_101c30d80:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xf30);
// label_101c30d8c:
  v52 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2130);
// label_101c30d98:
  v185 = (v52 >> 0x20) as u32;
  v20 = v52 as u32;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0invalid_key____unknownpush_rejectedcheckpoint_would_orphan_local_deltasFailed_to_quote_pathfailed_to_fill_whole_bufferTimelineIdHistoryIdDeltaBatchId_,0x2b,&mut v20,0x1095f1f30,0x1095f1cf8);
// label_101c30dc4:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095f1d10);
// label_101c30dd0:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x830);
// label_101c30ddc:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30);
// label_101c30de8:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xe30);
// label_101c30df4:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
// label_101c30e00:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_at_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodes_,0x23,0x1095e80f0);
// label_101c30e18:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x100);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x210);
}
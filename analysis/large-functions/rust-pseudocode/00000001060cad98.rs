// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1060cad98
// Symbol: __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_
// Demangled: <deltadb::rope::Rope<deltadb::storage::StorageAllocator>>::replace

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(mut a0: *mut *mut *mut *mut *mut *mut *mut u32, mut a1: *mut *mut *mut *mut *mut *mut *mut u32, mut a2: *mut *mut *mut *mut *mut *mut *mut u32, mut a3: *mut (), mut a4: *mut *mut *mut *mut *mut *mut *mut u32, mut a5: u64, mut a6: u64, mut a7: *mut *mut *mut *mut *mut *mut *mut u32) // return-dupe x2
{
  let mut v1: u64; // stack - 0x16c
  let mut v2: u64; // stack - 0x164
  let mut v3: u64; // stack - 0x15c
  let mut v4: u64; // stack - 0x154
  let mut v5: u64; // stack - 0x14c
  let mut v6: u64; // stack - 0x144
  let mut v7: [u8; 16]; // stack - 0xd0
  let mut v8: u64; // stack - 0xc0
  let mut v9: u64; // stack - 0xb8
  let mut v10: u64; // stack - 0xb0
  let mut v11: u64; // stack - 0xa8
  let mut v12: u64; // stack - 0xa0
  let mut v13: u64; // stack - 0x98
  let mut v14: u64; // stack - 0x90
  let mut v15: u64; // stack - 0x88
  let mut v16: u32; // stack - 0x80
  let mut v17: [u8; 16]; // stack - 0xe0 | stack - 0xf0
  let mut v18: [*mut *mut *mut *mut *mut *mut u32; 8]; // stack - 0x430
  let mut v19: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x440 | x1 | x23
  let mut v20: [u8; 8]; // stack - 0x23c | stack - 0x240 | w19 | w8
  let mut v21: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x438 | x2 | x22
  let mut v22: [*mut *mut *mut *mut *mut *mut u32; 16]; // stack - 0x3d0
  let mut v23: u64; // stack - 0x110
  let mut v24: [u8; 16]; // q1 | stack - 0x100 | stack - 0x1a8 | stack - 0x238 | stack - 0x23c | stack - 0x240 | stack - 0xf8 | w13 | w14 | w19 | w20 | w24 | w8 | x1 | x26
  let mut v25: i32; // stack - 0x1b0 | w13 | w19
  let mut v26: u64; // d0 | stack - 0x1ac | stack - 0x2c0
  let mut v27: u32; // stack - 0x1ac
  let mut v28: u64; // stack - 0x120
  let mut v29: u64; // d0 | stack - 0x340
  let mut v30: bool; // tmpzr | zr
  let mut v31: u8; // w0 | w1
  let mut v32: u32; // w0 | w1
  let mut v33: *mut u32; // x0
  let mut v34: u8; // w1 | w2
  let mut v35: u32; // w1 | w2
  let mut v36: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x100 | stack - 0x1a0 | stack - 0x460 | stack - 0xc8 | x1 | x12 | x17 | x2 | x3 | x7 | x8
  let mut v37: *mut u8; // stack - 0x100 | stack - 0x448 | x1 | x15 | x16 | x8 | x9
  let mut v38: *mut i32; // x1
  let mut v39: *mut *mut *mut *mut *mut *mut *mut u32; // x1
  let mut v40: *mut (); // stack - 0x100 | x1 | x21 | x27 | x3
  let mut v41: *mut u8; // x1
  let mut v42: *mut (); // x1
  let mut v43: *mut *mut *mut *mut *mut *mut *mut u32; // d1 | stack - 0x100 | stack - 0x1b0 | stack - 0x440 | stack - 0x460 | x0 | x1 | x15 | x16 | x17 | x2 | x21 | x23 | x26 | x7
  let mut v44: u64; // d4 | d5 | q0 | stack - 0x478 | stack - 0xe8 | x0 | x10 | x14 | x3 | x4 | x8 | x9
  let mut v45: *mut *mut *mut *mut *mut *mut *mut u32; // d1 | stack - 0x100 | stack - 0x1b0 | stack - 0x350 | stack - 0x3e8 | stack - 0x438 | stack - 0x450 | stack - 0x470 | stack - 0xe0 | stack - 0xe8 | stack - 0xf8 | x10 | x13 | x14 | x16 | x2 | x20 | x21 | x22 | x24 | x25 | x4 | x8 | x9
  let mut v46: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x100 | stack - 0x1a8 | stack - 0x350 | stack - 0x438 | stack - 0x450 | stack - 0x458 | stack - 0x460 | stack - 0xc8 | stack - 0xd8 | stack - 0xe0 | stack - 0xe8 | stack - 0xf8 | x0 | x10 | x12 | x13 | x14 | x15 | x16 | x17 | x2 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x28 | x4 | x7 | x8 | x9
  let mut v47: *mut *mut *mut *mut *mut *mut *mut u32; // d1 | stack - 0x100 | stack - 0x1b0 | stack - 0x350 | stack - 0x3e0 | stack - 0x460 | x0 | x10 | x15 | x16 | x17 | x19 | x21 | x25 | x26 | x7 | x8
  let mut v48: *mut *mut *mut *mut *mut *mut *mut u32; // x8
  let mut v49: u64; // d5 | x1 | x10 | x8 | x9
  let mut v50: *mut *mut *mut *mut *mut *mut *mut u32; // x8
  let mut v51: i64; // x8 | x9
  let mut v52: *mut u8; // stack - 0x468 | stack - 0xd0 | x13 | x15 | x28 | x9
  let mut v53: u64; // x14
  let mut v54: *mut u8; // x15
  let mut v55: *mut u8; // stack - 0x100 | stack - 0x448 | x15 | x16 | x8 | x9
  let mut v56: *mut u8; // x16
  let mut v57: u8; // w0 | w17
  let mut v58: u32; // w0 | w17
  let mut v59: u32; // q1 | stack - 0x1a8 | stack - 0x450 | stack - 0xf8 | w13 | w14 | w17 | w20 | w22 | w24 | w27 | w8
  let mut v60: *mut *mut *mut *mut *mut *mut *mut u32; // x16 | x17
  let mut v61: *mut *mut *mut *mut *mut *mut *mut u32; // x21 | x22
  let mut v62: u32; // w22
  let mut v63: *mut *mut *mut *mut *mut *mut *mut u32; // d1 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x350 | stack - 0x3e0 | stack - 0x438 | stack - 0x450 | stack - 0xe0 | stack - 0xe8 | stack - 0xf8 | x0 | x10 | x13 | x14 | x16 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x4 | x8 | x9
  let mut v64: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x1a8 | stack - 0x450 | stack - 0xf0 | stack - 0xf8 | x13 | x22 | x24 | x8
  let mut v65: u32; // w25
  let mut v66: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x350 | stack - 0x438 | stack - 0x450 | stack - 0xe0 | stack - 0xe8 | stack - 0xf8 | x10 | x13 | x14 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x4 | x8 | x9
  let mut v67: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x100 | stack - 0x350 | stack - 0x438 | stack - 0x450 | stack - 0x458 | stack - 0xc8 | stack - 0xd8 | stack - 0xe0 | stack - 0xe8 | stack - 0xf8 | x10 | x12 | x13 | x14 | x16 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x4 | x8 | x9
  let mut v68: *mut *mut *mut *mut *mut *mut *mut u32; // x25 | x28
  let mut v69: [u8; 16]; // q0 | stack - 0x100 | stack - 0xf0
  let mut v70: u8; // b4 | w4 | w5 | w6
  let mut v71: *mut *mut *mut *mut *mut *mut u32; // d4
  let mut v72: u64; // d4 | d5 | x17 | x2 | x8 | x9
  let mut v73: u64; // d4
  let mut v74: u8; // h4
  let mut v75: u8; // s4
  let mut v76: u8; // s4
  let mut v77: u8; // d4
  let mut v78: u8; // d4
  let mut v79: u8; // d4
  let mut v80: u8; // d4
  let mut v81: *mut u8; // stack - 0x468 | stack - 0xd0 | x13 | x15 | x28 | x9
  let mut v82: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x100 | stack - 0x460 | stack - 0xc8 | x12 | x17 | x7 | x8
  let mut v83: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x458 | stack - 0xc8 | stack - 0xd8 | x10 | x12 | x26 | x8 | x9
  let mut v84: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x350 | stack - 0x438 | stack - 0x450 | stack - 0xe0 | stack - 0xe8 | stack - 0xf8 | x10 | x11 | x13 | x14 | x2 | x20 | x21 | x22 | x24 | x25 | x4 | x8 | x9
  let mut v85: *mut u8; // stack - 0x100 | stack - 0x448 | stack - 0xd0 | w8 | x10 | x11 | x16 | x8 | x9
  let mut v86: u64; // stack - 0x3f0 | x9
  let mut v87: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x3e8 | x10 | x8
  let mut v88: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x3e0 | x0 | x10 | x19
  let mut v89: u32; // stack - 0x3d8 | w8
  let mut v90: *mut *mut *mut *mut *mut *mut *mut u32; // stack - 0x350 | x10 | x25 | x8
  let mut v91: u64; // stack - 0x348
  let mut v92: u64; // q0 | stack - 0x338
  let mut v93: u64; // d1 | stack - 0x330
  let mut v94: u64; // q1 | stack - 0x328
  let mut v95: u64; // d0 | stack - 0x320
  let mut v96: u64; // q0 | stack - 0x318
  let mut v97: [u8; 16]; // q1 | stack - 0x310
  let mut v98: u64; // d0 | stack - 0x300
  let mut v99: u64; // q0 | stack - 0x2f8
  let mut v100: u64; // d1 | stack - 0x2f0
  let mut v101: u64; // q1 | stack - 0x2e8
  let mut v102: u64; // d0 | stack - 0x2e0
  let mut v103: u64; // q0 | stack - 0x2d8
  let mut v104: u64; // d1 | stack - 0x2d0
  let mut v105: u64; // q1 | stack - 0x2c8
  let mut v106: u64; // q0 | stack - 0x1a4 | stack - 0x2b8
  let mut v107: u64; // d1 | stack - 0x19c | stack - 0x2b0
  let mut v108: u64; // q1 | stack - 0x194 | stack - 0x2a8
  let mut v109: u64; // d0 | stack - 0x18c | stack - 0x2a0
  let mut v110: u64; // q0 | stack - 0x184 | stack - 0x298
  let mut v111: [u8; 16]; // q1 | stack - 0x17c | stack - 0x290
  let mut v112: u64; // d0 | stack - 0x280
  let mut v113: u64; // q0 | stack - 0x278
  let mut v114: u64; // d1 | stack - 0x270
  let mut v115: u64; // q1 | stack - 0x268
  let mut v116: u64; // d0 | stack - 0x260
  let mut v117: u64; // q0 | stack - 0x258
  let mut v118: u64; // d1 | stack - 0x250
  let mut v119: u64; // q1 | stack - 0x248
  let mut v120: u64; // q1 | stack - 0x238 | stack - 0xf8
  let mut v121: [u8; 16]; // q0 | stack - 0x230
  let mut v122: u64; // d0 | stack - 0x220 | stack - 0xe0
  let mut v123: u64; // q0 | stack - 0x218 | stack - 0xd8
  let mut v124: u64; // d1 | stack - 0x210 | stack - 0xd0
  let mut v125: u64; // q1 | stack - 0x208 | stack - 0xc8
  let mut v126: u64; // d1 | stack - 0x200
  let mut v127: u64; // q1 | stack - 0x1f8
  let mut v128: u64; // d0 | stack - 0x1f0
  let mut v129: u64; // q0 | stack - 0x1e8
  let mut v130: u64; // d0 | stack - 0x1e0
  let mut v131: u64; // q0 | stack - 0x1d8
  let mut v132: u64; // d1 | stack - 0x1d0
  let mut v133: u64; // q1 | stack - 0x1c8
  let mut v134: u32; // stack - 0x1c0 | w8
  let mut v135: u32; // q1 | stack - 0x1a8 | stack - 0xf8 | w13 | w24
  let mut v136: u32; // stack - 0x1a4
  let mut v137: u32; // stack - 0x1a0
  let mut v138: u32; // stack - 0x19c
  let mut v139: u32; // stack - 0x198
  let mut v140: u32; // stack - 0x194
  let mut v141: u32; // stack - 0x190
  let mut v142: u32; // stack - 0x18c
  let mut v143: u32; // stack - 0x188
  let mut v144: u32; // stack - 0x184
  let mut v145: u32; // stack - 0x180
  let mut v146: u32; // stack - 0x17c
  let mut v147: u64; // stack - 0x178
  let mut v148: u32; // stack - 0x170
  let mut v149: u64; // d0 | stack - 0x16c | stack - 0xc0
  let mut v150: u64; // q0 | stack - 0x164 | stack - 0xb8
  let mut v151: u64; // d1 | stack - 0x15c | stack - 0xb0
  let mut v152: u64; // q1 | stack - 0x154 | stack - 0xa8
  let mut v153: u64; // d0 | stack - 0x14c | stack - 0xa0
  let mut v154: u64; // q0 | stack - 0x144 | stack - 0x98
  let mut v155: u64; // d1 | stack - 0x13c | stack - 0x250 | stack - 0x90
  let mut v156: u64; // q1 | stack - 0x134 | stack - 0x248 | stack - 0x88
  let mut v157: u64; // stack - 0x118
  let mut v158: u64; // stack - 0x108
  let mut v159: [u8; 16]; // q0 | stack - 0x230 | stack - 0xf0 | x25
  let mut v160: [u8; 16]; // d0 | q0 | stack - 0x18c | stack - 0x218 | stack - 0x220 | stack - 0xd8 | stack - 0xe0
  let mut v161: [u8; 16]; // d1 | q1 | stack - 0x17c | stack - 0x208 | stack - 0x210 | stack - 0xc8 | stack - 0xd0
  let mut v162: u64; // d0 | d1 | stack - 0x200 | stack - 0xc0
  let mut v163: u64; // q0 | q1 | stack - 0x1f8 | stack - 0xb8
  let mut v164: u64; // d0 | d1 | stack - 0x1f0 | stack - 0xb0
  let mut v165: u64; // q0 | q1 | stack - 0x1e8 | stack - 0xa8
  let mut v166: u64; // d0 | stack - 0x1e0 | stack - 0xa0
  let mut v167: u64; // q0 | stack - 0x1d8 | stack - 0x98
  let mut v168: u64; // d1 | stack - 0x1d0 | stack - 0x90
  let mut v169: u64; // q1 | stack - 0x1c8 | stack - 0x88
  let mut v170: u32; // stack - 0x1c0 | stack - 0x80 | w8
  
  if (a2 <= a1 && (a4 == core::ptr::null_mut__)) {
    return;
  }
  v19 = a1;
  v21 = a2;
  __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(a0,0x10994f468);
  v45 = a0[4] as *mut *mut *mut *mut *mut *mut *mut u32;
  v63 = a2; // branch-flip
  if a0[1] != core::ptr::null_mut__ {
    if v45 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1060cbecc */ panic!("kuna: unstructured goto to label_1060cbecc");
    }
    v86 = 0;
    v45 = &mut a0[1];
  }
  else {
    v86 = 1;
    if v45 == core::ptr::null_mut__ {
      v86 = 2;
    }
  }
  v89 = 0;
  v90 = core::ptr::null_mut__;
  v91 = 0;
  v18[0] = core::ptr::null_mut__;
  v87 = v45;
  v88 = a0;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE4seekjEB1b_(v18,&mut v19,0);
  v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(v88,0x10994f468) as *mut u32;
  v47 = v18;
  v45 = v61;
  if v89 != 0 {
    v45 = v20 as *mut *mut *mut *mut *mut *mut *mut u32;
    v67 = &mut v21 as *mut *mut *mut *mut *mut *mut *mut u32;
    v68 = v22;
    v64 = ((v89 as u64) << 3) as *mut *mut *mut *mut *mut *mut *mut u32;
    a0 = 0x10994f468 as *mut *mut *mut *mut *mut *mut *mut u32;
    v46 = v68;
    loop {
      v47 = v90;
      v66 = &mut v46[1];
      v46 = *v46 as *mut *mut *mut *mut *mut *mut *mut u32;
      if *v33 & 1 != 0 {
        if v46 < ((v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32) {
          v59 = v33[v46 as i64 * 0x21 + 0x1c7];
          v64 = (v59 as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
          a7 = (v90 as i64 + v64 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
          if v59 <= 0x3f || a1 != a7 {
            v45 = &mut v33[v46 as i64 * 0x21 + 0x1c8] as *mut *mut *mut *mut *mut *mut *mut u32;
            v23 = 0;
            v158 = 0;
            v120 = 0;
            v20._4_4_ = 0;
            v20._0_4_ = 0;
            v24._0_16_ = ZEXT816(0);
            if v59 == 0 {
              /* kuna: unstructured goto to label_1060cb470 */ panic!("kuna: unstructured goto to label_1060cb470");
            }
            v51 = 0;
            v69 = ZEXT816(0xefefefefefefefef);
            v63 = v64;
            v47 = v45;
            /* kuna: unstructured goto to label_1060caf28 */ panic!("kuna: unstructured goto to label_1060caf28");
          }
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE4nextB1a_(v18);
          v66 = v47;
        }
        v85 = (v85 as u64 & 0xffffffff00000000) as *mut u8;
        v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(v88,0x10994f468) as *mut u32;
        v47 = 0x10994f468 as *mut *mut *mut *mut *mut *mut *mut u32;
        /* kuna: unstructured goto to label_1060cb060 */ panic!("kuna: unstructured goto to label_1060cb060");
      }
      v36 = (v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
      v43 = a1;
      if v36 <= v46 {
        /* kuna: unstructured goto to label_1060cbee4 */ panic!("kuna: unstructured goto to label_1060cbee4");
      }
      v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v33[v46 as i64 * 2 + 0x1c8],0x10994f468) as *mut u32;
      v64 = &mut v64[-1];
      v47 = a0;
      v46 = v66;
      if !(v64 != core::ptr::null_mut__) {
        break;
      }
    }
  }
// label_1060cba10:
  v33 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8) as *mut u32;
  v46 = v48;
  a0 = v47;
  a2 = v63;
// label_1060cba28:
  if ((v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32) <= v46 {
// label_1060cbaac:
    v166 = v130;
    v167 = v131;
    v168 = v132;
    v169 = v133;
    v170 = v134;
    v162 = v126;
    v163 = v127;
    v164 = v128;
    v165 = v129;
    v24._4_4_ = v20._4_4_;
    v24._0_4_ = v20._0_4_;
    v24._8_8_ = v120;
    v159._0_16_ = v121._0_16_;
    v38 = v24 as *mut i32;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE11extend_withAB17_j1_EB1b_(v18,v38,1); // return-dupe
    return;
  }
  a1 = (a0 as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut *mut u32;
  v59 = v33[v46 as i64 * 0x21 + 0x1c7];
  a4 = (v59 as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
  if ((a4 as i64 + a1 as i64) as u64) <= 0x80 {
    if a4 <= ((0x80 - a1 as i64) as *mut *mut *mut *mut *mut *mut *mut u32) {
      memcpy(&mut (&mut v20[4])[a1 as i64],&mut v33[v46 as i64 * 0x21 + 0x1c8],a4 as u64);
      v20._0_4_ = v59 + a0 as i32;
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE23advance_deletion_cursorB1a_(v24,v18);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE21remove_deletion_rangeB1a_(v18,v24,1);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE22collapse_deletion_rootB1a_(v18);
      /* kuna: unstructured goto to label_1060cbaac */ panic!("kuna: unstructured goto to label_1060cbaac");
    }
    v24._8_4_ = v59;
    v24._0_8_ = &mut v33[v46 as i64 * 0x21 + 0x1c8] as u64;
    v24._12_4_ = 0;
    /* kuna: unstructured goto to label_1060cc234 */ panic!("kuna: unstructured goto to label_1060cc234");
  }
  a7 = &mut v33[v46 as i64 * 0x21 + 0x1c8] as *mut *mut *mut *mut *mut *mut *mut u32;
  v23 = 0;
  v158 = 0;
  v136 = 0;
  v135 = 0;
  v27 = 0;
  v25 = 0;
  v24._0_16_ = ZEXT816(0);
  if v59 != 0 {
    v51 = 0;
    v69 = ZEXT816(0xefefefefefefefef);
    v63 = a4;
    v47 = a7;
    loop {
      v46 = v63;
      if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
        v46 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u32;
      }
      if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
        v36 = (v46 as u64 & 8) as *mut *mut *mut *mut *mut *mut *mut u32;
        v71 = *v47;
        v70 = v71 as u8;
        v74 = ((v71 as u64) >> 8) as u8;
        v75 = ((v71 as u64) >> 0x10) as u8;
        v76 = ((v71 as u64) >> 0x18) as u8;
        v77 = ((v71 as u64) >> 0x20) as u8;
        v78 = ((v71 as u64) >> 0x28) as u8;
        v79 = ((v71 as u64) >> 0x30) as u8;
        v80 = ((v71 as u64) >> 0x38) as u8;
        v72 = CONCAT17(-(SUB161(v69,7) < v80),CONCAT16(-(SUB161(v69,6) < v79),CONCAT15(-(SUB161(v69,5) < v78),CONCAT14(-(SUB161(v69,4) < v77),CONCAT13(-(SUB161(v69,3) < v76),CONCAT12(-(SUB161(v69,2) < v75),CONCAT11(-(SUB161(v69,1) < v74),-(SUB161(v69,0) < v70)))))))) & dat_10914d908;
        v49 = CONCAT17(-(v80 == 10),CONCAT16(-(v79 == 10),CONCAT15(-(v78 == 10),CONCAT14(-(v77 == 10),CONCAT13(-(v76 == 10),CONCAT12(-(v75 == 10),CONCAT11(-(v74 == 10),-(v70 == 10)))))))) & dat_10914d908;
        v44 = CONCAT17(-(0xbf < (v80 as u8)),CONCAT16(-(0xbf < (v79 as u8)),CONCAT15(-(0xbf < (v78 as u8)),CONCAT14(-(0xbf < (v77 as u8)),CONCAT13(-(0xbf < (v76 as u8)),CONCAT12(-(0xbf < (v75 as u8)),CONCAT11(-(0xbf < (v74 as u8)),-(0xbf < (v70 as u8))))))))) & dat_10914d908;
        v44 |= v44 >> 0x20;
        v44 |= v44 >> 0x10;
        v58 = v44 as u32 | (v44 >> 8) as u32;
        v57 = v58 as u8;
        v49 |= v49 >> 0x20;
        v49 |= v49 >> 0x10;
        v32 = v49 as u32 | (v49 >> 8) as u32;
        v31 = v32 as u8;
        v72 |= v72 >> 0x20;
        v72 |= v72 >> 0x10;
        v35 = v72 as u32 | (v72 >> 8) as u32;
        v34 = v35 as u8;
        if v46 != v36 {
          v43 = (v47 as i64 + v36 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
          /* kuna: unstructured goto to label_1060cbbd8 */ panic!("kuna: unstructured goto to label_1060cbbd8");
        }
      }
      else {
        v58 = 0;
        v32 = 0;
        v35 = 0;
        v36 = core::ptr::null_mut__;
        v43 = v47;
// label_1060cbbd8:
        loop {
          v44 = v36 as u64 & 7;
          v36 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u32;
          v60 = (v43 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u32;
          v70 = *(v43 as *mut u8);
          v58 = ((0xbf < (v70 as u8)) as u32) << v44 | v58;
          v57 = v58 as u8;
          v32 = ((v70 == 10) as u32) << v44 | v32;
          v31 = v32 as u8;
          v35 = ((0xef < v70) as u32) << v44 | v35;
          v34 = v35 as u8;
          v43 = v60;
          if !(v60 != (v47 as i64 + v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32) {
            break;
          }
        }
      }
      if v51 == 0x10 {
        /* kuna: unstructured goto to label_1060cc14c */ panic!("kuna: unstructured goto to label_1060cc14c");
      }
      *((&mut v23 as i64 + v51) as *mut u8) = v57;
      *((&mut v25 as i64 + v51) as *mut u8) = v31;
      v24[v51] = v34;
      v51 += 1;
      v63 = (v63 as i64 - v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
      v47 = (v47 as i64 + v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
      if !(v63 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v67 = core::ptr::null_mut__;
  v84 = core::ptr::null_mut__;
  v83 = core::ptr::null_mut__;
  v85 = core::ptr::null_mut__;
  v63 = core::ptr::null_mut__;
  v64 = core::ptr::null_mut__;
  v52 = &mut v20[4];
  a2 = ((((a4 as i64 + a1 as i64) as u64) >> 1) - a1 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
  loop {
    a3 = ((a4 != a2) as u64) as *mut ();
    if a4 == a2 {
      break;
    }
    a2 = (a2 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u32;
    if !(a2 != core::ptr::null_mut__) {
      break;
    }
  }
  v24._8_4_ = v59;
  v24._0_8_ = a7 as u64;
  v24._12_4_ = 0;
  v159._0_16_ = ZEXT816(0);
  v160._0_16_ = ZEXT816(0);
  v161._0_16_ = ZEXT816(0);
  if v59 != 0 { // branch-flip
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,0);
    v82 = a7;
    if a2 as u64 & 0xffffff80 != 0 {
      /* kuna: unstructured goto to label_1060cbd2c */ panic!("kuna: unstructured goto to label_1060cbd2c");
    }
// label_1060cbd08:
    v44 = 0 >> (a2 as u64 & 0x3f);
    if a2 as u64 & 0x40 == 0 {
      v44 = 0 << (!(a2 as u32 & 0x7f) as u64 & 0x3f) | 0 >> (a2 as u64 & 0x3f);
    }
    if v44 & 1 == 0 {
      /* kuna: unstructured goto to label_1060cbd2c */ panic!("kuna: unstructured goto to label_1060cbd2c");
    }
  }
  else {
    if a2 as u64 & 0xffffff80 == 0 {
      /* kuna: unstructured goto to label_1060cbd08 */ panic!("kuna: unstructured goto to label_1060cbd08");
    }
// label_1060cbd2c:
    v68 = (a2 as u64 & 0x7f) as *mut *mut *mut *mut *mut *mut *mut u32;
    if a4 != a2 {
      /* kuna: unstructured goto to label_1060cc0f8 */ panic!("kuna: unstructured goto to label_1060cc0f8");
    }
  }
  v68 = (a2 as u64 & 0x7f) as *mut *mut *mut *mut *mut *mut *mut u32;
  if a4 < a2 {
    /* kuna: unstructured goto to label_1060cc114 */ panic!("kuna: unstructured goto to label_1060cc114");
  }
// label_1060cbd3c:
  if ((a4 as i32 != 0 && (a4 != a2)) && (*((a7 as i64 + a2 as i64) as *mut u8) <= 0xbf)) {
    /* kuna: unstructured goto to label_1060cc114 */ panic!("kuna: unstructured goto to label_1060cc114");
  }
  v45 = (a2 as u64 & 0xffffff80) as *mut *mut *mut *mut *mut *mut *mut u32;
  if ((0x80 - a1 as i64) as *mut *mut *mut *mut *mut *mut *mut u32) < a2 {
    v24._8_8_ = a2 as u64;
    v24._0_8_ = a7 as u64;
    /* kuna: unstructured goto to label_1060cc20c */ panic!("kuna: unstructured goto to label_1060cc20c");
  }
  v46 = a7;
  memcpy(&mut v52[a1 as i64],a7,a2 as u64);
  v20._0_4_ = a0 as i32 + a2 as i32;
  v24._8_8_ = a4 as u64;
  v24._0_8_ = a7 as u64;
  v159._8_8_ = v63 as u64;
  v159._0_8_ = v64 as u64;
  v49 = 1 << (v68 as u64 & 0x3f);
  v30 = v68 as u64 & 0x40 == 0;
  v44 = v49;
  if v30 {
    v44 = 0;
  }
  v160._8_8_ = v67 as u64;
  v160._0_8_ = v84 as u64;
  v72 = 0;
  if v30 {
    v72 = v49;
  }
  if v45 != core::ptr::null_mut__ {
    v72 = 0;
    v44 = 0;
  }
  v161._8_8_ = v83 as u64;
  v161._0_8_ = v85 as u64;
  v59 = a3 as u32;
  if (a4 == a2 || (v72 & v64 as u64 != 0 || v44 & v63 as u64 != 0)) {
    a0 = (a4 as i64 - a2 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
    if a0 == core::ptr::null_mut__ {
      v59 = 1;
    }
    if v59 & 1 == 0 {
      /* kuna: unstructured goto to label_1060cbde8 */ panic!("kuna: unstructured goto to label_1060cbde8");
    }
// label_1060cbdf4:
    v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
    v40 = (a7 as i64 + a2 as i64) as *mut ();
    if (0x81 as *mut *mut *mut *mut *mut *mut *mut u32) <= a0 {
      /* kuna: unstructured goto to label_1060cc258 */ panic!("kuna: unstructured goto to label_1060cc258");
    }
    memcpy(v24,v40,a0 as u64);
    v149 = v162;
    v150 = v163;
    v151 = v164;
    v152 = v165;
    v153 = v166;
    v154 = v167;
    v155 = v168;
    v156 = v169;
    v135 = SUB164(v24._0_16_,4);
    v27 = SUB164(v24._0_16_,0);
    v137 = SUB164(v24._0_16_,0xc);
    v136 = SUB164(v24._0_16_,8);
    v139 = SUB164(v159._0_16_,4);
    v138 = SUB164(v159._0_16_,0);
    v141 = SUB164(v159._0_16_,0xc);
    v140 = SUB164(v159._0_16_,8);
    v145 = SUB164(v160._0_16_,0xc);
    v144 = SUB164(v160._0_16_,8);
    v143 = SUB164(v160._0_16_,4);
    v142 = SUB164(v160._0_16_,0);
    v25 = a0 as i32;
    v148 = SUB164(v161._0_16_,0xc);
    v147 = SUB168(v161._0_16_,4);
    v146 = SUB164(v161._0_16_,0);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE23advance_deletion_cursorB1a_(v24,v18);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE21remove_deletion_rangeB1a_(v18,v24,1);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE22collapse_deletion_rootB1a_(v18);
    v166 = v130;
    v167 = v131;
    v168 = v132;
    v169 = v133;
    v170 = v134;
    v162 = v126;
    v163 = v127;
    v164 = v128;
    v165 = v129;
    v24._4_4_ = v20._4_4_;
    v24._0_4_ = v20._0_4_;
    v24._8_8_ = v120;
    v159._0_16_ = v121._0_16_;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE11extend_withAB17_j1_EB1b_(v18,v24,1);
    v38 = &mut v25;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE11extend_withAB17_j1_EB1b_(v18,v38,1);
    return;
  }
  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,a2);
  a0 = (a4 as i64 - a2 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
  if a0 == core::ptr::null_mut__ {
    v59 = 1;
  }
  if v59 & 1 != 0 {
    /* kuna: unstructured goto to label_1060cbdf4 */ panic!("kuna: unstructured goto to label_1060cbdf4");
  }
// label_1060cbde8:
  if 0xc0 <= *((a7 as i64 + a2 as i64) as *mut u8) {
    /* kuna: unstructured goto to label_1060cbdf4 */ panic!("kuna: unstructured goto to label_1060cbdf4");
  }
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a7,a4,a2,a4,0x109946158);
  v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
  a1 = a7;
// label_1060cc1d8:
  v27 = ((v47 as u64) >> 0x20) as u32;
  v25 = v47 as i32;
  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(&mut v25,a2 as i64 - v63 as i64);
  v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
  v43 = (a2 as i64 - v63 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
  v84 = (v64 as i64 - v43 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
  if v43 <= v64 {
// label_1060cc040:
    if ((a2 == v63 || (v64 == v43)) || (0xc0 <= *((v45 as i64 + v43 as i64) as *mut u8))) {
      v40 = (v45 as i64 + v43 as i64) as *mut ();
      if v84 <= (0x80 as *mut *mut *mut *mut *mut *mut *mut u32) {
        a7 = v46;
// label_1060cc074:
        v27 = ((v47 as u64) >> 0x20) as u32;
        v25 = v47 as i32;
        v45 = v20 as *mut *mut *mut *mut *mut *mut *mut u32;
        memcpy(&mut v26,v40,v84 as u64);
        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE23advance_deletion_cursorB1a_(v24,v18);
        v66 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u32;
        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE21remove_deletion_rangeB1a_(v18,v24,1);
        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE22collapse_deletion_rootB1a_(v18);
        if v63 < a1 {
          /* kuna: unstructured goto to label_1060cb328 */ panic!("kuna: unstructured goto to label_1060cb328");
        }
// label_1060cb56c:
        a0 = core::ptr::null_mut__;
        v20._0_4_ = 0;
// label_1060cb574:
        v47 = a0;
        a2 = v63;
        v1 = v149;
        v2 = v150;
        v3 = v151;
        v4 = v152;
        v5 = v153;
        v6 = v154;
        v69 = v159._0_16_;
        v17 = v160._0_16_;
        v7 = v161._0_16_;
        v8 = v162;
        v9 = v163;
        v10 = v164;
        v11 = v165;
        v12 = v166;
        v13 = v167;
        v14 = v168;
        v15 = v169;
        v16 = v170;
        if a4 != core::ptr::null_mut__ {
          a1 = &mut v20[4] as *mut *mut *mut *mut *mut *mut *mut u32;
          v64 = 0x80 as *mut *mut *mut *mut *mut *mut *mut u32;
// label_1060cb370:
          v63 = a0;
          loop {
            v65 = v63 as i32;
            if v65 != 0x80 {
              v44 = v63 as u64 & 0xffffffff;
              v63 = (0x80 - v44) as *mut *mut *mut *mut *mut *mut *mut u32;
              a2 = v63;
              if a4 <= v63 {
                a2 = a4;
              }
              loop {
                v62 = a2 as i32;
                if a4 <= a2 {
                  if v63 < a2 {
                    /* kuna: unstructured goto to label_1060cc230 */ panic!("kuna: unstructured goto to label_1060cc230");
                  }
                  memcpy((a1 as i64 + v44) as *mut (),a3,a2 as u64);
                  v20._0_4_ = v65 + v62;
                  v40 = a3;
// label_1060cb44c:
                  v20._0_4_ = v65 + v62;
                  v47 = (v20._0_4_ as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
                  a3 = v40;
                  v1 = v149;
                  v2 = v150;
                  v3 = v151;
                  v4 = v152;
                  v5 = v153;
                  v6 = v154;
                  v69 = v159._0_16_;
                  v17 = v160._0_16_;
                  v7 = v161._0_16_;
                  v8 = v162;
                  v9 = v163;
                  v10 = v164;
                  v11 = v165;
                  v12 = v166;
                  v13 = v167;
                  v14 = v168;
                  v15 = v169;
                  v16 = v170;
                  v67 = v66;
                  /* kuna: unstructured goto to label_1060cb450 */ panic!("kuna: unstructured goto to label_1060cb450");
                }
                if 0xbf < *((a3 as i64 + a2 as i64) as *mut u8) {
                  if v63 < a2 {
                    /* kuna: unstructured goto to label_1060cc230 */ panic!("kuna: unstructured goto to label_1060cc230");
                  }
                  v40 = (a3 as i64 + a2 as i64) as *mut ();
                  memcpy((a1 as i64 + v44) as *mut (),a3,a2 as u64);
                  a0 = (((v65 + v62) as u32) as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
                  v20._0_4_ = v65 + v62;
                  a4 = (a4 as i64 - a2 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
                  v45 = v20 as *mut *mut *mut *mut *mut *mut *mut u32;
                  a3 = v40;
                  if a4 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_1060cb44c */ panic!("kuna: unstructured goto to label_1060cb44c");
                  }
                  /* kuna: unstructured goto to label_1060cb370 */ panic!("kuna: unstructured goto to label_1060cb370");
                }
                a2 = (a2 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u32;
                if !(a2 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            v166 = v130;
            v167 = v131;
            v168 = v132;
            v169 = v133;
            v170 = v134;
            v160._8_8_ = v123;
            v160._0_8_ = v122;
            v161._8_8_ = v125;
            v161._0_8_ = v124;
            v162 = v126;
            v163 = v127;
            v164 = v128;
            v165 = v129;
            v24._4_4_ = v20._4_4_;
            v24._0_4_ = v20._0_4_;
            v24._8_8_ = v120;
            v159._0_16_ = v121._0_16_;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE11extend_withAB17_j1_EB1b_(v18,v24,1);
            v63 = core::ptr::null_mut__;
            v20._0_4_ = 0;
          }
        }
// label_1060cb450:
        a0 = v47;
        v63 = a2;
        v149 = v1;
        v150 = v2;
        v151 = v3;
        v152 = v4;
        v153 = v5;
        v154 = v6;
        v159._0_16_ = v69;
        v160._0_16_ = v17;
        v161._0_16_ = v7;
        v162 = v8;
        v163 = v9;
        v164 = v10;
        v165 = v11;
        v166 = v12;
        v167 = v13;
        v168 = v14;
        v169 = v15;
        v170 = v16;
        if v66 as u64 & 1 != 0 {
          *((v45 as i64 + 0xd4) as *mut u64) = v112;
          *((v45 as i64 + 0xdc) as *mut u64) = v113;
          *((v45 as i64 + 0xe4) as *mut u64) = v114;
          *((v45 as i64 + 0xec) as *mut u64) = v115;
          *((v45 as i64 + 0xf4) as *mut u64) = v116;
          *((v45 as i64 + 0xfc) as *mut u64) = v117;
          v155 = v118;
          v156 = v119;
          v135 = ((v26 as u64) >> 0x20) as u32;
          v27 = v26 as u32;
          v137 = ((v106 as u64) >> 0x20) as u32;
          v136 = v106 as u32;
          v139 = ((v107 as u64) >> 0x20) as u32;
          v138 = v107 as u32;
          v141 = ((v108 as u64) >> 0x20) as u32;
          v140 = v108 as u32;
          v143 = ((v109 as u64) >> 0x20) as u32;
          v142 = v109 as u32;
          v145 = ((v110 as u64) >> 0x20) as u32;
          v144 = v110 as u32;
          v25 = v84 as i32;
          v148 = SUB164(v111._0_16_,0xc);
          v147 = SUB168(v111._0_16_,4);
          v146 = SUB164(v111._0_16_,0);
          v157 = 0;
          v28 = 0;
          v23 = 0;
          v158 = 0;
          v24._0_16_ = ZEXT816(0);
          if v84 as i32 != 0 {
            v51 = 0;
            v85 = &mut v27 as *mut u8;
            a4 = (v84 as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut *mut u32;
            v69 = ZEXT816(0xefefefefefefefef);
            v63 = a4;
            v37 = v85;
            loop {
              v46 = v63;
              if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
                v46 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u32;
              }
              if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
                v36 = (v46 as u64 & 8) as *mut *mut *mut *mut *mut *mut *mut u32;
                v73 = *(v37 as *mut u64);
                v70 = v73 as u8;
                v74 = ((v73 as u64) >> 8) as u8;
                v75 = ((v73 as u64) >> 0x10) as u8;
                v76 = ((v73 as u64) >> 0x18) as u8;
                v77 = ((v73 as u64) >> 0x20) as u8;
                v78 = ((v73 as u64) >> 0x28) as u8;
                v79 = ((v73 as u64) >> 0x30) as u8;
                v80 = ((v73 as u64) >> 0x38) as u8;
                v49 = CONCAT17(-(SUB161(v69,7) < v80),CONCAT16(-(SUB161(v69,6) < v79),CONCAT15(-(SUB161(v69,5) < v78),CONCAT14(-(SUB161(v69,4) < v77),CONCAT13(-(SUB161(v69,3) < v76),CONCAT12(-(SUB161(v69,2) < v75),CONCAT11(-(SUB161(v69,1) < v74),-(SUB161(v69,0) < v70)))))))) & dat_10914d908;
                v44 = CONCAT17(-(v80 == 10),CONCAT16(-(v79 == 10),CONCAT15(-(v78 == 10),CONCAT14(-(v77 == 10),CONCAT13(-(v76 == 10),CONCAT12(-(v75 == 10),CONCAT11(-(v74 == 10),-(v70 == 10)))))))) & dat_10914d908;
                v72 = CONCAT17(-(0xbf < (v80 as u8)),CONCAT16(-(0xbf < (v79 as u8)),CONCAT15(-(0xbf < (v78 as u8)),CONCAT14(-(0xbf < (v77 as u8)),CONCAT13(-(0xbf < (v76 as u8)),CONCAT12(-(0xbf < (v75 as u8)),CONCAT11(-(0xbf < (v74 as u8)),-(0xbf < (v70 as u8))))))))) & dat_10914d908;
                v72 |= v72 >> 0x20;
                v72 |= v72 >> 0x10;
                v59 = v72 as u32 | (v72 >> 8) as u32;
                v57 = v59 as u8;
                v44 |= v44 >> 0x20;
                v44 |= v44 >> 0x10;
                v58 = v44 as u32 | (v44 >> 8) as u32;
                v31 = v58 as u8;
                v49 |= v49 >> 0x20;
                v49 |= v49 >> 0x10;
                v32 = v49 as u32 | (v49 >> 8) as u32;
                v34 = v32 as u8;
                if v46 != v36 {
                  v55 = &mut v37[v36 as i64];
                  /* kuna: unstructured goto to label_1060cb694 */ panic!("kuna: unstructured goto to label_1060cb694");
                }
              }
              else {
                v59 = 0;
                v58 = 0;
                v32 = 0;
                v36 = core::ptr::null_mut__;
                v55 = v37;
// label_1060cb694:
                loop {
                  v44 = v36 as u64 & 7;
                  v36 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u32;
                  v56 = &mut v55[1];
                  v70 = *v55;
                  v59 = ((0xbf < (v70 as u8)) as u32) << v44 | v59;
                  v57 = v59 as u8;
                  v58 = ((v70 == 10) as u32) << v44 | v58;
                  v31 = v58 as u8;
                  v32 = ((0xef < v70) as u32) << v44 | v32;
                  v34 = v32 as u8;
                  v55 = v56;
                  if !(v56 != &mut v37[v46 as i64]) {
                    break;
                  }
                }
              }
              if v51 == 0x10 {
                /* kuna: unstructured goto to label_1060cc14c */ panic!("kuna: unstructured goto to label_1060cc14c");
              }
              *((&mut v28 as i64 + v51) as *mut u8) = v57;
              *((&mut v23 as i64 + v51) as *mut u8) = v31;
              v24[v51] = v34;
              v51 += 1;
              v63 = (v63 as i64 - v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
              v37 = &mut v37[v46 as i64];
              if !(v63 != core::ptr::null_mut__) {
                break;
              }
            }
            v64 = core::ptr::null_mut__;
            v66 = core::ptr::null_mut__;
            v83 = core::ptr::null_mut__;
            v84 = core::ptr::null_mut__;
            v81 = core::ptr::null_mut__;
            v82 = core::ptr::null_mut__;
            a3 = 0x1 as *mut ();
            v61 = core::ptr::null_mut__;
            loop {
              loop {
                if v47 as i32 == 0x80 {
                  v166 = v130;
                  v167 = v131;
                  v168 = v132;
                  v169 = v133;
                  v170 = v134;
                  v160._8_8_ = v123;
                  v160._0_8_ = v122;
                  v161._8_8_ = v125;
                  v161._0_8_ = v124;
                  v162 = v126;
                  v163 = v127;
                  v164 = v128;
                  v165 = v129;
                  v24._4_4_ = v20._4_4_;
                  v24._0_4_ = v20._0_4_;
                  v24._8_8_ = v120;
                  v159._0_16_ = v121._0_16_;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE11extend_withAB17_j1_EB1b_(v18,v24,1);
                  a0 = core::ptr::null_mut__;
                  v47 = core::ptr::null_mut__;
                  v20._0_4_ = 0;
                }
                a1 = (v47 as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut *mut u32;
                v67 = (0x80 - a1 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
                v63 = v67;
                if ((a4 as i64 - v61 as i64) as *mut *mut *mut *mut *mut *mut *mut u32) <= v67 {
                  v63 = (a4 as i64 - v61 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
                }
                v63 = (v63 as i64 + v61 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
                v45 = v63;
                if v63 <= v61 {
                  break;
                }
                loop {
                  v45 = v63;
                  if a4 == v63 {
                    /* kuna: unstructured goto to label_1060cb804 */ panic!("kuna: unstructured goto to label_1060cb804");
                  }
                  v63 = (v63 as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut u32;
                  if !(v61 < v63) {
                    break;
                  }
                }
// label_1060cb80c:
                if v47 as i32 != 0 {
                  v166 = v130;
                  v167 = v131;
                  v168 = v132;
                  v169 = v133;
                  v170 = v134;
                  v160._8_8_ = v123;
                  v160._0_8_ = v122;
                  v161._8_8_ = v125;
                  v161._0_8_ = v124;
                  v162 = v126;
                  v163 = v127;
                  v164 = v128;
                  v165 = v129;
                  v24._4_4_ = v20._4_4_;
                  v24._0_4_ = v20._0_4_;
                  v24._8_8_ = v120;
                  v159._0_16_ = v121._0_16_;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE11extend_withAB17_j1_EB1b_(v18,v24,1);
                  a0 = core::ptr::null_mut__;
                  v20._0_4_ = 0;
                }
                v47 = core::ptr::null_mut__;
                v45 = v61;
                if a4 <= v61 {
                  /* kuna: unstructured goto to label_1060cb9b0 */ panic!("kuna: unstructured goto to label_1060cb9b0");
                }
              }
// label_1060cb804:
              v63 = v45;
              if v45 == v61 {
                /* kuna: unstructured goto to label_1060cb80c */ panic!("kuna: unstructured goto to label_1060cb80c");
              }
              v24._8_8_ = a4 as u64;
              v24._0_8_ = v85 as u64;
              v159._0_16_ = ZEXT816(0);
              v160._0_16_ = ZEXT816(0);
              v161._0_16_ = ZEXT816(0);
              if v61 != 0x80 as *mut *mut *mut *mut *mut *mut *mut u32 {
                if a4 != v61 { // branch-flip
                  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,v61);
                  if v45 as u64 & 0xffffff80 != 0 {
                    /* kuna: unstructured goto to label_1060cb8f8 */ panic!("kuna: unstructured goto to label_1060cb8f8");
                  }
// label_1060cb8d0:
                  v44 = 0 >> (v45 as u64 & 0x3f);
                  if v45 as u64 & 0x40 == 0 {
                    v44 = 0 << (!(v45 as u32 & 0x7f) as u64 & 0x3f) | 0 >> (v45 as u64 & 0x3f);
                  }
                  if v44 & 1 == 0 {
                    /* kuna: unstructured goto to label_1060cb8f8 */ panic!("kuna: unstructured goto to label_1060cb8f8");
                  }
                }
                else {
                  if v45 as u64 & 0xffffff80 == 0 {
                    /* kuna: unstructured goto to label_1060cb8d0 */ panic!("kuna: unstructured goto to label_1060cb8d0");
                  }
// label_1060cb8f8:
                  if v45 != a4 {
                    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,v45);
                  }
                }
                a0 = (v45 as i64 - v61 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
                if ((v45 < v61 || (a4 < v45)) || ((a4 != v61 && (((v61 != core::ptr::null_mut__ && ((v85[v61 as i64] as u8) <= 0xbf)) || ((v45 != a4 && ((v85[v45 as i64] as u8) <= 0xbf)))))))) {
                  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(&mut v27,a4,v61,v45,0x109946158);
// label_1060cbecc:
                  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992c5c0);
                  v36 = v39;
                  v46 = v50;
                  v45 = v61;
                  v43 = a1;
                  /* kuna: unstructured goto to label_1060cbee4 */ panic!("kuna: unstructured goto to label_1060cbee4");
                }
                v37 = &mut v85[v61 as i64];
                if a0 <= v67 {
                  /* kuna: unstructured goto to label_1060cb954 */ panic!("kuna: unstructured goto to label_1060cb954");
                }
                /* kuna: unstructured goto to label_1060cc208 */ panic!("kuna: unstructured goto to label_1060cc208");
              }
              a0 = core::ptr::null_mut__;
              v37 = 0x1 as *mut u8;
// label_1060cb954:
              memcpy(&mut (&mut v20[4])[a1 as i64],v37,a0 as u64);
              v20._0_4_ = v47 as i32 + a0 as i32;
              v47 = (v20._0_4_ as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
              a0 = v47;
              v61 = v45;
              if !(v45 < a4) {
                break;
              }
            }
          }
        }
// label_1060cb9b0:
        if a0 as u32 == 0 {
          return;
        }
        if (a0 as u32) <= 0x3f {
          v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(v88,0x10994f468) as *mut u32;
          v47 = a0;
          if v89 != 0 {
            v45 = ((v89 as u64) << 3) as *mut *mut *mut *mut *mut *mut *mut u32;
            a4 = 0x10994f468 as *mut *mut *mut *mut *mut *mut *mut u32;
            v46 = v68;
            loop {
              v68 = &mut v46[1];
              v46 = *v46 as *mut *mut *mut *mut *mut *mut *mut u32;
              a2 = v63;
              if *v33 & 1 != 0 {
                /* kuna: unstructured goto to label_1060cba28 */ panic!("kuna: unstructured goto to label_1060cba28");
              }
              v36 = (v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
              v43 = a1;
              if v36 <= v46 {
                break;
              }
              v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v33[v46 as i64 * 2 + 0x1c8],0x10994f468) as *mut u32;
              v45 = &mut v45[-1];
              v46 = v68;
              if v45 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1060cba10 */ panic!("kuna: unstructured goto to label_1060cba10");
              }
            }
// label_1060cbee4:
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v36,0x1099301d0);
            v44 = v53;
            a2 = v63;
            a1 = v43;
            v46 = v67;
            v69 = v24._0_16_;
            v17 = v159._0_16_;
            v63 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
// label_1060cbef4:
            v159._0_16_ = v17;
            v24._0_16_ = v69;
            v27 = ((v63 as u64) >> 0x20) as u32;
            v25 = v63 as i32;
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,0);
            v69 = v24._0_16_;
            v17 = v159._0_16_;
            v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
            if a0 as u64 & 0xffffff80 != 0 {
// label_1060cb4d0:
              v159._0_16_ = v17;
              v24._0_16_ = v69;
              v63 = v84;
              if a0 != v46 {
                /* kuna: unstructured goto to label_1060cc0b4 */ panic!("kuna: unstructured goto to label_1060cc0b4");
              }
// label_1060cbf4c:
              v30 = a0 == v46;
              v40 = v24._0_8_ as *mut ();
              v67 = v46;
              if a0 > v46 {
                /* kuna: unstructured goto to label_1060cc0dc */ panic!("kuna: unstructured goto to label_1060cc0dc");
              }
// label_1060cbf58:
              v27 = ((v47 as u64) >> 0x20) as u32;
              v25 = v47 as i32;
              if !v30 {
                v67 = v46;
                if *((v40 as i64 + a0 as i64) as *mut u8) <= 0xbf {
                  /* kuna: unstructured goto to label_1060cc0dc */ panic!("kuna: unstructured goto to label_1060cc0dc");
                }
              }
              if (0x81 as *mut *mut *mut *mut *mut *mut *mut u32) <= a0 {
                v24._8_8_ = a0 as u64; // return-dupe
                v24._0_8_ = v40 as u64;
                v27 = ((v47 as u64) >> 0x20) as u32; // return-dupe
                v25 = v47 as i32;
                __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1091e4013,0x2b,v24,0x10993d4b0,0x10993ec70); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              memcpy(&mut v29,v40,a0 as u64);
              v46 = a7;
              v36 = v82;
              v52 = v81;
              v67 = v83;
              v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
// label_1060cbf90:
              v27 = ((v47 as u64) >> 0x20) as u32;
              v25 = v47 as i32;
              if v46 <= a2 {
                /* kuna: unstructured goto to label_1060cbfb8 */ panic!("kuna: unstructured goto to label_1060cbfb8");
              }
              v43 = (a2 as i64 - v63 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
              if v43 == 0x80 as *mut *mut *mut *mut *mut *mut *mut u32 {
                v84 = core::ptr::null_mut__;
                v40 = 0x1 as *mut ();
                a7 = v46;
                /* kuna: unstructured goto to label_1060cc074 */ panic!("kuna: unstructured goto to label_1060cc074");
              }
              v49 = 1 << (v43 as u64 & 0x3f);
              v30 = v43 as u64 & 0x40 == 0;
              v44 = v49;
              if v30 {
                v44 = 0;
              }
              v72 = 0;
              if v30 {
                v72 = v49;
              }
              if v43 as u64 & 0xffffff80 != 0 {
                v72 = 0;
                v44 = 0;
              }
              if v64 != v43 && (v36 as u64 & v72 == 0 && v52 as u64 & v44 == 0) {
                /* kuna: unstructured goto to label_1060cc1d8 */ panic!("kuna: unstructured goto to label_1060cc1d8");
              }
              v84 = (v64 as i64 - v43 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
              if v64 >= v43 {
                /* kuna: unstructured goto to label_1060cc040 */ panic!("kuna: unstructured goto to label_1060cc040");
              }
              /* kuna: unstructured goto to label_1060cc1f0 */ panic!("kuna: unstructured goto to label_1060cc1f0");
            }
// label_1060cbf18:
            v159._0_16_ = v17;
            v24._0_16_ = v69;
            v49 = v44 >> (a0 as u64 & 0x3f);
            if a0 as u64 & 0x40 == 0 {
              v49 = (v44 << 1) << (!(a0 as u32 & 0x7f) as u64 & 0x3f) | (v66 as u64) >> (a0 as u64 & 0x3f);
            }
            v63 = v84;
            if (v49 & 1 != 0 || (a0 == v46)) {
              /* kuna: unstructured goto to label_1060cbf4c */ panic!("kuna: unstructured goto to label_1060cbf4c");
            }
// label_1060cc0b4:
            v27 = ((v47 as u64) >> 0x20) as u32;
            v25 = v47 as i32;
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,a0);
            v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
            v30 = a0 == v46;
            v40 = v24._0_8_ as *mut ();
            v63 = v84;
            v67 = v46;
            if v46 >= a0 {
              /* kuna: unstructured goto to label_1060cbf58 */ panic!("kuna: unstructured goto to label_1060cbf58");
            }
// label_1060cc0dc:
            v27 = ((v47 as u64) >> 0x20) as u32;
            v25 = v47 as i32;
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v40,v67,0,a0,0x109946158);
            v52 = v54;
// label_1060cc0f8:
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,a2);
            v81 = v52;
            v82 = a7;
            if a4 < a2 {
// label_1060cc114:
              __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a7,a4,0,a2,0x109946158);
              loop {
                __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v67,v64,a1,v64,0x109946158);
                v66 = v63;
// label_1060cc14c:
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0x10,0x10,0x10993d6a0);
// label_1060cc160:
                __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v24,a1);
                if !((a1 != core::ptr::null_mut__ && (v63 = v66, *((v67 as i64 + a1 as i64) as *mut u8) <= 0xbf))) {
                  break;
                }
              }
              v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
              v40 = (v67 as i64 + a1 as i64) as *mut ();
              if (0x81 as *mut *mut *mut *mut *mut *mut *mut u32) <= a2 {
                v24._8_8_ = a2 as u64;
                v24._0_8_ = v40 as u64;
                v27 = ((v47 as u64) >> 0x20) as u32;
                v25 = v47 as i32;
                __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1091e4013,0x2b,v24,0x10993d4b0,0x10993ec70);
              }
              /* kuna: unstructured goto to label_1060cb530 */ panic!("kuna: unstructured goto to label_1060cb530");
            }
            /* kuna: unstructured goto to label_1060cbd3c */ panic!("kuna: unstructured goto to label_1060cbd3c");
          }
          /* kuna: unstructured goto to label_1060cba10 */ panic!("kuna: unstructured goto to label_1060cba10");
        }
        /* kuna: unstructured goto to label_1060cbaac */ panic!("kuna: unstructured goto to label_1060cbaac");
      }
      v24._8_8_ = v84 as u64;
      v24._0_8_ = v40 as u64;
      v27 = ((v47 as u64) >> 0x20) as u32;
      v25 = v47 as i32;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1091e4013,0x2b,v24,0x10993d4b0,0x10993ec70);
    }
  }
// label_1060cc1f0:
  v27 = ((v47 as u64) >> 0x20) as u32;
  v25 = v47 as i32;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v45,v64,v43,v64,0x109946158);
  v37 = v41;
  v45 = a2;
// label_1060cc208:
  v24._8_8_ = a0 as u64;
  v24._0_8_ = v37 as u64;
  a2 = v45;
// label_1060cc20c:
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueretained_insertion_range_splits_a_UTF_8_characterretained_insertion_ranges_must_be_ordered__disjoint__and_within_the_payloadcaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagea_complete_insertion_payload_must_be_retainablesparse_overlay_patch_addresses_past_its_base_overlay_s_visible_extentunbounded_sparse_overlay_base_run_is_not_the_final_runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position_,0x2b,v24,0x10993bc00,0x109945ec0);
// label_1060cc230:
  v24._8_8_ = a2 as u64;
  v24._0_8_ = a3 as u64;
// label_1060cc234:
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueretained_insertion_range_splits_a_UTF_8_characterretained_insertion_ranges_must_be_ordered__disjoint__and_within_the_payloadcaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagea_complete_insertion_payload_must_be_retainablesparse_overlay_patch_addresses_past_its_base_overlay_s_visible_extentunbounded_sparse_overlay_base_run_is_not_the_final_runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position_,0x2b,v24,0x10993bc00,0x109945ed8);
  v47 = CONCAT44(v27,v25) as *mut *mut *mut *mut *mut *mut *mut u32;
  v40 = v42;
// label_1060cc258:
  v24._8_8_ = a0 as u64;
  v24._0_8_ = v40 as u64;
  v27 = ((v47 as u64) >> 0x20) as u32;
  v25 = v47 as i32;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1091e4013,0x2b,v24,0x10993d4b0,0x10993ec70);
// label_1060caf28:
  v46 = v63;
  if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
    v46 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u32;
  }
  if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
    v36 = (v46 as u64 & 8) as *mut *mut *mut *mut *mut *mut *mut u32;
    v71 = *v47;
    v70 = v71 as u8;
    v74 = ((v71 as u64) >> 8) as u8;
    v75 = ((v71 as u64) >> 0x10) as u8;
    v76 = ((v71 as u64) >> 0x18) as u8;
    v77 = ((v71 as u64) >> 0x20) as u8;
    v78 = ((v71 as u64) >> 0x28) as u8;
    v79 = ((v71 as u64) >> 0x30) as u8;
    v80 = ((v71 as u64) >> 0x38) as u8;
    v49 = CONCAT17(-(SUB161(v69,7) < v80),CONCAT16(-(SUB161(v69,6) < v79),CONCAT15(-(SUB161(v69,5) < v78),CONCAT14(-(SUB161(v69,4) < v77),CONCAT13(-(SUB161(v69,3) < v76),CONCAT12(-(SUB161(v69,2) < v75),CONCAT11(-(SUB161(v69,1) < v74),-(SUB161(v69,0) < v70)))))))) & dat_10914d908;
    v44 = CONCAT17(-(v80 == 10),CONCAT16(-(v79 == 10),CONCAT15(-(v78 == 10),CONCAT14(-(v77 == 10),CONCAT13(-(v76 == 10),CONCAT12(-(v75 == 10),CONCAT11(-(v74 == 10),-(v70 == 10)))))))) & dat_10914d908;
    v72 = CONCAT17(-(0xbf < (v80 as u8)),CONCAT16(-(0xbf < (v79 as u8)),CONCAT15(-(0xbf < (v78 as u8)),CONCAT14(-(0xbf < (v77 as u8)),CONCAT13(-(0xbf < (v76 as u8)),CONCAT12(-(0xbf < (v75 as u8)),CONCAT11(-(0xbf < (v74 as u8)),-(0xbf < (v70 as u8))))))))) & dat_10914d908;
    v72 |= v72 >> 0x20;
    v72 |= v72 >> 0x10;
    v58 = v72 as u32 | (v72 >> 8) as u32;
    v57 = v58 as u8;
    v44 |= v44 >> 0x20;
    v44 |= v44 >> 0x10;
    v32 = v44 as u32 | (v44 >> 8) as u32;
    v31 = v32 as u8;
    v49 |= v49 >> 0x20;
    v49 |= v49 >> 0x10;
    v35 = v49 as u32 | (v49 >> 8) as u32;
    v34 = v35 as u8;
    if v46 != v36 {
      v43 = (v47 as i64 + v36 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
      /* kuna: unstructured goto to label_1060cafb4 */ panic!("kuna: unstructured goto to label_1060cafb4");
    }
  }
  else {
    v58 = 0;
    v32 = 0;
    v35 = 0;
    v36 = core::ptr::null_mut__;
    v43 = v47;
// label_1060cafb4:
    loop {
      v44 = v36 as u64 & 7;
      v36 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u32;
      v60 = (v43 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u32;
      v70 = *(v43 as *mut u8);
      v58 = ((0xbf < (v70 as u8)) as u32) << v44 | v58;
      v57 = v58 as u8;
      v32 = ((v70 == 10) as u32) << v44 | v32;
      v31 = v32 as u8;
      v35 = ((0xef < v70) as u32) << v44 | v35;
      v34 = v35 as u8;
      v43 = v60;
      if !(v60 != (v47 as i64 + v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32) {
        break;
      }
    }
  }
  v66 = v90;
  if v51 == 0x10 {
    /* kuna: unstructured goto to label_1060cc14c */ panic!("kuna: unstructured goto to label_1060cc14c");
  }
  *((&mut v23 as i64 + v51) as *mut u8) = v57;
  v20[v51] = v31;
  v24[v51] = v34;
  v51 += 1;
  v63 = (v63 as i64 - v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
  v47 = (v47 as i64 + v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
  if v63 == core::ptr::null_mut__ {
// label_1060cb470:
    v52 = core::ptr::null_mut__;
    v36 = core::ptr::null_mut__;
    v138 = 0;
    v137 = 0;
    v140 = 0;
    v139 = 0;
    v142 = 0;
    v141 = 0;
    v144 = 0;
    v143 = 0;
    v146 = 0;
    v145 = 0;
    v147 = 0;
    v27 = ((v45 as u64) >> 0x20) as u32;
    v25 = v45 as i32;
    v136 = 0;
    v135 = v59;
    a0 = (a1 as i64 - v90 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
    v85 = CONCAT44(v85._4_4_,(v90 <= a1 && a0 != core::ptr::null_mut__) as u32) as *mut u8;
    v46 = a7;
    v63 = v90;
    v47 = v45;
    if v90 > a1 || a0 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1060cbf90 */ panic!("kuna: unstructured goto to label_1060cbf90");
    }
    v84 = v90;
    v44 = 0;
    v24._8_4_ = v59;
    v24._0_8_ = v45 as u64;
    v24._12_4_ = 0;
    v69 = v24._0_16_;
    v159._0_16_ = ZEXT816(0) << 0x40;
    v17 = v159._0_16_;
    v160._0_16_ = ZEXT816(0) << 0x40;
    v161._0_16_ = ZEXT816(0);
    v159._0_8_ = 0;
    v24._12_4_ = 0;
    v81 = core::ptr::null_mut__;
    v82 = core::ptr::null_mut__;
    v66 = v159._0_8_ as *mut *mut *mut *mut *mut *mut *mut u32;
    v46 = v24._8_8_ as *mut *mut *mut *mut *mut *mut *mut u32;
    v83 = v67;
    v63 = v45;
    if v24._8_8_ as *mut *mut *mut *mut *mut *mut *mut u32 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1060cbef4 */ panic!("kuna: unstructured goto to label_1060cbef4");
    }
    if a0 as u64 & 0xffffff80 == 0 {
      /* kuna: unstructured goto to label_1060cbf18 */ panic!("kuna: unstructured goto to label_1060cbf18");
    }
    /* kuna: unstructured goto to label_1060cb4d0 */ panic!("kuna: unstructured goto to label_1060cb4d0");
  }
  /* kuna: unstructured goto to label_1060caf28 */ panic!("kuna: unstructured goto to label_1060caf28");
// label_1060cbfb8:
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE23advance_deletion_cursorB1a_(v24,v18);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE21remove_deletion_rangeB1a_(v18,v24,1);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE22collapse_deletion_rootB1a_(v18);
  v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(v88,0x10994f468) as *mut u32;
  v47 = a0;
  a7 = v46;
  v66 = v63;
// label_1060cb060:
  v63 = a2;
  v45 = v20 as *mut *mut *mut *mut *mut *mut *mut u32;
  if v89 != 0 {
    v45 = v20 as *mut *mut *mut *mut *mut *mut *mut u32;
    v64 = ((v89 as u64) << 3) as *mut *mut *mut *mut *mut *mut *mut u32;
    v46 = v68;
    loop {
      v66 = &mut v46[1];
      v46 = *v46 as *mut *mut *mut *mut *mut *mut *mut u32;
      v47 = a0;
      if *v33 & 1 != 0 {
        break;
      }
      v36 = (v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
      v43 = 0x10994f468 as *mut *mut *mut *mut *mut *mut *mut u32;
      if v36 <= v46 {
        /* kuna: unstructured goto to label_1060cbee4 */ panic!("kuna: unstructured goto to label_1060cbee4");
      }
      v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v33[v46 as i64 * 2 + 0x1c8],0x10994f468) as *mut u32;
      v64 = &mut v64[-1];
      v46 = v66;
      if v64 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1060cba10 */ panic!("kuna: unstructured goto to label_1060cba10");
      }
    }
    if v46 < ((v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32) && v90 < v63 {
      v24._0_8_ = v67 as u64;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1b_7storage16StorageAllocatorE11remove_withINtNvMsr_B6_IBM_pppE6remove14UnitSeekTargetjEEB1b_(v18,v24,1,1);
    }
    v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(v88,0x10994f468) as *mut u32;
    if v89 != 0 {
      v64 = ((v89 as u64) << 3) as *mut *mut *mut *mut *mut *mut *mut u32;
      a1 = 0x10994f468 as *mut *mut *mut *mut *mut *mut *mut u32;
      v46 = v68;
      loop {
        v66 = &mut v46[1];
        v46 = *v46 as *mut *mut *mut *mut *mut *mut *mut u32;
        if *v33 & 1 != 0 {
          a2 = v46;
          if ((v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32) <= v46 {
// label_1060cb318:
            v66 = core::ptr::null_mut__;
            v84 = a2;
            if v85 as i32 != 0 {
              /* kuna: unstructured goto to label_1060cb328 */ panic!("kuna: unstructured goto to label_1060cb328");
            }
            /* kuna: unstructured goto to label_1060cb56c */ panic!("kuna: unstructured goto to label_1060cb56c");
          }
          a1 = (v63 as i64 - v90 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
          if v90 <= v63 && a1 != core::ptr::null_mut__ { // branch-flip
            v64 = (v33[v46 as i64 * 0x21 + 0x1c7] as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
            a2 = (v64 as i64 - a1 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
            v66 = ((a1 <= v64 && a2 != core::ptr::null_mut__) as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
            v84 = v64;
            if a1 > v64 || a2 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1060cb540 */ panic!("kuna: unstructured goto to label_1060cb540");
            }
          }
          else {
            v59 = v33[v46 as i64 * 0x21 + 0x1c7];
            a2 = (v59 as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
            if 0x3f < v59 {
              /* kuna: unstructured goto to label_1060cb318 */ panic!("kuna: unstructured goto to label_1060cb318");
            }
            a1 = core::ptr::null_mut__;
            v66 = ((a2 != core::ptr::null_mut__) as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
            v64 = a2;
            v84 = a2;
            if a2 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1060cb540 */ panic!("kuna: unstructured goto to label_1060cb540");
            }
          }
          v51 = 0;
          v67 = &mut v33[v46 as i64 * 0x21 + 0x1c8] as *mut *mut *mut *mut *mut *mut *mut u32;
          v23 = 0;
          v158 = 0;
          v120 = 0;
          v20._4_4_ = 0;
          v20._0_4_ = 0;
          v69 = ZEXT816(0xefefefefefefefef);
          v136 = 0;
          v135 = 0;
          v27 = 0;
          v25 = 0;
          v63 = v64;
          v47 = v67;
          /* kuna: unstructured goto to label_1060cb1dc */ panic!("kuna: unstructured goto to label_1060cb1dc");
        }
        v36 = (v33[0x1c6] as u64) as *mut *mut *mut *mut *mut *mut *mut u32;
        v43 = 0x10994f468 as *mut *mut *mut *mut *mut *mut *mut u32;
        if v36 <= v46 {
          /* kuna: unstructured goto to label_1060cbee4 */ panic!("kuna: unstructured goto to label_1060cbee4");
        }
        v33 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v33[v46 as i64 * 2 + 0x1c8],0x10994f468) as *mut u32;
        v64 = &mut v64[-1];
        v46 = v66;
        if v64 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1060cba10 */ panic!("kuna: unstructured goto to label_1060cba10");
        }
      }
    }
  }
  /* kuna: unstructured goto to label_1060cba10 */ panic!("kuna: unstructured goto to label_1060cba10");
  loop {
    if v51 == 0x10 {
      /* kuna: unstructured goto to label_1060cc14c */ panic!("kuna: unstructured goto to label_1060cc14c");
    }
    *((&mut v23 as i64 + v51) as *mut u8) = v57;
    v20[v51] = v31;
    *((&mut v25 as i64 + v51) as *mut u8) = v34;
    v51 += 1;
    v63 = (v63 as i64 - v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
    v47 = (v47 as i64 + v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
    if v63 == core::ptr::null_mut__ {
      break;
    }
// label_1060cb1dc:
    v46 = v63;
    if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
      v46 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u32;
    }
    if (0x8 as *mut *mut *mut *mut *mut *mut *mut u32) <= v63 {
      v36 = (v46 as u64 & 8) as *mut *mut *mut *mut *mut *mut *mut u32;
      v71 = *v47;
      v70 = v71 as u8;
      v74 = ((v71 as u64) >> 8) as u8;
      v75 = ((v71 as u64) >> 0x10) as u8;
      v76 = ((v71 as u64) >> 0x18) as u8;
      v77 = ((v71 as u64) >> 0x20) as u8;
      v78 = ((v71 as u64) >> 0x28) as u8;
      v79 = ((v71 as u64) >> 0x30) as u8;
      v80 = ((v71 as u64) >> 0x38) as u8;
      v49 = CONCAT17(-(SUB161(v69,7) < v80),CONCAT16(-(SUB161(v69,6) < v79),CONCAT15(-(SUB161(v69,5) < v78),CONCAT14(-(SUB161(v69,4) < v77),CONCAT13(-(SUB161(v69,3) < v76),CONCAT12(-(SUB161(v69,2) < v75),CONCAT11(-(SUB161(v69,1) < v74),-(SUB161(v69,0) < v70)))))))) & dat_10914d908;
      v44 = CONCAT17(-(v80 == 10),CONCAT16(-(v79 == 10),CONCAT15(-(v78 == 10),CONCAT14(-(v77 == 10),CONCAT13(-(v76 == 10),CONCAT12(-(v75 == 10),CONCAT11(-(v74 == 10),-(v70 == 10)))))))) & dat_10914d908;
      v72 = CONCAT17(-(0xbf < (v80 as u8)),CONCAT16(-(0xbf < (v79 as u8)),CONCAT15(-(0xbf < (v78 as u8)),CONCAT14(-(0xbf < (v77 as u8)),CONCAT13(-(0xbf < (v76 as u8)),CONCAT12(-(0xbf < (v75 as u8)),CONCAT11(-(0xbf < (v74 as u8)),-(0xbf < (v70 as u8))))))))) & dat_10914d908;
      v72 |= v72 >> 0x20;
      v72 |= v72 >> 0x10;
      v59 = v72 as u32 | (v72 >> 8) as u32;
      v57 = v59 as u8;
      v44 |= v44 >> 0x20;
      v44 |= v44 >> 0x10;
      v58 = v44 as u32 | (v44 >> 8) as u32;
      v31 = v58 as u8;
      v49 |= v49 >> 0x20;
      v49 |= v49 >> 0x10;
      v32 = v49 as u32 | (v49 >> 8) as u32;
      v34 = v32 as u8;
      if v46 != v36 {
        v43 = (v47 as i64 + v36 as i64) as *mut *mut *mut *mut *mut *mut *mut u32;
        /* kuna: unstructured goto to label_1060cb268 */ panic!("kuna: unstructured goto to label_1060cb268");
      }
    }
    else {
      v59 = 0;
      v58 = 0;
      v32 = 0;
      v36 = core::ptr::null_mut__;
      v43 = v47;
// label_1060cb268:
      loop {
        v44 = v36 as u64 & 7;
        v36 = (v36 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u32;
        v60 = (v43 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u32;
        v70 = *(v43 as *mut u8);
        v59 = ((0xbf < (v70 as u8)) as u32) << v44 | v59;
        v57 = v59 as u8;
        v58 = ((v70 == 10) as u32) << v44 | v58;
        v31 = v58 as u8;
        v32 = ((0xef < v70) as u32) << v44 | v32;
        v34 = v32 as u8;
        v43 = v60;
        if !(v60 != (v47 as i64 + v46 as i64) as *mut *mut *mut *mut *mut *mut *mut u32) {
          break;
        }
      }
    }
  }
  v159._0_16_ = ZEXT816(0);
  v160._0_16_ = ZEXT816(0);
  v161._0_16_ = ZEXT816(0);
  v24._8_8_ = v64 as u64;
  v24._0_8_ = v67 as u64;
  if a1 != 0x80 as *mut *mut *mut *mut *mut *mut *mut u32 {
    /* kuna: unstructured goto to label_1060cc160 */ panic!("kuna: unstructured goto to label_1060cc160");
  }
  a2 = core::ptr::null_mut__;
  v40 = 0x1 as *mut ();
// label_1060cb530:
  memcpy(&mut v26,v40,a2 as u64);
  v84 = a2;
// label_1060cb540:
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE23advance_deletion_cursorB1a_(v24,v18);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE21remove_deletion_rangeB1a_(v18,v24,1);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB1a_7storage16StorageAllocatorE22collapse_deletion_rootB1a_(v18);
  v63 = a2;
  if v85 as u64 & 1 == 0 {
    /* kuna: unstructured goto to label_1060cb56c */ panic!("kuna: unstructured goto to label_1060cb56c");
  }
// label_1060cb328:
  *((v45 as i64 + 0x44) as *mut u64) = v98;
  *((v45 as i64 + 0x4c) as *mut u64) = v99;
  *((v45 as i64 + 0x54) as *mut u64) = v100;
  *((v45 as i64 + 0x5c) as *mut u64) = v101;
  *((v45 as i64 + 100) as *mut u64) = v102;
  *((v45 as i64 + 0x6c) as *mut u64) = v103;
  *((v45 as i64 + 0x74) as *mut u64) = v104;
  *((v45 as i64 + 0x7c) as *mut u64) = v105;
  *((v45 as i64 + 4) as *mut u64) = v29;
  *((v45 as i64 + 0xc) as *mut u64) = v92;
  *((v45 as i64 + 0x14) as *mut u64) = v93;
  *((v45 as i64 + 0x1c) as *mut u64) = v94;
  *((v45 as i64 + 0x24) as *mut u64) = v95;
  *((v45 as i64 + 0x2c) as *mut u64) = v96;
  v20._0_4_ = a0 as u32;
  *((v45 as i64 + 0x34) as *mut [u8; 16]) = v97._0_16_;
  /* kuna: unstructured goto to label_1060cb574 */ panic!("kuna: unstructured goto to label_1060cb574");
}
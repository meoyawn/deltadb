// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1018a32dc
// Symbol: __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE8from_strCs53szLVEzziU_11licenses_ui
// Demangled: <deltadb::rope::Rope<delta_collections::allocator::ArcAllocator>>::from_str

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE8from_strCs53szLVEzziU_11licenses_ui(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut u64)
{
  let mut v1: *mut u32; // x20
  let mut v2: u64; // x28
  let mut v3: u64; // x8
  let mut v4: u32; // w12 | w13 | w21 | w22
  let mut v5: bool; // tmp
  let mut v6: [u8; 16]; // d1 | q0 | stack - 0x100 | stack - 0x190 | stack - 0x260 | stack - 0x320 | stack - 0x324 | stack - 0xf8 | w23 | w8 | w9 | x0 | x1 | x20 | x21 | x23 | x25 | x8 | x9
  let mut v7: u32; // stack - 0x190
  let mut v8: *mut [u8; 16]; // d0 | stack - 0x4d0 | x0
  let mut v9: [u64; 8]; // stack - 0x498
  let mut v10: u64; // stack - 0x4a8
  let mut v11: [u64; 16]; // stack - 0x438
  let mut v12: [u8; 16]; // q1 | stack - 0x190 | stack - 0x3a8 | w8 | x0 | x24
  let mut v13: [u8; 16]; // q1 | stack - 0x190 | stack - 0x3a8
  let mut v14: [u8; 12]; // stack - 0x320
  let mut v15: i64; // d0 | stack - 0x100 | stack - 0x220 | x9
  let mut v16: u64; // d0 | d1 | stack - 0x100 | stack - 0x2a0
  let mut v17: *mut (); // d1 | stack - 0x100 | stack - 0x260 | x1
  let mut v18: bool; // tmpzr | zr
  let mut v19: *mut [u8; 16]; // stack - 0x4d0 | x0 | x10 | x12 | x9
  let mut v20: u64; // x0 | x10 | x11 | x12 | x19 | x8 | x9
  let mut v21: u64; // stack - 0x180 | stack - 0x4d8 | x1 | x10 | x12 | x13 | x15 | x19 | x8 | x9
  let mut v22: *mut (); // stack - 0x100 | x1
  let mut v23: *mut u8; // x1
  let mut v24: *mut (); // x1
  let mut v25: *mut (); // x1
  let mut v26: i64; // stack - 0x190 | x0 | x10 | x8
  let mut v27: i64; // x10 | x8
  let mut v28: u64; // x12 | x13 | x8 | x9
  let mut v29: *mut *mut [u8; 16]; // stack - 0x448 | x10 | x12 | x9
  let mut v30: *mut [u8; 16]; // x9
  let mut v31: *mut u64; // x14
  let mut v32: *mut u64; // x14
  let mut v33: u64; // x15
  let mut v34: u64; // x15
  let mut v35: *mut u64; // stack - 0x208 | stack - 0x3b8 | x19
  let mut v36: *mut u64; // q1 | stack - 0x188 | stack - 0x218 | stack - 0x258 | stack - 0x4e0 | stack - 0x4e8 | stack - 0x4f0 | stack - 0xf8 | x10 | x11 | x14 | x15 | x21 | x22 | x24 | x25 | x28 | x8 | x9
  let mut v37: *mut u64; // stack - 0x188 | stack - 0x210 | x22 | x8
  let mut v38: *mut u64; // q1 | stack - 0x258 | stack - 0xf8 | x21 | x22
  let mut v39: *mut u64; // q0 | q1 | stack - 0x100 | stack - 0x208 | stack - 0x218 | stack - 0x288 | stack - 0x298 | stack - 0x3b8 | stack - 0x4e8 | stack - 0x4f0 | stack - 0xe8 | stack - 0xf8 | x0 | x1 | x10 | x11 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x28 | x9
  let mut v40: *mut u64; // d1 | q0 | stack - 0x210 | stack - 0x218 | stack - 0x4f0 | stack - 0xf0 | stack - 0xf8 | x1 | x22 | x23 | x28 | x8
  let mut v41: *mut u64; // d0 | stack - 0x218 | stack - 0x250 | stack - 0x290 | stack - 0x4e0 | stack - 0x4e8 | stack - 0xf0 | stack - 0xf8 | x1 | x10 | x11 | x20 | x21 | x23 | x24 | x28 | x8 | x9
  let mut v42: *mut u64; // stack - 0x4e8 | stack - 0xf8 | x10 | x11 | x24 | x9
  let mut v43: u64; // x12 | x16 | x24 | x8 | x9
  let mut v44: *mut u64; // stack - 0x4f0 | x14 | x21 | x25
  let mut v45: *mut u64; // q1 | stack - 0x298 | stack - 0xf8 | x20 | x25
  let mut v46: *mut u64; // x23 | x26 | x8 | x9
  let mut v47: *mut u64; // q0 | stack - 0x248 | stack - 0xe8 | x26
  let mut v48: *mut u64; // q0 | stack - 0x248 | stack - 0xe8 | x26
  let mut v49: *mut u64; // x27 | x9
  let mut v50: *mut u64; // d0 | q0 | q1 | stack - 0x208 | stack - 0x248 | stack - 0x250 | stack - 0x288 | stack - 0xe8 | stack - 0xf0 | x19 | x24 | x27 | x8 | x9
  let mut v51: [u8; 16]; // d0 | q0 | q1 | stack - 0x190 | stack - 0x3a8 | x1:x0
  let mut v52: *mut u64; // stack - 0x4e8 | x10 | x11 | x24 | x9
  let mut v53: *mut u64; // stack - 0x4e0 | x28 | x8
  let mut v54: *mut u8; // stack - 0x4d8 | x8 | x9
  let mut v55: u64; // q0 | stack - 0x4c8
  let mut v56: u64; // d1 | stack - 0x4c0
  let mut v57: u64; // q1 | stack - 0x4b8
  let mut v58: u64; // stack - 0x4b0 | x8
  let mut v59: u64; // stack - 0x4a0
  let mut v60: u64; // stack - 0x458
  let mut v61: u64; // stack - 0x450
  let mut v62: *mut *mut [u8; 16]; // stack - 0x448 | x10 | x12 | x8 | x9
  let mut v63: u32; // stack - 0x440 | w8
  let mut v64: *mut u64; // stack - 0x3b8 | x19
  let mut v65: u64; // stack - 0x3b0
  let mut v66: [u8; 16]; // q0 | stack - 0x398
  let mut v67: u64; // d0 | stack - 0x388
  let mut v68: u64; // q0 | stack - 0x380
  let mut v69: u64; // d1 | stack - 0x378
  let mut v70: u64; // q1 | stack - 0x370
  let mut v71: u64; // d1 | stack - 0x368
  let mut v72: u64; // q1 | stack - 0x360
  let mut v73: u64; // d0 | stack - 0x358
  let mut v74: u64; // q0 | stack - 0x350
  let mut v75: u64; // d0 | stack - 0x348
  let mut v76: u64; // q0 | stack - 0x340
  let mut v77: u64; // d1 | stack - 0x338
  let mut v78: u64; // q1 | stack - 0x330
  let mut v79: u32; // stack - 0x328 | w8
  let mut v80: u32; // stack - 0x324 | w23 | w8 | w9
  let mut v81: u64; // d1 | stack - 0x314 | stack - 0xf0
  let mut v82: u64; // q1 | stack - 0x30c | stack - 0xe8
  let mut v83: u64; // d2 | stack - 0x304 | stack - 0xe0
  let mut v84: u64; // q2 | stack - 0x2fc | stack - 0xd8
  let mut v85: u64; // d3 | stack - 0x2f4 | stack - 0xd0
  let mut v86: u64; // q3 | stack - 0x2ec | stack - 0xc8
  let mut v87: u64; // d2 | stack - 0x2e4 | stack - 0xc0
  let mut v88: u64; // q2 | stack - 0x2dc | stack - 0xb8
  let mut v89: u64; // d0 | stack - 0x2d4
  let mut v90: u64; // q0 | stack - 0x2cc
  let mut v91: u64; // d1 | stack - 0x2c4
  let mut v92: u64; // q1 | stack - 0x2bc
  let mut v93: u64; // d2 | stack - 0x2b4
  let mut v94: u64; // q2 | stack - 0x2ac
  let mut v95: u32; // stack - 0x2a4 | w8
  let mut v96: *mut u64; // q0 | q1 | stack - 0x298 | stack - 0xf8 | x20 | x25
  let mut v97: *mut u64; // d0 | d1 | stack - 0x290 | stack - 0xf0 | x23 | x28 | x9
  let mut v98: *mut u64; // q0 | q1 | stack - 0x288 | stack - 0xe8 | stack - 0xf8 | x22 | x27 | x8
  let mut v99: [u8; 16]; // q0 | stack - 0x280 | stack - 0xe0
  let mut v100: u64; // d1 | stack - 0x270 | stack - 0xd0
  let mut v101: u64; // q1 | stack - 0x268 | stack - 0xc8
  let mut v102: *mut u64; // q1 | stack - 0x258 | stack - 0xf8 | x20 | x21 | x22
  let mut v103: *mut u64; // d0 | stack - 0x250 | stack - 0xf0 | x10 | x27 | x28
  let mut v104: *mut u64; // q0 | stack - 0x248 | stack - 0xe8 | x26 | x27 | x8
  let mut v105: [u8; 16]; // q0 | stack - 0x240
  let mut v106: u64; // d1 | stack - 0x230 | stack - 0xd0
  let mut v107: u64; // q1 | stack - 0x228 | stack - 0xc8
  let mut v108: *mut u64; // q0 | stack - 0x218 | stack - 0x4f0 | stack - 0xf8 | x1 | x23 | x28 | x8
  let mut v109: *mut u64; // d1 | stack - 0x210 | stack - 0xf0 | x13 | x15 | x22 | x23
  let mut v110: *mut u64; // q1 | stack - 0x208 | stack - 0xe8 | x15 | x19 | x24
  let mut v111: u64; // d0 | stack - 0x200 | stack - 0xe0 | x10 | x9
  let mut v112: u64; // q0 | stack - 0x1f8 | stack - 0xd8 | x9
  let mut v113: u64; // d1 | stack - 0x1f0 | stack - 0xd0 | x10 | x9
  let mut v114: u64; // q1 | stack - 0x1e8 | stack - 0xc8 | x10
  let mut v115: u64; // d0 | stack - 0x1d0
  let mut v116: u64; // q0 | stack - 0x1c8
  let mut v117: u64; // d0 | stack - 0x1c0
  let mut v118: u64; // q0 | stack - 0x1b8
  let mut v119: u64; // d1 | stack - 0x1b0
  let mut v120: u64; // q1 | stack - 0x1a8
  let mut v121: u32; // stack - 0x1a0 | w8
  let mut v122: [u8; 16]; // q0 | stack - 0x178 | stack - 0x180 | stack - 0x398 | x12 | x13 | x14 | x15
  let mut v123: u64; // d0 | stack - 0x170 | stack - 0x388 | stack - 0xe0 | x10 | x9
  let mut v124: u64; // q0 | stack - 0x168 | stack - 0x380 | stack - 0xd8 | x8 | x9
  let mut v125: u64; // d1 | stack - 0x160 | stack - 0x378 | stack - 0xd0 | x10 | x11 | x8
  let mut v126: u64; // q1 | stack - 0x158 | stack - 0x370 | stack - 0xc8 | x10 | x11
  let mut v127: u64; // d1 | stack - 0x150 | stack - 0x368 | stack - 0xc0
  let mut v128: u64; // q1 | stack - 0x148 | stack - 0x360 | stack - 0xb8
  let mut v129: u64; // d0 | stack - 0x140 | stack - 0x358
  let mut v130: u64; // q0 | stack - 0x138 | stack - 0x350
  let mut v131: u64; // d0 | stack - 0x130 | stack - 0x348
  let mut v132: u64; // q0 | stack - 0x128 | stack - 0x340
  let mut v133: u64; // d1 | stack - 0x120 | stack - 0x338
  let mut v134: u64; // q1 | stack - 0x118 | stack - 0x330
  let mut v135: u32; // stack - 0x110 | stack - 0x328 | w8
  let mut v136: [u8; 16]; // d1 | q0 | q1 | stack - 0x180 | stack - 0x30c | stack - 0x314 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | stack - 0xf0 | x12 | x13 | x19 | x25
  let mut v137: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x168 | stack - 0x170 | stack - 0x1f8 | stack - 0x200 | stack - 0x240 | stack - 0x280 | stack - 0x2fc | stack - 0x304 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | stack - 0xf0 | x10 | x8 | x9
  let mut v138: [u8; 16]; // d1 | d3 | q0 | q1 | q3 | stack - 0x158 | stack - 0x160 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x228 | stack - 0x230 | stack - 0x268 | stack - 0x270 | stack - 0x2ec | stack - 0x2f4 | stack - 0xc8 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x10 | x11 | x12 | x8 | x9
  let mut v139: [u8; 16]; // d1 | d2 | q1 | q2 | stack - 0x148 | stack - 0x150 | stack - 0x2dc | stack - 0x2e4 | stack - 0xb8 | stack - 0xc0
  let mut v140: u64; // d0 | stack - 0x140 | stack - 0x1d0 | stack - 0x2d4 | stack - 0xb0
  let mut v141: u64; // q0 | stack - 0x138 | stack - 0x1c8 | stack - 0x2cc | stack - 0xa8
  let mut v142: u64; // d0 | d1 | stack - 0x130 | stack - 0x1c0 | stack - 0x2c4 | stack - 0xa0
  let mut v143: u64; // q0 | q1 | stack - 0x128 | stack - 0x1b8 | stack - 0x2bc | stack - 0x98
  let mut v144: u64; // d1 | d2 | stack - 0x120 | stack - 0x1b0 | stack - 0x2b4 | stack - 0x90
  let mut v145: u64; // q1 | q2 | stack - 0x118 | stack - 0x1a8 | stack - 0x2ac | stack - 0x88
  let mut v146: u32; // stack - 0x110 | stack - 0x1a0 | stack - 0x2a4 | stack - 0x80 | w8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17b0,8) as *mut [u8; 16];
  v36 = a0;
  if v19 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1018a4398 */ panic!("kuna: unstructured goto to label_1018a4398");
  }
  v51._8_8_ = 1;
  v51._0_8_ = 1;
  *v19 = v51._0_16_;
  v19[1] = dat_106fe71f0;
  *(v19[2] as *mut u32) = 0;
  *(&mut v19[0x72][8] as *mut u32) = 0;
  v8 = v19;
  v55 = 0;
  v58 = 0;
  v10 = 0;
  v59 = 0;
  if a2 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1018a3d0c */ panic!("kuna: unstructured goto to label_1018a3d0c");
  }
  v63 = 0;
  v64 = core::ptr::null_mut__;
  v65 = 0;
  v62 = &mut v8;
  v9[0] = 0;
  v60 = 2;
  v61 = 0;
  v35 = v9;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE4seekjECs53szLVEzziU_11licenses_ui(v9,&mut v10,0);
  if v63 != 0 {
    v39 = v64;
    v26 = (v63 as u64) << 3;
    v41 = v11;
    v29 = v62;
    loop {
      v19 = *v29;
      v50 = &mut v41[1];
      v20 = *v41;
      v42 = v11;
      if *(v19[1] as *mut u32) & 1 != 0 {
        v52 = v11;
        if v20 < *(&mut v19[0x72][8] as *mut u32) {
          v4 = *((v19 as i64 + v20 * 0x84 + 0x72c) as *mut u32);
          v37 = (v4 as u64) as *mut u64;
          v40 = -(v37 as i64) as *mut u64;
          v35 = v39;
          if 0x40 <= v4 && v64 == v40 { // branch-flip
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE4nextCs53szLVEzziU_11licenses_ui(v9);
          }
          else {
            __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v12,v19 as i64 + v20 * 0x84 + 0x730,v37);
            if v39 != v40 {
              v44 = (v37 as u64 & 0x7f) as *mut u64;
              v21 = -1 << (v37 as u64 & 0x3f);
              v18 = v4 & 0x40 == 0;
              v20 = v21;
              if v18 {
                v20 = v21 | 0x7fffffffffffffff >> (!v4 as u64 & 0x3f);
              }
              v43 = 0;
              if v18 {
                v43 = v21;
              }
              v46 = 0xffffffffffffffff as *mut u64;
              if v4 <= 0x7f {
                v46 = !v20 as *mut u64;
              }
              v49 = 0xffffffffffffffff as *mut u64;
              if v4 <= 0x7f {
                v49 = !v43 as *mut u64;
              }
              if v39 == 0xffffffffffffff80 as *mut u64 {
                v6._8_8_ = 0;
                v136._0_16_ = ZEXT816(0);
                v6._0_8_ = 0x1 as *mut ();
                v137._0_16_ = v136._0_16_;
                v138._0_16_ = v136._0_16_;
                /* kuna: unstructured goto to label_1018a3798 */ panic!("kuna: unstructured goto to label_1018a3798");
              }
              v40 = -(v39 as i64) as *mut u64;
              v43 = v40 as u64 & 0x7f;
              v21 = 1 << (v40 as u64 & 0x3f);
              v18 = v40 as u64 & 0x40 == 0;
              v20 = v21;
              if v18 {
                v20 = 0;
              }
              v28 = 0;
              if v18 {
                v28 = v21;
              }
              if v40 as u64 & 0xffffff80 != 0 {
                v28 = 0;
                v20 = 0;
              }
              v36 = v122._8_8_ as *mut u64;
              v21 = v122._0_8_;
              v42 = v12._8_8_ as *mut u64;
              if (v122._0_8_ & v28 == 0 && v122._8_8_ & v20 == 0 && (v12._8_8_ as *mut u64 != v40)) {
                /* kuna: unstructured goto to label_1018a443c */ panic!("kuna: unstructured goto to label_1018a443c");
              }
              if 0x7f < v4 {
                /* kuna: unstructured goto to label_1018a36bc */ panic!("kuna: unstructured goto to label_1018a36bc");
              }
              /* kuna: unstructured goto to label_1018a3698 */ panic!("kuna: unstructured goto to label_1018a3698");
            }
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v6,v9);
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v9,v6,1);
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v9);
          }
        }
        if v63 != 0 {
          v27 = (v63 as u64) << 3;
          v26 = v27;
          v39 = v11;
          v29 = v62;
          /* kuna: unstructured goto to label_1018a345c */ panic!("kuna: unstructured goto to label_1018a345c");
        }
        break;
      }
      v21 = *(&mut v19[0x72][8] as *mut u32) as u64;
      if v21 <= v20 {
        /* kuna: unstructured goto to label_1018a43a4 */ panic!("kuna: unstructured goto to label_1018a43a4");
      }
      v29 = &mut v19[0x73][v20 * 8] as *mut *mut [u8; 16];
      v26 -= 8;
      v41 = v50;
      if !(v26 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1018a3c3c */ panic!("kuna: unstructured goto to label_1018a3c3c");
  loop {
    v21 = *(&mut v19[0x72][8] as *mut u32) as u64;
    v41 = &mut v39[1];
    v20 = *v39;
    if v21 <= v20 {
      /* kuna: unstructured goto to label_1018a43a4 */ panic!("kuna: unstructured goto to label_1018a43a4");
    }
    v29 = &mut v19[0x73][v20 * 8] as *mut *mut [u8; 16];
    v26 -= 8;
    v39 = v41;
    if v26 == 0 {
      break;
    }
// label_1018a345c:
    v19 = *v29;
    if *(v19[1] as *mut u32) & 1 != 0 {
      v29 = v62;
      v39 = v11;
      /* kuna: unstructured goto to label_1018a3490 */ panic!("kuna: unstructured goto to label_1018a3490");
    }
  }
  /* kuna: unstructured goto to label_1018a3c3c */ panic!("kuna: unstructured goto to label_1018a3c3c");
// label_1018a43a4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v20,v21,0x1095c3b80);
// label_1018a43b0:
  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,0);
  v39 = v35;
// label_1018a3538:
  v20 = (v39 as u64) >> (v37 as u64 & 0x3f);
  if v37 as u64 & 0x40 == 0 {
    v20 = ((v39 as i64) << 1) << (v36 as u64 & 0x3f) | (v44 as u64) >> (v37 as u64 & 0x3f);
  }
  if (v20 & 1 != 0 || (v40 == v37)) {
  }
  else {
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,v37);
  }
  a0 = v53;
  if v37 <= v40 {
    if (v40 == v37 || (0xc0 <= *((v6._0_8_ as i64 + v37 as i64) as *mut u8))) {
      v20 = !(v46 as u64);
      v21 = !(v49 as u64);
      v122._8_8_ = v39 as u64 & v20;
      v122._0_8_ = v44 as u64 & v21;
      v126 = v138._8_8_ & v20;
      v124 = v137._8_8_ & v20;
      v123 = v137._0_8_ & v21;
      v125 = v138._0_8_ & v21;
      v12._8_8_ = v37 as u64;
      v12._0_8_ = v6._0_8_ as u64;
      __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v13,v12);
// label_1018a35d8:
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v6,v9);
// label_1018a37b8:
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v9,v6,1);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v9);
// label_1018a37d0:
      v36 = core::ptr::null_mut__;
      v80 = 0;
      v54 = v14;
      v35 = 0x80 as *mut u64;
      v39 = a1;
// label_1018a37e8:
      v37 = v36;
      loop {
        if v37 != 0x80 as *mut u64 {
          v36 = (0x80 - v37 as i64) as *mut u64;
          v41 = v36;
          if a2 <= v36 {
            v41 = a2;
          }
          loop {
            if a2 <= v41 {
              if v36 < v41 {
// label_1018a4584:
                v6._8_8_ = v41 as i64;
                v6._0_8_ = v39;
                __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuecannot_measure_after_paintingmust_call_request_layout_only_oncemust_call_prepaint_before_paintmust_call_request_layout_before_prepaintgpui::app::entity_map::Entity_ui::components::scrollbar::ScrollbarState_editor6::EditorScrollHandle__gpui::app::entity_map::Entity_editor6::Editor_scrollbar_animation_,0x2b,v6,0x1095c52e0,0x1095c5558);
                v22 = v24;
                /* kuna: unstructured goto to label_1018a45ac */ panic!("kuna: unstructured goto to label_1018a45ac");
              }
              memcpy(&mut v54[v37 as i64],v39,v41 as u64);
              v80 = v37 as i32 + v41 as i32;
              v40 = (v80 as u64) as *mut u64;
              a1 = v39;
              if v42 as u64 & 1 == 0 {
                /* kuna: unstructured goto to label_1018a3bf0 */ panic!("kuna: unstructured goto to label_1018a3bf0");
              }
// label_1018a38e4:
              v131 = v75;
              v132 = v76;
              v133 = v77;
              v134 = v78;
              v135 = v79;
              v123 = v67;
              v124 = v68;
              v125 = v69;
              v126 = v70;
              v127 = v71;
              v128 = v72;
              v129 = v73;
              v130 = v74;
              v12._0_16_ = v13._0_16_;
              v51._0_16_ = v12._0_16_;
              v122._0_16_ = v66._0_16_;
              v12._0_4_ = SUB164(v13._0_16_,0);
              v7 = v12._0_4_;
              v12._0_16_ = v51._0_16_;
              __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v15,v12 as u64 | 4,v7);
              v36 = v108;
              v41 = v40;
              v53 = a0;
              if v108 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1018a3bec */ panic!("kuna: unstructured goto to label_1018a3bec");
              }
              v35 = v110;
              v37 = v109;
              a2 = core::ptr::null_mut__;
              v44 = 0x1 as *mut u64;
              /* kuna: unstructured goto to label_1018a3958 */ panic!("kuna: unstructured goto to label_1018a3958");
            }
            if 0xbf < *((v39 as i64 + v41 as i64) as *mut u8) {
              if v36 < v41 {
                /* kuna: unstructured goto to label_1018a4584 */ panic!("kuna: unstructured goto to label_1018a4584");
              }
              a1 = (v39 as i64 + v41 as i64) as *mut u64;
              memcpy(&mut v54[v37 as i64],v39,v41 as u64);
              v36 = (v37 as i64 + v41 as i64 & 0xffffffff) as *mut u64;
              v80 = (v37 as i64 + v41 as i64) as u32;
              a2 = (a2 as i64 - v41 as i64) as *mut u64;
              v39 = a1;
              v44 = a1;
              if a2 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1018a37e8 */ panic!("kuna: unstructured goto to label_1018a37e8");
              }
              v40 = (((v37 as i32 + v41 as i32) as u32) as u64) as *mut u64;
              if v42 as u64 & 1 != 0 {
                /* kuna: unstructured goto to label_1018a38e4 */ panic!("kuna: unstructured goto to label_1018a38e4");
              }
              /* kuna: unstructured goto to label_1018a3bf0 */ panic!("kuna: unstructured goto to label_1018a3bf0");
            }
            v41 = (v41 as i64 + -1) as *mut u64;
            if !(v41 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        v142 = v91;
        v143 = v92;
        v144 = v93;
        v145 = v94;
        v146 = v95;
        v136._8_8_ = v82;
        v136._0_8_ = v81;
        v138._8_8_ = v86;
        v138._0_8_ = v85;
        v137._8_8_ = v84;
        v137._0_8_ = v83;
        v140 = v89;
        v141 = v90;
        v6._4_12_ = v14._0_12_;
        v6._0_4_ = v80;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs53szLVEzziU_11licenses_ui(v9,v6,1);
        v37 = core::ptr::null_mut__;
        v80 = 0;
      }
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v6._0_8_,v40,0,v37,0x1095c5570);
  v36 = v31;
  v21 = v33;
// label_1018a43f4:
  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v12,v37);
  v43 = v40 as u64 & 0x7f;
  v26 = v12._0_8_;
  v44 = v36;
  if v40 <= v37 && v37 <= v42 {
    /* kuna: unstructured goto to label_1018a36d4 */ panic!("kuna: unstructured goto to label_1018a36d4");
  }
// label_1018a4424:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v26,v42,v40,v37,0x1095c5570);
  v36 = v32;
  v21 = v34;
// label_1018a443c:
  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v12,-(v39 as i64));
  v43 = v40 as u64 & 0x7f;
  if 0x80 <= (v37 as u32) { // branch-flip
// label_1018a36bc:
    if v42 != v37 {
      /* kuna: unstructured goto to label_1018a43f4 */ panic!("kuna: unstructured goto to label_1018a43f4");
    }
  }
  else {
// label_1018a3698:
    v20 = (v36 as u64) >> (v44 as u64 & 0x3f);
    if v44 as u64 & 0x40 == 0 {
      v20 = ((v36 as i64) << 1) << (!(v44 as u32) as u64 & 0x3f) | v21 >> (v44 as u64 & 0x3f);
    }
    if v20 & 1 == 0 {
      /* kuna: unstructured goto to label_1018a36bc */ panic!("kuna: unstructured goto to label_1018a36bc");
    }
  }
  v26 = v12._0_8_;
  if v40 <= v37 && v37 <= v42 {
// label_1018a36d4:
    if (v42 == v40 || (((v39 == core::ptr::null_mut__ || (0xc0 <= *((v26 + v40 as i64) as *mut u8))) && ((v42 == v37 || (0xc0 <= *((v26 + v37 as i64) as *mut u8))))))) {
      v4 = !(v43 as u32);
      v18 = v43 & 0x40 == 0;
      v20 = (v124 & v46 as u64) >> (v43 & 0x3f);
      v28 = (v36 as u64 & v46 as u64) >> (v43 & 0x3f);
      v136._0_8_ = v28;
      if v18 {
        v136._0_8_ = ((v36 as u64 & v46 as u64) << 1) << (v4 as u64 & 0x3f) | (v21 & v49 as u64) >> (v43 & 0x3f);
      }
      v136._8_8_ = 0;
      if v18 {
        v136._8_8_ = v28;
      }
      v137._0_8_ = v20;
      if v18 {
        v137._0_8_ = ((v124 & v46 as u64) << 1) << (v4 as u64 & 0x3f) | (v123 & v49 as u64) >> (v43 & 0x3f);
      }
      v137._8_8_ = 0;
      if v18 {
        v137._8_8_ = v20;
      }
      v20 = (v126 & v46 as u64) >> (v43 & 0x3f);
      v138._0_8_ = v20;
      if v18 {
        v138._0_8_ = ((v126 & v46 as u64) << 1) << (v4 as u64 & 0x3f) | (v125 & v49 as u64) >> (v43 & 0x3f);
      }
      v138._8_8_ = 0;
      if v18 {
        v138._8_8_ = v20;
      }
      v6._8_8_ = v39 as i64 + v37 as i64;
      v6._0_8_ = (v26 + v40 as i64) as i64;
// label_1018a3798:
      __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v13,v6);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v6,v9);
      v42 = 0x1 as *mut u64;
      /* kuna: unstructured goto to label_1018a37b8 */ panic!("kuna: unstructured goto to label_1018a37b8");
    }
  }
  /* kuna: unstructured goto to label_1018a4424 */ panic!("kuna: unstructured goto to label_1018a4424");
// label_1018a3958:
  v46 = v40;
  if v40 as i32 == 0x80 {
    v142 = v91;
    v143 = v92;
    v144 = v93;
    v145 = v94;
    v146 = v95;
    v136._8_8_ = v82;
    v136._0_8_ = v81;
    v138._8_8_ = v86;
    v138._0_8_ = v85;
    v137._8_8_ = v84;
    v137._0_8_ = v83;
    v140 = v89;
    v141 = v90;
    v6._4_12_ = v14._0_12_;
    v6._0_4_ = v80;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs53szLVEzziU_11licenses_ui(v9,v6,1);
    v41 = core::ptr::null_mut__;
    v46 = core::ptr::null_mut__;
    v80 = 0;
  }
  v50 = v110;
  v40 = v109;
  v39 = v108;
  v49 = (0x80 - v46 as i64) as *mut u64;
  a1 = v49;
  if ((v36 as i64 - a2 as i64) as *mut u64) <= v49 {
    a1 = (v36 as i64 - a2 as i64) as *mut u64;
  }
  a1 = (a1 as i64 + a2 as i64) as *mut u64;
  if a1 <= a2 { // branch-flip
// label_1018a3a20:
    if a1 == a2 {
      /* kuna: unstructured goto to label_1018a3a28 */ panic!("kuna: unstructured goto to label_1018a3a28");
    }
    v6._8_8_ = v108 as i64;
    v6._0_8_ = v15 as *mut ();
    v136._8_8_ = v110 as u64;
    v136._0_8_ = v109 as u64;
    v137._8_8_ = v112;
    v137._0_8_ = v111;
    v138._8_8_ = v114;
    v138._0_8_ = v113;
    if a2 != 0x80 as *mut u64 { // branch-flip
      v21 = 1 << (a2 as u64 & 0x3f);
      v18 = a2 as u64 & 0x40 == 0;
      v20 = v21;
      if v18 {
        v20 = 0;
      }
      v43 = 0;
      if v18 {
        v43 = v21;
      }
      if a2 as u64 & 0xffffff80 != 0 {
        v43 = 0;
        v20 = 0;
      }
      if (v109 as u64 & v43 != 0 || v110 as u64 & v20 != 0 || (a2 == v108)) {
        if a1 as u64 & 0xffffff80 != 0 {
          /* kuna: unstructured goto to label_1018a3b24 */ panic!("kuna: unstructured goto to label_1018a3b24");
        }
// label_1018a3afc:
        v20 = (v50 as u64) >> (a1 as u64 & 0x3f);
        if a1 as u64 & 0x40 == 0 {
          v20 = ((v50 as i64) << 1) << (!(a1 as u32 & 0x7f) as u64 & 0x3f) | (v40 as u64) >> (a1 as u64 & 0x3f);
        }
        if v20 & 1 == 0 {
          /* kuna: unstructured goto to label_1018a3b24 */ panic!("kuna: unstructured goto to label_1018a3b24");
        }
// label_1018a3b2c:
      }
      else {
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,a2);
        if a1 as u64 & 0xffffff80 == 0 {
          /* kuna: unstructured goto to label_1018a3afc */ panic!("kuna: unstructured goto to label_1018a3afc");
        }
// label_1018a3b24:
        if a1 == v39 {
          /* kuna: unstructured goto to label_1018a3b2c */ panic!("kuna: unstructured goto to label_1018a3b2c");
        }
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,a1);
        v40 = v39;
      }
      v42 = (a1 as i64 - a2 as i64) as *mut u64;
      if ((a1 < a2 || (v39 < a1)) || ((a2 != v39 && (((a2 != core::ptr::null_mut__ && (*((v6._0_8_ as i64 + a2 as i64) as *mut u8) <= 0xbf)) || ((a1 != v39 && (*((v6._0_8_ as i64 + a1 as i64) as *mut u8) <= 0xbf)))))))) {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v6._0_8_,v39,a2,a1,0x1095c5570);
// label_1018a4398:
        v51._0_16_ = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x17b0);
        v21 = SUB168(v51._0_16_,8);
        v20 = SUB168(v51._0_16_,0);
        /* kuna: unstructured goto to label_1018a43a4 */ panic!("kuna: unstructured goto to label_1018a43a4");
      }
      v22 = (v6._0_8_ as i64 + a2 as i64) as *mut ();
      if v49 < v42 {
// label_1018a45ac:
        v6._8_8_ = v42 as i64;
        v6._0_8_ = v22;
        /* kuna: unstructured goto to label_1018a45b0 */ panic!("kuna: unstructured goto to label_1018a45b0");
      }
    }
    else {
      v42 = core::ptr::null_mut__;
      v22 = 0x1 as *mut ();
    }
    memcpy(&mut v54[v46 as i64],v22,v42 as u64);
    v80 = v46 as i32 + v42 as i32;
    v41 = (v80 as u64) as *mut u64;
    v40 = v41;
    a2 = a1;
    v39 = a1;
  }
  else {
    loop {
      v21 = 1 << (a1 as u64 & 0x3f);
      v18 = a1 as u64 & 0x40 == 0;
      v20 = v21;
      if v18 {
        v20 = 0;
      }
      v43 = 0;
      if v18 {
        v43 = v21;
      }
      if a1 as u64 & 0xffffff80 != 0 {
        v43 = 0;
        v20 = 0;
      }
      if (v36 == a1 || (v43 & v37 as u64 != 0 || v20 & v35 as u64 != 0)) {
        /* kuna: unstructured goto to label_1018a3a20 */ panic!("kuna: unstructured goto to label_1018a3a20");
      }
      a1 = (a1 as i64 + -1) as *mut u64;
      if !(a2 < a1) {
        break;
      }
    }
// label_1018a3a28:
    v39 = a1; // branch-flip
    if v46 as i32 != 0 {
      v142 = v91;
      v143 = v92;
      v144 = v93;
      v145 = v94;
      v146 = v95;
      v136._8_8_ = v82;
      v136._0_8_ = v81;
      v138._8_8_ = v86;
      v138._0_8_ = v85;
      v137._8_8_ = v84;
      v137._0_8_ = v83;
      v140 = v89;
      v141 = v90;
      v6._4_12_ = v14._0_12_;
      v6._0_4_ = v80;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs53szLVEzziU_11licenses_ui(v9,v6,1);
      v41 = core::ptr::null_mut__;
      v80 = 0;
      v40 = core::ptr::null_mut__;
    }
    else {
      v40 = core::ptr::null_mut__;
    }
  }
  v42 = 0x80 as *mut u64;
  if v36 <= a2 {
    /* kuna: unstructured goto to label_1018a3bec */ panic!("kuna: unstructured goto to label_1018a3bec");
  }
  /* kuna: unstructured goto to label_1018a3958 */ panic!("kuna: unstructured goto to label_1018a3958");
// label_1018a3bec:
  a1 = v39;
  v40 = v41;
// label_1018a3bf0:
  if v40 as u32 == 0 {
    /* kuna: unstructured goto to label_1018a3d0c */ panic!("kuna: unstructured goto to label_1018a3d0c");
  }
  if 0x40 <= (v40 as u32) {
    /* kuna: unstructured goto to label_1018a3cc0 */ panic!("kuna: unstructured goto to label_1018a3cc0");
  }
  if v63 == 0 {
    /* kuna: unstructured goto to label_1018a3c3c */ panic!("kuna: unstructured goto to label_1018a3c3c");
  }
  v26 = (v63 as u64) << 3;
  v29 = v62;
  v36 = v52;
  loop {
    v19 = *v29;
    v39 = &mut v36[1];
    v20 = *v36;
    if *(v19[1] as *mut u32) & 1 != 0 {
      /* kuna: unstructured goto to label_1018a3c54 */ panic!("kuna: unstructured goto to label_1018a3c54");
    }
    v21 = *(&mut v19[0x72][8] as *mut u32) as u64;
    v36 = a0;
    if v21 <= v20 {
      break;
    }
    v29 = &mut v19[0x73][v20 * 8] as *mut *mut [u8; 16];
    v26 -= 8;
    v36 = v39;
    if v26 == 0 {
      /* kuna: unstructured goto to label_1018a3c3c */ panic!("kuna: unstructured goto to label_1018a3c3c");
    }
  }
  /* kuna: unstructured goto to label_1018a43a4 */ panic!("kuna: unstructured goto to label_1018a43a4");
// label_1018a42b0:
  v6._0_8_ = (v6._0_8_ as i64 + v36 as i64) as *mut ();
  if (0x81 as *mut u64) <= v39 {
    v6._8_8_ = v39 as i64;
    a2 = v96;
    /* kuna: unstructured goto to label_1018a45b0 */ panic!("kuna: unstructured goto to label_1018a45b0");
  }
  /* kuna: unstructured goto to label_1018a42bc */ panic!("kuna: unstructured goto to label_1018a42bc");
  loop {
    v29 = &mut v19[0x73][v20 * 8] as *mut *mut [u8; 16];
    v27 -= 8;
    v39 = v41;
    if v27 == 0 {
      break;
    }
// label_1018a3490:
    v19 = *v29;
    v41 = &mut v39[1];
    v20 = *v39;
    if *(v19[1] as *mut u32) & 1 != 0 {
      if v20 < *(&mut v19[0x72][8] as *mut u32) {
        v4 = *((v19 as i64 + v20 * 0x84 + 0x72c) as *mut u32);
        v37 = (v4 as u64) as *mut u64;
        if v4 <= 0x3f {
          v42 = ((v4 != 0) as u64) as *mut u64;
          if v4 == 0 {
            /* kuna: unstructured goto to label_1018a35d8 */ panic!("kuna: unstructured goto to label_1018a35d8");
          }
          __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v6,v19 as i64 + v20 * 0x84 + 0x730,v37);
          v39 = (-1 << (v37 as u64 & 0x3f)) as *mut u64;
          v36 = (!v4 as u64) as *mut u64;
          v18 = v4 & 0x40 == 0;
          v46 = v39;
          if v18 {
            v46 = (v39 as u64 | 0x7fffffffffffffff >> (v36 as u64 & 0x3f)) as *mut u64;
          }
          v49 = core::ptr::null_mut__;
          if v18 {
            v49 = v39;
          }
          v39 = v136._8_8_ as *mut u64;
          v40 = v6._8_8_ as *mut u64;
          v44 = v136._0_8_ as *mut u64;
          v53 = a0;
          if v136._0_8_ & 1 != 0 {
            /* kuna: unstructured goto to label_1018a3538 */ panic!("kuna: unstructured goto to label_1018a3538");
          }
          v35 = v136._8_8_ as *mut u64;
          if v6._8_8_ as *mut u64 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1018a43b0 */ panic!("kuna: unstructured goto to label_1018a43b0");
          }
          /* kuna: unstructured goto to label_1018a3538 */ panic!("kuna: unstructured goto to label_1018a3538");
        }
      }
      v42 = core::ptr::null_mut__;
      /* kuna: unstructured goto to label_1018a37d0 */ panic!("kuna: unstructured goto to label_1018a37d0");
    }
    v21 = *(&mut v19[0x72][8] as *mut u32) as u64;
    if v21 <= v20 {
      /* kuna: unstructured goto to label_1018a43a4 */ panic!("kuna: unstructured goto to label_1018a43a4");
    }
  }
// label_1018a3c3c:
  v20 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindscalled__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemscapacity_overflowcalled__Result::unwrap____on_an__Err__valueassertion_failed__new_cap____lenlayoutassertion_failed__min____maxassertion_failed__match_track_edge_idx___n____LeftOrRight::Left_idx_____idx____old_left_len__n____LeftOrRight::Right_idx_____idx____right_len__n_assertion_failed__new_left_len____CAPACITYassertion_failed__edge_height____self_node_height___1assertion_failed__self_height___0assertion_failed__src_len______dst_len__assertion_failed__old_right_len___count____CAPACITYassertion_failed__old_left_len____countinternal_error__entered_unreachable_codeassertion_failed__old_left_len___count____CAPACITYassertion_failed__old_right_len____countinternal_error__entered_unreachable_code__empty_internal_nodeassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1_,0x28,0x1095c3b98);
  v19 = v30;
// label_1018a3c54:
  if *(&mut v19[0x72][8] as *mut u32) <= v20 { // branch-flip
// label_1018a3cc0:
    v142 = v91;
    v143 = v92;
    v144 = v93;
    v145 = v94;
    v146 = v95;
    v137._8_8_ = v84;
    v137._0_8_ = v83;
    v138._8_8_ = v86;
    v138._0_8_ = v85;
    v139._8_8_ = v88;
    v139._0_8_ = v87;
    v140 = v89;
    v141 = v90;
    v6._4_12_ = v14._0_12_;
    v6._0_4_ = v80;
    v136._8_8_ = v82;
    v136._0_8_ = v81;
  }
  else {
    v1 = (v19 as i64 + v20 * 0x84 + 0x72c) as *mut u32;
    v43 = v40 as u64 & 0xffffffff;
    v4 = *v1;
    v21 = v4 + v43;
    if v21 <= 0x80 {
      memcpy(&mut v54[v43],(v19 as i64 + v20 * 0x84 + 0x730) as *mut (),v4 as u64);
      v80 = v4 + v40 as i32;
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v6,v9);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v9,v6,1);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v9);
      /* kuna: unstructured goto to label_1018a3cc0 */ panic!("kuna: unstructured goto to label_1018a3cc0");
    }
    __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v16,v54,v43);
    __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v17,v19 as i64 + v20 * 0x84 + 0x730,*v1);
    v50 = v98;
    v41 = v97;
    v39 = v96;
    v36 = (v21 >> 1) as *mut u64;
    a2 = (v36 as i64 - v96 as i64) as *mut u64;
    if v96 <= v36 && a2 != core::ptr::null_mut__ {
      loop {
        v21 = 1 << (a2 as u64 & 0x3f);
        v18 = a2 as u64 & 0x40 == 0;
        v20 = v21;
        if v18 {
          v20 = 0;
        }
        v28 = 0;
        if v18 {
          v28 = v21;
        }
        if a2 as u64 & 0xffffff80 != 0 {
          v28 = 0;
          v20 = 0;
        }
        v18 = v28 & v103 as u64 == 0;
        v5 = v20 & v104 as u64 == 0;
        v45 = (((v18 && v5) && v102 != a2) as u64) as *mut u64;
        if !(((v18 && v5) && v102 != a2 && (a2 = (a2 as i64 + -1) as *mut u64, a2 != core::ptr::null_mut__))) {
          break;
        }
      }
      v6._8_8_ = v102 as i64;
      v6._0_8_ = v17;
      v136._8_8_ = v104 as u64;
      v136._0_8_ = v103 as u64;
      v137._0_16_ = v105._0_16_;
      v138._8_8_ = v107;
      v138._0_8_ = v106;
      v47 = (a2 as u64 & 0xffffff80) as *mut u64;
      v20 = a2 as u64 & 0x7f;
      v41 = v103;
      v50 = v104;
      v38 = v102;
      v36 = v102;
      if (v103 as u64 & 1 == 0 && (v102 != core::ptr::null_mut__)) {
        /* kuna: unstructured goto to label_1018a4500 */ panic!("kuna: unstructured goto to label_1018a4500");
      }
      if v47 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1018a3e14 */ panic!("kuna: unstructured goto to label_1018a3e14");
      }
      /* kuna: unstructured goto to label_1018a3df0 */ panic!("kuna: unstructured goto to label_1018a3df0");
    }
    loop {
      v21 = 1 << (v36 as u64 & 0x3f);
      v18 = v36 as u64 & 0x40 == 0;
      v20 = v21;
      if v18 {
        v20 = 0;
      }
      v43 = 0;
      if v18 {
        v43 = v21;
      }
      if v36 as u64 & 0xffffff80 != 0 {
        v43 = 0;
        v20 = 0;
      }
      v18 = v43 & v97 as u64 == 0;
      v5 = v20 & v98 as u64 == 0;
      v20 = (v96 != v36 && (v18 && v5)) as u64;
      if !((v96 != v36 && (v18 && v5) && (v36 = (v36 as i64 + -1) as *mut u64, v36 != core::ptr::null_mut__))) {
        break;
      }
    }
    v6._8_8_ = v96 as i64;
    v6._0_8_ = v16 as *mut ();
    v136._8_8_ = v98 as u64;
    v136._0_8_ = v97 as u64;
    v138._8_8_ = v101;
    v138._0_8_ = v100;
    v137._0_16_ = v99._0_16_;
    v38 = (v36 as u64 & 0x7f) as *mut u64;
    v43 = -1 << (v36 as u64 & 0x3f);
    v18 = v36 as u64 & 0x40 == 0;
    v21 = v43;
    if v18 {
      v21 = v43 | 0x7fffffffffffffff >> (!(v36 as u32) as u64 & 0x3f);
    }
    v28 = 0;
    if v18 {
      v28 = v43;
    }
    v40 = (v36 as u64 & 0xffffff80) as *mut u64;
    v43 = 0xffffffffffffffff;
    if v40 == core::ptr::null_mut__ {
      v43 = !v21;
    }
    v47 = 0xffffffffffffffff as *mut u64;
    if v40 == core::ptr::null_mut__ {
      v47 = !v28 as *mut u64;
    }
    v45 = v39;
    if (v97 as u64 & 1 != 0 || (v96 == core::ptr::null_mut__)) {
      if v40 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1018a4154 */ panic!("kuna: unstructured goto to label_1018a4154");
      }
// label_1018a4130:
      v21 = (v50 as u64) >> (v36 as u64 & 0x3f);
      if v36 as u64 & 0x40 == 0 {
        v21 = ((v50 as i64) << 1) << (!(v38 as u32) as u64 & 0x3f) | (v41 as u64) >> (v36 as u64 & 0x3f);
      }
      if v21 & 1 == 0 {
        /* kuna: unstructured goto to label_1018a4154 */ panic!("kuna: unstructured goto to label_1018a4154");
      }
    }
    else {
      __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,0);
      if v40 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1018a4130 */ panic!("kuna: unstructured goto to label_1018a4130");
      }
// label_1018a4154:
      if v36 != v39 {
        /* kuna: unstructured goto to label_1018a449c */ panic!("kuna: unstructured goto to label_1018a449c");
      }
    }
    v26 = v6._0_8_ as i64;
    if v39 < v36 {
      /* kuna: unstructured goto to label_1018a44b4 */ panic!("kuna: unstructured goto to label_1018a44b4");
    }
    loop {
      if (v39 == core::ptr::null_mut__ || (v36 == v39)) {
        break;
      }
      v26 = v6._0_8_ as i64;
      if 0xc0 <= *((v6._0_8_ as i64 + v36 as i64) as *mut u8) {
        break;
      }
// label_1018a44b4:
      loop {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v26,v39,0,v36,0x1095c5570);
// label_1018a44cc:
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,v36);
        v41 = (v36 as i64 - v39 as i64) as *mut u64;
        v26 = v6._0_8_ as i64;
        a2 = v39;
        if v39 <= v36 {
          /* kuna: unstructured goto to label_1018a3f2c */ panic!("kuna: unstructured goto to label_1018a3f2c");
        }
// label_1018a44e8:
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v26,v38,a2,v36,0x1095c5570);
        v41 = a0;
// label_1018a4500:
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,0);
        if v47 == core::ptr::null_mut__ {
// label_1018a3df0:
          v21 = (v50 as u64) >> (v20 & 0x3f);
          if v20 & 0x40 == 0 {
            v21 = ((v50 as i64) << 1) << (!(v20 as u32) as u64 & 0x3f) | (v41 as u64) >> (v20 & 0x3f);
          }
          if v21 & 1 == 0 {
            /* kuna: unstructured goto to label_1018a3e14 */ panic!("kuna: unstructured goto to label_1018a3e14");
          }
// label_1018a3e1c:
          v22 = v6._0_8_;
          v39 = a2;
          v48 = v47;
          if v38 < a2 {
            /* kuna: unstructured goto to label_1018a4480 */ panic!("kuna: unstructured goto to label_1018a4480");
          }
// label_1018a3e28:
          v39 = a2;
          if (v38 != core::ptr::null_mut__ && (a2 != v38)) {
            v22 = v6._0_8_;
            v47 = v48;
            if *((v6._0_8_ as i64 + a2 as i64) as *mut u8) <= 0xbf {
              /* kuna: unstructured goto to label_1018a4480 */ panic!("kuna: unstructured goto to label_1018a4480");
            }
          }
          if ((0x80 - v43) as *mut u64) < a2 {
            /* kuna: unstructured goto to label_1018a45d4 */ panic!("kuna: unstructured goto to label_1018a45d4");
          }
          memcpy(&mut v54[v43],v6._0_8_,a2 as u64);
          v47 = v104;
          v50 = v103;
          v38 = v102;
          v80 = v40 as i32 + a2 as i32;
          v6._8_8_ = v102 as i64;
          v6._0_8_ = v17;
          v136._8_8_ = v104 as u64;
          v136._0_8_ = v103 as u64;
          v138._8_8_ = v107;
          v138._0_8_ = v106;
          v137._0_16_ = v105._0_16_;
          v43 = -1 << (v36 as u64 & 0x3f);
          v18 = v36 as u64 & 0x40 == 0;
          v21 = v43;
          if v18 {
            v21 = v43 | 0x7fffffffffffffff >> (!(v36 as u32) as u64 & 0x3f);
          }
          v28 = 0;
          if v18 {
            v28 = v43;
          }
          v2 = v36 as u64 & 0xffffff80;
          v40 = 0xffffffffffffffff as *mut u64;
          if v2 == 0 {
            v40 = !v21 as *mut u64;
          }
          v43 = 0xffffffffffffffff;
          if v2 == 0 {
            v43 = !v28;
          }
          v28 = 1 << (v20 & 0x3f);
          v18 = v20 & 0x40 == 0;
          v21 = v28;
          if v18 {
            v21 = 0;
          }
          v3 = 0;
          if v18 {
            v3 = v28;
          }
          if v48 != core::ptr::null_mut__ {
            v3 = 0;
            v21 = 0;
          }
          if (v103 as u64 & v3 != 0 || v104 as u64 & v21 != 0 || (a2 == v102)) {
            if v2 != 0 {
              /* kuna: unstructured goto to label_1018a3f14 */ panic!("kuna: unstructured goto to label_1018a3f14");
            }
// label_1018a3ef0:
            v21 = (v47 as u64) >> (v36 as u64 & 0x3f);
            if v36 as u64 & 0x40 == 0 {
              v21 = ((v47 as i64) << 1) << (!(v36 as u32 & 0x7f) as u64 & 0x3f) | (v50 as u64) >> (v36 as u64 & 0x3f);
            }
            if v21 & 1 == 0 {
              /* kuna: unstructured goto to label_1018a3f14 */ panic!("kuna: unstructured goto to label_1018a3f14");
            }
          }
          else {
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,a2);
            if v2 == 0 {
              /* kuna: unstructured goto to label_1018a3ef0 */ panic!("kuna: unstructured goto to label_1018a3ef0");
            }
// label_1018a3f14:
            if v36 != v38 {
              /* kuna: unstructured goto to label_1018a44cc */ panic!("kuna: unstructured goto to label_1018a44cc");
            }
          }
          v41 = (v36 as i64 - a2 as i64) as *mut u64;
          v26 = v6._0_8_ as i64;
          if a2 <= v36 {
// label_1018a3f2c:
            v26 = v6._0_8_ as i64;
            a2 = v39;
            if v36 <= v38 {
              if (v39 == v38 || (((v45 as i32 != 0 || (0xc0 <= *((v6._0_8_ as i64 + v39 as i64) as *mut u8))) && ((v36 == v38 || (0xc0 <= *((v6._0_8_ as i64 + v36 as i64) as *mut u8))))))) {
                v4 = !(v20 as u32);
                v18 = v20 & 0x40 == 0;
                v21 = (v137._8_8_ & v40 as u64) >> (v20 & 0x3f);
                v111 = v21;
                if v18 {
                  v111 = ((v137._8_8_ & v40 as u64) << 1) << (v4 as u64 & 0x3f) | (v137._0_8_ & v43) >> (v20 & 0x3f);
                }
                v112 = 0;
                if v18 {
                  v112 = v21;
                }
                v36 = ((v47 as u64 & v40 as u64) >> (v20 & 0x3f)) as *mut u64;
                v109 = v36;
                if v18 {
                  v109 = (((v47 as u64 & v40 as u64) << 1) << (v4 as u64 & 0x3f) | (v50 as u64 & v43) >> (v20 & 0x3f)) as *mut u64;
                }
                v110 = core::ptr::null_mut__;
                if v18 {
                  v110 = v36;
                }
                v21 = (v138._8_8_ & v40 as u64) >> (v20 & 0x3f);
                v113 = v21;
                if v18 {
                  v113 = ((v138._8_8_ & v40 as u64) << 1) << (v4 as u64 & 0x3f) | (v138._0_8_ & v43) >> (v20 & 0x3f);
                }
                v114 = 0;
                if v18 {
                  v114 = v21;
                }
                v15 = v6._0_8_ as i64 + v39 as i64;
                v108 = v41;
                __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v12,&mut v15);
                __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v6,v9);
                __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v9,v6,1);
                __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v9);
                v142 = v91;
                v143 = v92;
                v144 = v93;
                v145 = v94;
                v146 = v95;
                v136._8_8_ = v82;
                v136._0_8_ = v81;
                v138._8_8_ = v86;
                v138._0_8_ = v85;
                v137._8_8_ = v84;
                v137._0_8_ = v83;
                v139._8_8_ = v88;
                v139._0_8_ = v87;
                v140 = v89;
                v141 = v90;
                v6._4_12_ = v14._0_12_;
                v6._0_4_ = v80;
                __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs53szLVEzziU_11licenses_ui(v9,v6,1);
                v23 = v12;
                /* kuna: unstructured goto to label_1018a3d04 */ panic!("kuna: unstructured goto to label_1018a3d04");
              }
            }
          }
          /* kuna: unstructured goto to label_1018a44e8 */ panic!("kuna: unstructured goto to label_1018a44e8");
        }
// label_1018a3e14:
        if a2 == v38 {
          /* kuna: unstructured goto to label_1018a3e1c */ panic!("kuna: unstructured goto to label_1018a3e1c");
        }
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,a2);
        v22 = v6._0_8_;
        v39 = a2;
        v48 = v47;
        if a2 <= v38 {
          /* kuna: unstructured goto to label_1018a3e28 */ panic!("kuna: unstructured goto to label_1018a3e28");
        }
// label_1018a4480:
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v22,v38,0,v39,0x1095c5570);
// label_1018a449c:
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,v36);
        v26 = v6._0_8_ as i64;
        if !(v39 < v36) {
          break;
        }
      }
    }
    v126 = v138._8_8_ & v43;
    v122._8_8_ = v50 as u64 & v43;
    v122._0_8_ = v41 as u64 & v47 as u64;
    v125 = v138._0_8_ & v47 as u64;
    v124 = v137._8_8_ & v43;
    v123 = v137._0_8_ & v47 as u64;
    v12._8_8_ = v36 as u64;
    v12._0_8_ = v6._0_8_ as u64;
    __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(&mut v15,v12);
    v6._8_8_ = v96 as i64;
    v6._0_8_ = v16 as *mut ();
    v136._8_8_ = v98 as u64;
    v136._0_8_ = v97 as u64;
    v137._0_16_ = v99._0_16_;
    v138._8_8_ = v101;
    v138._0_8_ = v100;
    if v36 != 0x80 as *mut u64 {
      v43 = 1 << (v38 as u64 & 0x3f);
      v18 = v38 as u64 & 0x40 == 0;
      v21 = v43;
      if v18 {
        v21 = 0;
      }
      v28 = 0;
      if v18 {
        v28 = v43;
      }
      if v40 != core::ptr::null_mut__ {
        v28 = 0;
        v21 = 0;
      }
      if (v97 as u64 & v28 == 0 && v98 as u64 & v21 == 0 && (v39 = v98, v36 != v96)) {
        /* kuna: unstructured goto to label_1018a4570 */ panic!("kuna: unstructured goto to label_1018a4570");
      }
      loop {
        if v45 as u64 & 0xffffff80 != 0 { // branch-flip
// label_1018a4268:
          if v45 == v96 {
            /* kuna: unstructured goto to label_1018a4270 */ panic!("kuna: unstructured goto to label_1018a4270");
          }
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,v45);
        }
        else {
          v21 = (v98 as u64) >> (v45 as u64 & 0x3f);
          if v45 as u64 & 0x40 == 0 {
            v21 = ((v98 as i64) << 1) << (!(v45 as u32 & 0x7f) as u64 & 0x3f) | (v97 as u64) >> (v45 as u64 & 0x3f);
          }
          if v21 & 1 == 0 {
            /* kuna: unstructured goto to label_1018a4268 */ panic!("kuna: unstructured goto to label_1018a4268");
          }
// label_1018a4270:
        }
        v39 = (v45 as i64 - v36 as i64) as *mut u64;
        if ((v36 <= v45 && (v45 <= v96)) && ((v36 == v96 || (((v20 as i32 != 0 || (0xc0 <= *((v6._0_8_ as i64 + v36 as i64) as *mut u8))) && ((v45 == v96 || (0xc0 <= *((v6._0_8_ as i64 + v45 as i64) as *mut u8))))))))) {
          /* kuna: unstructured goto to label_1018a42b0 */ panic!("kuna: unstructured goto to label_1018a42b0");
        }
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v6._0_8_,v96,v36,v45,0x1095c5570);
// label_1018a4570:
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v6,v36);
        v98 = v39;
      }
    }
    v39 = core::ptr::null_mut__;
    v6._0_8_ = 0x1 as *mut ();
// label_1018a42bc:
    memcpy(&mut v12[4],v6._0_8_,v39 as u64);
    v6._0_8_ = v17;
    a2 = v102;
    if ((0x80 - v39 as i64) as *mut u64) < v102 {
// label_1018a45d4:
      loop {
        v6._8_8_ = a2 as i64;
// label_1018a45b0:
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuecannot_measure_after_paintingmust_call_request_layout_only_oncemust_call_prepaint_before_paintmust_call_request_layout_before_prepaintgpui::app::entity_map::Entity_ui::components::scrollbar::ScrollbarState_editor6::EditorScrollHandle__gpui::app::entity_map::Entity_editor6::Editor_scrollbar_animation_,0x2b,v6,0x1095c52e0,0x1095c5540);
        v6._0_8_ = v25;
      }
    }
    memcpy(&mut (&mut v12[4])[v39 as i64],v17,v102 as u64);
    v12._0_4_ = v102 as i32 + v39 as i32;
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v6,v9);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v9,v6,1);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v9);
    v142 = v117;
    v143 = v118;
    v144 = v119;
    v145 = v120;
    v146 = v121;
    v140 = v115;
    v141 = v116;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs53szLVEzziU_11licenses_ui(v9,v6,1);
    v142 = v131;
    v143 = v132;
    v144 = v133;
    v145 = v134;
    v146 = v135;
    v137._8_8_ = v124;
    v137._0_8_ = v123;
    v138._8_8_ = v126;
    v138._0_8_ = v125;
    v140 = v129;
    v141 = v130;
    v139._8_8_ = v128;
    v139._0_8_ = v127;
    v136._0_16_ = v122._0_16_;
    v6._0_16_ = v12._0_16_;
  }
  v23 = v6;
// label_1018a3d04:
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs53szLVEzziU_11licenses_ui(v9,v23,1);
// label_1018a3d0c:
  *a0 = v8 as u64;
  a0[1] = v55;
  a0[2] = v56;
  a0[3] = v57;
  a0[4] = v58;
  return;
}
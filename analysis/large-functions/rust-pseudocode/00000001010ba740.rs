// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1010ba740
// Symbol: __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8hsSsqM5tuH_9delta_app
// Demangled: <deltadb::rope::Rope<delta_collections::allocator::ArcAllocator>>::replace

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut u64, mut a3: *mut u64, mut a4: *mut u64) // return-dupe x2
{
  let mut v1: *mut u32; // x9
  let mut v2: u64; // x8
  let mut v3: bool; // tmp
  let mut v4: [u8; 16]; // d0 | d1 | q1 | stack - 0x100 | stack - 0x188 | stack - 0x190 | stack - 0x220 | stack - 0x260 | stack - 0x328 | stack - 0x32c | stack - 0x330 | stack - 0x430 | stack - 0xf8 | w24 | w8 | x0 | x1 | x23 | x8 | x9
  let mut v5: [u8; 16]; // q0 | stack - 0x190 | stack - 0x3b4 | stack - 0x528
  let mut v6: u32; // stack - 0x190
  let mut v7: [u8; 16]; // q0 | stack - 0x510 | stack - 0x520 | stack - 0x530
  let mut v8: *mut u64; // stack - 0x540 | x1 | x22
  let mut v9: *mut u64; // stack - 0x538 | x2 | x21
  let mut v10: u64; // d1 | stack - 0x330 | stack - 0x438
  let mut v11: [u64; 16]; // stack - 0x4d0
  let mut v12: *mut u8; // d0 | d1 | stack - 0x100 | stack - 0x220 | x0 | x9
  let mut v13: [u8; 16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x190 | stack - 0x3b4 | w8 | x0 | x8
  let mut v14: [u8; 16]; // q0 | stack - 0x190 | stack - 0x3b4
  let mut v15: u32; // stack - 0x330 | w22 | w24 | w8
  let mut v16: u32; // stack - 0x32c
  let mut v17: u64; // d0 | d1 | stack - 0x100 | stack - 0x2a0
  let mut v18: *mut (); // d1 | stack - 0x100 | stack - 0x260 | x1
  let mut v19: bool; // cy | tmpcy | tmpzr | zr
  let mut v20: u64; // x0 | x10 | x11 | x12 | x23 | x8 | x9
  let mut v21: u64; // x1 | x12 | x17 | x24 | x8 | x9
  let mut v22: *mut u64; // x1
  let mut v23: *mut u64; // x1
  let mut v24: *mut u8; // d1 | stack - 0x100 | stack - 0x220 | x0 | x1 | x21 | x8
  let mut v25: *mut u64; // x1
  let mut v26: *mut u64; // q1 | stack - 0x208 | stack - 0x218 | stack - 0x548 | stack - 0xe8 | stack - 0xf8 | x1 | x22 | x25 | x9
  let mut v27: *mut (); // stack - 0x100 | x1
  let mut v28: *mut (); // x1
  let mut v29: *mut u64; // q0 | q1 | stack - 0x208 | stack - 0x218 | stack - 0x298 | stack - 0x4e8 | stack - 0x550 | stack - 0x560 | stack - 0x568 | stack - 0xe8 | stack - 0xf8 | x1 | x10 | x13 | x16 | x19 | x20 | x21 | x25 | x28 | x8 | x9
  let mut v30: i64; // stack - 0xf8 | x0 | x8 | x9
  let mut v31: i64; // x8 | x9
  let mut v32: u64; // x8 | x9
  let mut v33: *mut u64; // q0 | stack - 0x208 | stack - 0x218 | stack - 0x248 | stack - 0x450 | stack - 0x550 | stack - 0x558 | stack - 0x560 | stack - 0xe8 | stack - 0xf8 | x1 | x10 | x13 | x15 | x16 | x20 | x22 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  let mut v34: u64; // x9
  let mut v35: u64; // x10 | x12 | x14 | x8 | x9
  let mut v36: u64; // stack - 0x560 | stack - 0x580 | stack - 0xf0 | x10 | x11 | x12 | x14 | x15 | x25 | x8 | x9
  let mut v37: u64; // x12
  let mut v38: *mut u64; // x13
  let mut v39: *mut u64; // x13
  let mut v40: u64; // x14
  let mut v41: *mut u64; // x15
  let mut v42: *mut u64; // d0 | stack - 0x188 | stack - 0x210 | stack - 0x250 | stack - 0x290 | stack - 0x570 | stack - 0xf0 | x10 | x15 | x20 | x26 | x28 | x3 | x8 | x9
  let mut v43: *mut u64; // x15
  let mut v44: *mut u64; // d0 | stack - 0x210 | stack - 0x550 | stack - 0xf0 | x15 | x28
  let mut v45: *mut u64; // x16
  let mut v46: *mut u64; // q0 | stack - 0x208 | stack - 0x560 | stack - 0xe8 | x13 | x16 | x25
  let mut v47: *mut u64; // d0 | q0 | stack - 0x208 | stack - 0x248 | stack - 0x250 | stack - 0x288 | stack - 0x4e0 | stack - 0x550 | stack - 0x578 | stack - 0xe8 | stack - 0xf0 | x10 | x11 | x13 | x19 | x20 | x24 | x25 | x27 | x28 | x3 | x8 | x9
  let mut v48: u32; // stack - 0x330 | w12 | w13 | w20 | w22 | w23 | w27 | w8
  let mut v49: *mut u64; // d1 | q1 | stack - 0x210 | stack - 0x218 | stack - 0x288 | stack - 0x4e0 | stack - 0x548 | stack - 0x550 | stack - 0x560 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x0 | x10 | x2 | x21 | x22 | x23 | x25 | x26 | x28 | x8 | x9
  let mut v50: *mut u64; // q0 | stack - 0x218 | stack - 0x450 | stack - 0x558 | stack - 0xf8 | x1 | x13 | x15 | x22 | x23 | x24 | x8
  let mut v51: *mut u64; // q0 | stack - 0x208 | stack - 0x550 | stack - 0x560 | stack - 0xe8 | x1 | x10 | x13 | x16 | x20 | x25 | x28 | x8 | x9
  let mut v52: u64; // x26
  let mut v53: *mut u64; // q0 | stack - 0x218 | stack - 0x248 | stack - 0x4e0 | stack - 0x548 | stack - 0xe8 | x0 | x10 | x23 | x26
  let mut v54: *mut *mut u64; // stack - 0x100 | x27
  let mut v55: *mut u64; // d0 | stack - 0x210 | stack - 0xf0 | x28
  let mut v56: *mut u64; // stack - 0x560 | x1 | x25 | x8
  let mut v57: *mut u64; // q0 | stack - 0x218 | stack - 0x450 | stack - 0x558 | stack - 0xf8 | x1 | x13 | x15 | x22 | x23 | x24 | x8
  let mut v58: *mut u64; // d0 | stack - 0x188 | stack - 0x210 | stack - 0x550 | stack - 0xf0 | x15 | x22 | x28 | x8 | x9
  let mut v59: *mut u64; // q1 | stack - 0x218 | stack - 0x548 | stack - 0xf8 | x1 | x23
  let mut v60: [u8; 16]; // q0 | stack - 0x510 | stack - 0x520 | stack - 0x530
  let mut v61: [u8; 16]; // q0 | stack - 0x510 | stack - 0x520 | stack - 0x530
  let mut v62: u32; // stack - 0x500
  let mut v63: u64; // stack - 0x4f0 | x9
  let mut v64: *mut u64; // stack - 0x4e8 | x10 | x8
  let mut v65: *mut u64; // stack - 0x4e0 | x0 | x10 | x11 | x23 | x9
  let mut v66: u32; // stack - 0x4d8 | w8
  let mut v67: *mut u64; // stack - 0x450 | stack - 0x558 | x10 | x24 | x8
  let mut v68: u64; // stack - 0x448
  let mut v69: u64; // q1 | stack - 0x430
  let mut v70: u64; // d0 | stack - 0x428
  let mut v71: u64; // q0 | stack - 0x420
  let mut v72: u64; // d0 | stack - 0x418
  let mut v73: u64; // q0 | stack - 0x410
  let mut v74: u64; // d1 | stack - 0x408
  let mut v75: u64; // q1 | stack - 0x400
  let mut v76: u64; // d1 | stack - 0x3f8
  let mut v77: u64; // q1 | stack - 0x3f0
  let mut v78: u64; // d0 | stack - 0x3e8
  let mut v79: u64; // q0 | stack - 0x3e0
  let mut v80: u64; // d0 | stack - 0x3d8
  let mut v81: u64; // q0 | stack - 0x3d0
  let mut v82: u64; // d1 | stack - 0x3c8
  let mut v83: u64; // q1 | stack - 0x3c0
  let mut v84: u32; // stack - 0x3b8 | w8
  let mut v85: [u8; 16]; // q1 | stack - 0x3a4
  let mut v86: u64; // d2 | stack - 0x170 | stack - 0x394
  let mut v87: u64; // q2 | stack - 0x168 | stack - 0x38c
  let mut v88: [u8; 16]; // q3 | stack - 0x384
  let mut v89: [u8; 16]; // q2 | stack - 0x374
  let mut v90: u64; // d0 | stack - 0x364
  let mut v91: u64; // q0 | stack - 0x35c
  let mut v92: u64; // d1 | stack - 0x354
  let mut v93: u64; // q1 | stack - 0x34c
  let mut v94: u64; // d2 | stack - 0x344
  let mut v95: u64; // q2 | stack - 0x33c
  let mut v96: u32; // stack - 0x334 | w8
  let mut v97: u64; // q1 | stack - 0x328 | stack - 0x430
  let mut v98: u64; // d0 | stack - 0x320 | stack - 0x428
  let mut v99: u64; // q0 | stack - 0x318 | stack - 0x420
  let mut v100: u64; // d0 | stack - 0x310 | stack - 0x418 | stack - 0xe0
  let mut v101: u64; // q0 | stack - 0x308 | stack - 0x410 | stack - 0xd8
  let mut v102: u64; // d1 | stack - 0x300 | stack - 0x408 | stack - 0xd0
  let mut v103: u64; // q1 | stack - 0x2f8 | stack - 0x400 | stack - 0xc8
  let mut v104: u64; // d1 | stack - 0x2f0 | stack - 0x3f8
  let mut v105: u64; // q1 | stack - 0x2e8 | stack - 0x3f0
  let mut v106: u64; // d0 | stack - 0x2e0 | stack - 0x3e8
  let mut v107: u64; // q0 | stack - 0x2d8 | stack - 0x3e0
  let mut v108: u64; // d0 | stack - 0x2d0 | stack - 0x3d8
  let mut v109: u64; // q0 | stack - 0x2c8 | stack - 0x3d0
  let mut v110: u64; // d1 | stack - 0x2c0 | stack - 0x3c8
  let mut v111: u64; // q1 | stack - 0x2b8 | stack - 0x3c0
  let mut v112: u32; // stack - 0x2b0 | stack - 0x3b8 | w8
  let mut v113: *mut u64; // q0 | q1 | stack - 0x298 | stack - 0xf8 | x19 | x21
  let mut v114: *mut u64; // d0 | d1 | stack - 0x290 | stack - 0xf0 | x24 | x28 | x9
  let mut v115: *mut u64; // q0 | q1 | stack - 0x288 | stack - 0xe8 | x22 | x27 | x8
  let mut v116: [u8; 16]; // q0 | stack - 0x280 | stack - 0xe0
  let mut v117: u64; // d1 | stack - 0x270 | stack - 0xd0
  let mut v118: u64; // q1 | stack - 0x268 | stack - 0xc8
  let mut v119: *mut u64; // q1 | stack - 0x258 | stack - 0xf8 | x19 | x20 | x21
  let mut v120: *mut u64; // d0 | stack - 0x250 | stack - 0xf0 | x10 | x27 | x28
  let mut v121: *mut u64; // q0 | stack - 0x248 | stack - 0xe8 | x26 | x27 | x8
  let mut v122: [u8; 16]; // q0 | stack - 0x240
  let mut v123: u64; // d1 | stack - 0x230 | stack - 0xd0
  let mut v124: u64; // q1 | stack - 0x228 | stack - 0xc8
  let mut v125: *mut u64; // q0 | q1 | stack - 0x218 | stack - 0x558 | stack - 0xf8 | x1 | x22 | x23 | x8
  let mut v126: *mut u64; // d0 | d1 | stack - 0x210 | stack - 0xf0 | x13 | x15 | x21 | x26 | x28
  let mut v127: *mut u64; // q0 | q1 | stack - 0x208 | stack - 0xe8 | x13 | x15 | x16 | x22 | x25
  let mut v128: u64; // d0 | stack - 0x200 | stack - 0xe0 | x10 | x9
  let mut v129: u64; // q0 | stack - 0x1f8 | stack - 0xd8 | x9
  let mut v130: u64; // d1 | stack - 0x1f0 | stack - 0xd0 | x10 | x12 | x9
  let mut v131: u64; // q1 | stack - 0x1e8 | stack - 0xc8 | x10 | x11
  let mut v132: u64; // d1 | stack - 0x1e0
  let mut v133: u64; // q1 | stack - 0x1d8
  let mut v134: u64; // d0 | stack - 0x1d0
  let mut v135: u64; // q0 | stack - 0x1c8
  let mut v136: u64; // d0 | stack - 0x1c0
  let mut v137: u64; // q0 | stack - 0x1b8
  let mut v138: u64; // d1 | stack - 0x1b0
  let mut v139: u64; // q1 | stack - 0x1a8
  let mut v140: u32; // stack - 0x1a0 | w8
  let mut v141: [u8; 16]; // q0 | q1 | stack - 0x160 | stack - 0x170 | stack - 0x178 | stack - 0x180 | stack - 0x3a4 | x12 | x13 | x14
  let mut v142: [u8; 16]; // d2 | q0 | q2 | stack - 0x160 | stack - 0x168 | stack - 0x170 | stack - 0x180 | stack - 0x38c | stack - 0x394 | x8 | x9
  let mut v143: [u8; 16]; // q0 | q3 | stack - 0x158 | stack - 0x160 | stack - 0x170 | stack - 0x180 | stack - 0x384 | x10 | x11 | x8 | x9
  let mut v144: [u8; 16]; // q2 | stack - 0x150 | stack - 0x374
  let mut v145: u64; // d0 | stack - 0x140 | stack - 0x364
  let mut v146: u64; // q0 | stack - 0x138 | stack - 0x35c
  let mut v147: u64; // d1 | stack - 0x130 | stack - 0x354
  let mut v148: u64; // q1 | stack - 0x128 | stack - 0x34c
  let mut v149: u64; // d2 | stack - 0x120 | stack - 0x344
  let mut v150: u64; // q2 | stack - 0x118 | stack - 0x33c
  let mut v151: u32; // stack - 0x110 | stack - 0x334 | w8
  let mut v152: [u8; 16]; // d0 | q0 | stack - 0x180 | stack - 0x318 | stack - 0x320 | stack - 0x420 | stack - 0x428 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | stack - 0xf0 | x13 | x14 | x15
  let mut v153: [u8; 16]; // d0 | q0 | stack - 0x170 | stack - 0x1f8 | stack - 0x200 | stack - 0x240 | stack - 0x280 | stack - 0x308 | stack - 0x310 | stack - 0x410 | stack - 0x418 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | stack - 0xf0 | x10 | x8 | x9
  let mut v154: [u8; 16]; // d1 | q0 | q1 | stack - 0x160 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x228 | stack - 0x230 | stack - 0x268 | stack - 0x270 | stack - 0x2f8 | stack - 0x300 | stack - 0x400 | stack - 0x408 | stack - 0xc8 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x10 | x11 | x12 | x9
  let mut v155: u64; // d1 | stack - 0x150 | stack - 0x1e0 | stack - 0x2f0 | stack - 0x3f8 | stack - 0xc0
  let mut v156: u64; // q1 | stack - 0x148 | stack - 0x1d8 | stack - 0x2e8 | stack - 0x3f0 | stack - 0xb8
  let mut v157: u64; // d0 | stack - 0x140 | stack - 0x1d0 | stack - 0x2e0 | stack - 0x3e8 | stack - 0xb0
  let mut v158: u64; // q0 | stack - 0x138 | stack - 0x1c8 | stack - 0x2d8 | stack - 0x3e0 | stack - 0xa8
  let mut v159: u64; // d0 | stack - 0x130 | stack - 0x1c0 | stack - 0x2d0 | stack - 0x3d8 | stack - 0xa0
  let mut v160: u64; // q0 | stack - 0x128 | stack - 0x1b8 | stack - 0x2c8 | stack - 0x3d0 | stack - 0x98
  let mut v161: u64; // d1 | stack - 0x120 | stack - 0x1b0 | stack - 0x2c0 | stack - 0x3c8 | stack - 0x90
  let mut v162: u64; // q1 | stack - 0x118 | stack - 0x1a8 | stack - 0x2b8 | stack - 0x3c0 | stack - 0x88
  let mut v163: u32; // stack - 0x110 | stack - 0x1a0 | stack - 0x2b0 | stack - 0x3b8 | stack - 0x80 | w8
  
  if (a2 <= a1 && (a4 == core::ptr::null_mut__)) {
    return;
  }
  v48 = *((*a0 + 0x20) as *mut u32);
  v62 = 0;
  v7._0_16_ = ZEXT816(0);
  v42 = a3;
  v8 = a1;
  v9 = a2;
  v60._0_16_ = v7._0_16_;
  v61._0_16_ = v7._0_16_;
  if v48 != 0 {
    v50 = (v48 as u64 * 0x38) as *mut u64;
    v29 = (*a0 + 0x28) as *mut u64;
    loop {
      v51 = &mut v29[7];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v7,v29,1);
      v50 = &mut v50[-7];
      v29 = v51;
      if !(v50 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v29 = a0[4] as *mut u64;
  if a0[1] != 0 { // branch-flip
    if v29 != core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x109536de0);
      v29 = v22;
      v47 = v38;
      /* kuna: unstructured goto to label_1010bae94 */ panic!("kuna: unstructured goto to label_1010bae94");
    }
    v63 = 0;
    v29 = &mut a0[1];
  }
  else {
    v63 = 1;
    if v29 == core::ptr::null_mut__ {
      v63 = 2;
    }
  }
  v66 = 0;
  v67 = core::ptr::null_mut__;
  v68 = 0;
  v5._8_8_ = 0;
  v5._0_8_ = v7._8_8_;
  v7._0_16_ = v5._0_16_ << 0x40;
  v53 = v7 as *mut u64;
  v64 = v29;
  v65 = a0;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE4seekjECs8hsSsqM5tuH_9delta_app(v7,&mut v8,0);
  if v66 != 0 {
    v33 = v67;
    v54 = &mut v9;
    v42 = &mut v10;
    v29 = v11;
    v30 = (v66 as u64) << 3;
    v49 = v29;
    v47 = v65;
    loop {
      v36 = *v47;
      v26 = &mut v49[1];
      v20 = *v49;
      if *((v36 + 0x10) as *mut u32) & 1 != 0 {
        v56 = v51;
        if v20 < *((v36 + 0x728) as *mut u32) {
          v30 = v36 + v20 * 0x84;
          v48 = *((v30 + 0x72c) as *mut u32);
          v53 = (v48 as u64) as *mut u64;
          v56 = (v67 as i64 + v53 as i64) as *mut u64;
          if v48 <= 0x3f || a1 != v56 {
            __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v12,v30 + 0x730,v53);
            v42 = (a1 as i64 - v33 as i64) as *mut u64;
            v59 = ((v33 <= a1 && v42 != core::ptr::null_mut__) as u64) as *mut u64;
            v47 = v29;
            if v33 > a1 || v42 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1010ba9c8 */ panic!("kuna: unstructured goto to label_1010ba9c8");
            }
            v56 = (v33 as i64 + v53 as i64) as *mut u64;
            v57 = v33;
            v4._8_8_ = v125 as u64;
            v4._0_8_ = v12;
            v152._8_8_ = v127 as u64;
            v152._0_8_ = v126 as u64;
            v153._8_8_ = v129;
            v153._0_8_ = v128;
            v154._8_8_ = v131;
            v154._0_8_ = v130;
            v36 = v42 as u64 & 0x7f;
            v21 = -1 << (v42 as u64 & 0x3f);
            v19 = v42 as u64 & 0x40 == 0;
            v20 = v21;
            if v19 {
              v20 = v21 | 0x7fffffffffffffff >> (!(v42 as u32) as u64 & 0x3f);
            }
            v35 = 0;
            if v19 {
              v35 = v21;
            }
            v49 = (v42 as u64 & 0xffffff80) as *mut u64;
            v52 = 0xffffffffffffffff;
            if v49 == core::ptr::null_mut__ {
              v52 = !v35;
            }
            v50 = 0xffffffffffffffff as *mut u64;
            if v49 == core::ptr::null_mut__ {
              v50 = !v20 as *mut u64;
            }
            v58 = v29;
            a0 = v53;
            v29 = v125;
            v55 = v126;
            v47 = v127;
            if (v126 as u64 & 1 == 0 && (v125 != core::ptr::null_mut__)) {
              /* kuna: unstructured goto to label_1010baed0 */ panic!("kuna: unstructured goto to label_1010baed0");
            }
            /* kuna: unstructured goto to label_1010ba924 */ panic!("kuna: unstructured goto to label_1010ba924");
          }
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v7);
          v50 = v33;
        }
        v53 = core::ptr::null_mut__;
        v51 = v56;
        /* kuna: unstructured goto to label_1010baa30 */ panic!("kuna: unstructured goto to label_1010baa30");
      }
      v21 = *((v36 + 0x728) as *mut u32) as u64;
      if v21 <= v20 {
        /* kuna: unstructured goto to label_1010bbbb8 */ panic!("kuna: unstructured goto to label_1010bbbb8");
      }
      v47 = (v36 + v20 * 8 + 0x730) as *mut u64;
      v30 -= 8;
      v49 = v26;
      if !(v30 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1010bb4b0 */ panic!("kuna: unstructured goto to label_1010bb4b0");
// label_1010ba924:
  if v49 != core::ptr::null_mut__ { // branch-flip
// label_1010ba94c:
    if v42 == v29 {
      /* kuna: unstructured goto to label_1010ba954 */ panic!("kuna: unstructured goto to label_1010ba954");
    }
// label_1010bae94:
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,v42);
    v19 = v42 == v29;
    v30 = v4._0_8_ as i64;
    v53 = a0;
    v49 = v56;
    if v42 <= v29 {
      /* kuna: unstructured goto to label_1010ba964 */ panic!("kuna: unstructured goto to label_1010ba964");
    }
  }
  else {
    v20 = (v47 as u64) >> (v36 & 0x3f);
    if v36 & 0x40 == 0 {
      v20 = ((v47 as i64) << 1) << (!(v36 as u32) as u64 & 0x3f) | (v55 as u64) >> (v36 & 0x3f);
    }
    if v20 & 1 == 0 {
      /* kuna: unstructured goto to label_1010ba94c */ panic!("kuna: unstructured goto to label_1010ba94c");
    }
// label_1010ba954:
    v19 = v42 == v29;
    v30 = v4._0_8_ as i64;
    v53 = a0;
    v49 = v56;
    if v42 <= v29 {
// label_1010ba964:
      if v19 {
        /* kuna: unstructured goto to label_1010ba97c */ panic!("kuna: unstructured goto to label_1010ba97c");
      }
      v30 = v4._0_8_ as i64;
      v49 = v56;
      if 0xc0 <= *((v4._0_8_ as i64 + v42 as i64) as *mut u8) {
        /* kuna: unstructured goto to label_1010ba97c */ panic!("kuna: unstructured goto to label_1010ba97c");
      }
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,v29,0,v42,0x10957c640);
  v29 = v23;
  v36 = v37;
  v47 = v39;
// label_1010baed0:
  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,0);
  a0 = v53;
  /* kuna: unstructured goto to label_1010ba924 */ panic!("kuna: unstructured goto to label_1010ba924");
// label_1010ba97c:
  v141._8_8_ = v47 as u64 & v50 as u64;
  v141._0_8_ = v55 as u64 & v52;
  v142._8_8_ = v153._8_8_ & v50 as u64;
  v142._0_8_ = v153._0_8_ & v52;
  v143._8_8_ = v154._8_8_ & v50 as u64;
  v143._0_8_ = v154._0_8_ & v52;
  v13._8_8_ = v42 as u64;
  v13._0_8_ = v4._0_8_;
  __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(&mut v10,v13);
  v33 = v57;
  v47 = v58;
// label_1010ba9c8:
  v29 = v47;
  if a2 < v56 {
    v49 = (a2 as i64 - v33 as i64) as *mut u64;
    v51 = (v53 as u64 & 0x7f) as *mut u64;
    v36 = -1 << (v53 as u64 & 0x3f);
    v48 = v53 as u32;
    v19 = v53 as u64 & 0x40 == 0;
    v20 = v36;
    if v19 {
      v20 = v36 | 0x7fffffffffffffff >> (!v48 as u64 & 0x3f);
    }
    v21 = 0;
    if v19 {
      v21 = v36;
    }
    v42 = 0xffffffffffffffff as *mut u64;
    if v48 <= 0x7f {
      v42 = !v20 as *mut u64;
    }
    v54 = 0xffffffffffffffff as *mut *mut u64;
    if v48 <= 0x7f {
      v54 = !v21 as *mut *mut u64;
    }
    if v49 == 0x80 as *mut u64 {
      v30 = 0;
      v152._0_16_ = ZEXT816(0);
      v4._0_8_ = 0x1 as *mut u8;
      v153._0_16_ = v152._0_16_;
      v154._0_16_ = v152._0_16_;
      /* kuna: unstructured goto to label_1010bae34 */ panic!("kuna: unstructured goto to label_1010bae34");
    }
    v50 = (v49 as u64 & 0x7f) as *mut u64;
    v36 = 1 << (v49 as u64 & 0x3f);
    v19 = v49 as u64 & 0x40 == 0;
    v20 = v36;
    if v19 {
      v20 = 0;
    }
    v21 = 0;
    if v19 {
      v21 = v36;
    }
    if v49 as u64 & 0xffffff80 != 0 {
      v21 = 0;
      v20 = 0;
    }
    v26 = v125;
    v44 = v126;
    v46 = v127;
    v57 = v33;
    if (v126 as u64 & v21 == 0 && v127 as u64 & v20 == 0 && (v49 != v125)) {
      /* kuna: unstructured goto to label_1010bbbdc */ panic!("kuna: unstructured goto to label_1010bbbdc");
    }
    if 0x7f < v48 {
      /* kuna: unstructured goto to label_1010bad4c */ panic!("kuna: unstructured goto to label_1010bad4c");
    }
    /* kuna: unstructured goto to label_1010bad28 */ panic!("kuna: unstructured goto to label_1010bad28");
  }
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v4,v7);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v7,v4,1);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v7);
  v53 = (v59 as u64 & 0xffffffff) as *mut u64;
  v50 = v33;
  v51 = v56;
// label_1010baa30:
  if v66 != 0 {
    v42 = &mut v10;
    v31 = (v66 as u64) << 3;
    v30 = v31;
    v33 = v29;
    v47 = v65;
    loop {
      v36 = *v47;
      v49 = &mut v33[1];
      v20 = *v33;
      if *((v36 + 0x10) as *mut u32) & 1 != 0 {
        if v20 < *((v36 + 0x728) as *mut u32) && v67 < a2 {
          v4._0_8_ = v54 as *mut u8;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11remove_withINtNvMsr_B6_IBM_pppE6remove14UnitSeekTargetjEECs8hsSsqM5tuH_9delta_app(v7,v4,1,1);
          if v66 == 0 {
            break;
          }
          v31 = (v66 as u64) << 3;
        }
        v33 = v29;
        v47 = v65;
        /* kuna: unstructured goto to label_1010bab00 */ panic!("kuna: unstructured goto to label_1010bab00");
      }
      v21 = *((v36 + 0x728) as *mut u32) as u64;
      if v21 <= v20 {
        /* kuna: unstructured goto to label_1010bbbb8 */ panic!("kuna: unstructured goto to label_1010bbbb8");
      }
      v47 = (v36 + v20 * 8 + 0x730) as *mut u64;
      v30 -= 8;
      v33 = v49;
      if !(v30 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1010bb4b0 */ panic!("kuna: unstructured goto to label_1010bb4b0");
// label_1010bbbb8:
  v30 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v20,v21,0x10953b050);
  v47 = v29;
// label_1010bbbc4:
  loop {
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,v53,a2,a1,0x10957c640);
    v26 = v25;
    v44 = v43;
    v46 = v45;
// label_1010bbbdc:
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(&mut v12,a2 as i64 - v57 as i64);
    v49 = (a2 as i64 - v57 as i64) as *mut u64;
    v58 = v44;
    v59 = v26;
    if (v53 as u32) < 0x80 {
      break;
    }
// label_1010bad4c:
    if v26 == v53 {
      /* kuna: unstructured goto to label_1010bad54 */ panic!("kuna: unstructured goto to label_1010bad54");
    }
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(&mut v12,v53);
    v49 = (a2 as i64 - v57 as i64) as *mut u64;
    v30 = v53 as i64 - v49 as i64;
    v24 = v12;
    v51 = v46;
    v29 = v46;
    v58 = v44;
    v59 = v26;
    if v49 <= v53 {
      /* kuna: unstructured goto to label_1010bad60 */ panic!("kuna: unstructured goto to label_1010bad60");
    }
// label_1010baf24:
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v26,v49,v53,0x10957c640);
    v36 = v40;
    v33 = v41;
    v49 = v53;
// label_1010baf34:
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a2);
    v21 = a2 as u64 & 0x7f;
    v57 = v33; // branch-flip
    if 0x80 <= (a1 as u32) {
// label_1010baf54:
      v53 = v49;
      if v49 != a1 {
// label_1010bacb8:
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a1);
        v21 = a2 as u64 & 0x7f;
        v53 = v49;
        v57 = v33;
      }
    }
    else {
// label_1010bac88:
      v20 = (v33 as u64) >> (v42 as u64 & 0x3f);
      if v42 as u64 & 0x40 == 0 {
        v20 = ((v33 as i64) << 1) << (!(v42 as u32) as u64 & 0x3f) | v36 >> (v42 as u64 & 0x3f);
      }
      v53 = v49;
      if (v20 & 1 == 0 && (v49 != a1)) {
        /* kuna: unstructured goto to label_1010bacb8 */ panic!("kuna: unstructured goto to label_1010bacb8");
      }
    }
    v42 = &mut v10;
    v30 = v4._0_8_ as i64;
    v51 = v29;
    if a1 <= v53 {
      /* kuna: unstructured goto to label_1010baf6c */ panic!("kuna: unstructured goto to label_1010baf6c");
    }
  }
// label_1010bad28:
  v20 = (v46 as u64) >> (v51 as u64 & 0x3f);
  if v51 as u64 & 0x40 == 0 {
    v20 = ((v46 as i64) << 1) << (!(v51 as u32) as u64 & 0x3f) | (v44 as u64) >> (v51 as u64 & 0x3f);
  }
  if v20 & 1 == 0 {
    /* kuna: unstructured goto to label_1010bad4c */ panic!("kuna: unstructured goto to label_1010bad4c");
  }
// label_1010bad54:
  v30 = v53 as i64 - v49 as i64;
  v24 = v12;
  v29 = v51;
  if v53 < v49 {
    /* kuna: unstructured goto to label_1010baf24 */ panic!("kuna: unstructured goto to label_1010baf24");
  }
// label_1010bad60:
  v24 = v12;
  v29 = v51;
  if v26 < v53 {
    /* kuna: unstructured goto to label_1010baf24 */ panic!("kuna: unstructured goto to label_1010baf24");
  }
  if v49 != v26 {
    if a2 != v57 {
      if (v12[v49 as i64] as u8) <= 0xbf {
        /* kuna: unstructured goto to label_1010baf24 */ panic!("kuna: unstructured goto to label_1010baf24");
      }
    }
    if v26 != v53 {
      if (v12[v53 as i64] as u8) <= 0xbf {
        /* kuna: unstructured goto to label_1010baf24 */ panic!("kuna: unstructured goto to label_1010baf24");
      }
    }
  }
  v48 = !(v50 as u32);
  v19 = v50 as u64 & 0x40 == 0;
  v20 = (v129 & v42 as u64) >> (v50 as u64 & 0x3f);
  v153._0_8_ = v20;
  if v19 {
    v153._0_8_ = ((v129 & v42 as u64) << 1) << (v48 as u64 & 0x3f) | (v128 & v54 as u64) >> (v50 as u64 & 0x3f);
  }
  v36 = (v46 as u64 & v42 as u64) >> (v50 as u64 & 0x3f);
  v152._0_8_ = v36;
  if v19 {
    v152._0_8_ = ((v46 as u64 & v42 as u64) << 1) << (v48 as u64 & 0x3f) | (v44 as u64 & v54 as u64) >> (v50 as u64 & 0x3f);
  }
  v152._8_8_ = 0;
  if v19 {
    v152._8_8_ = v36;
  }
  v153._8_8_ = 0;
  if v19 {
    v153._8_8_ = v20;
  }
  v20 = (v131 & v42 as u64) >> (v50 as u64 & 0x3f);
  v154._0_8_ = v20;
  if v19 {
    v154._0_8_ = ((v131 & v42 as u64) << 1) << (v48 as u64 & 0x3f) | (v130 & v54 as u64) >> (v50 as u64 & 0x3f);
  }
  v154._8_8_ = 0;
  if v19 {
    v154._8_8_ = v20;
  }
  v4._0_8_ = &mut v12[v49 as i64];
  v33 = v57;
  v29 = v47;
// label_1010bae34:
  v4._8_8_ = v30;
  __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v14,v4);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v4,v7);
  v54 = 0x1 as *mut *mut u64;
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v7,v4,1);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v7);
  v50 = v33;
  if v33 >= a1 {
    /* kuna: unstructured goto to label_1010bb070 */ panic!("kuna: unstructured goto to label_1010bb070");
  }
  /* kuna: unstructured goto to label_1010bac08 */ panic!("kuna: unstructured goto to label_1010bac08");
// label_1010baf6c:
  if ((a2 == core::ptr::null_mut__ || (0xc0 <= *((v4._0_8_ as i64 + a2 as i64) as *mut u8))) && ((v53 == a1 || (0xc0 <= *((v4._0_8_ as i64 + a1 as i64) as *mut u8))))) {
    /* kuna: unstructured goto to label_1010baf98 */ panic!("kuna: unstructured goto to label_1010baf98");
  }
  /* kuna: unstructured goto to label_1010bbbc4 */ panic!("kuna: unstructured goto to label_1010bbbc4");
// label_1010baf98:
  v48 = !(v21 as u32);
  v19 = v21 & 0x40 == 0;
  v20 = (v153._8_8_ & v50 as u64) >> (v21 & 0x3f);
  v142._0_8_ = v20;
  if v19 {
    v142._0_8_ = ((v153._8_8_ & v50 as u64) << 1) << (v48 as u64 & 0x3f) | (v153._0_8_ & v47 as u64) >> (v21 & 0x3f);
  }
  v35 = (v33 as u64 & v50 as u64) >> (v21 & 0x3f);
  v141._0_8_ = v35;
  if v19 {
    v141._0_8_ = ((v33 as u64 & v50 as u64) << 1) << (v48 as u64 & 0x3f) | (v36 & v47 as u64) >> (v21 & 0x3f);
  }
  v141._8_8_ = 0;
  if v19 {
    v141._8_8_ = v35;
  }
  v142._8_8_ = 0;
  if v19 {
    v142._8_8_ = v20;
  }
  v20 = (v154._8_8_ & v50 as u64) >> (v21 & 0x3f);
  v143._0_8_ = v20;
  if v19 {
    v143._0_8_ = ((v154._8_8_ & v50 as u64) << 1) << (v48 as u64 & 0x3f) | (v154._0_8_ & v47 as u64) >> (v21 & 0x3f);
  }
  v143._8_8_ = 0;
  if v19 {
    v143._8_8_ = v20;
  }
  v13._0_8_ = (v4._0_8_ as i64 + a2 as i64) as *mut u8;
  v53 = (v59 as u64 & 0xffffffff) as *mut u64;
// label_1010bb030:
  v13._8_8_ = v58 as u64;
  __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v14,v13);
  v51 = v29;
// label_1010bb048:
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v4,v7);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v7,v4,1);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v7);
  v33 = v50; // branch-flip
  if v53 as u64 & 1 != 0 {
// label_1010bac08:
    v108 = v80;
    v109 = v81;
    v110 = v82;
    v111 = v83;
    v112 = v84;
    v100 = v72;
    v101 = v73;
    v102 = v74;
    v103 = v75;
    v104 = v76;
    v105 = v77;
    v106 = v78;
    v107 = v79;
    v16 = (v10 >> 0x20) as u32;
    v15 = v10 as u32;
    v97 = v69;
    v98 = v70;
    v99 = v71;
  }
  else {
// label_1010bb070:
    v15 = 0;
    v50 = v33;
  }
  v47 = a3;
  if a4 != core::ptr::null_mut__ {
    v50 = (v15 as u64) as *mut u64;
    v53 = 0x80 as *mut u64;
// label_1010bb0cc:
    loop {
      if v50 != 0x80 as *mut u64 {
        v42 = (0x80 - v50 as i64) as *mut u64;
        a2 = v42;
        if a4 <= v42 {
          a2 = a4;
        }
        loop {
          if a4 <= a2 {
            if v42 < a2 {
              /* kuna: unstructured goto to label_1010bbd4c */ panic!("kuna: unstructured goto to label_1010bbd4c");
            }
            memcpy(((&mut v15 as u64 | 4) + v50 as i64) as *mut u8,a3,a2 as u64);
            v15 = v50 as i32 + a2 as i32;
            v47 = a3;
            /* kuna: unstructured goto to label_1010bb158 */ panic!("kuna: unstructured goto to label_1010bb158");
          }
          if 0xbf < *((a3 as i64 + a2 as i64) as *mut u8) {
            if v42 < a2 {
              /* kuna: unstructured goto to label_1010bbd4c */ panic!("kuna: unstructured goto to label_1010bbd4c");
            }
            v47 = (a3 as i64 + a2 as i64) as *mut u64;
            memcpy(((&mut v15 as u64 | 4) + v50 as i64) as *mut u8,a3,a2 as u64);
            v24 = (v50 as i64 + a2 as i64) as *mut u8;
            v50 = (v24 as u64 & 0xffffffff) as *mut u64;
            v15 = v24 as u32;
            a4 = (a4 as i64 - a2 as i64) as *mut u64;
            a3 = v47;
            v51 = v47;
            if a4 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1010bb158 */ panic!("kuna: unstructured goto to label_1010bb158");
            }
            /* kuna: unstructured goto to label_1010bb0cc */ panic!("kuna: unstructured goto to label_1010bb0cc");
          }
          a2 = (a2 as i64 + -1) as *mut u64;
          if !(a2 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      v159 = v108;
      v160 = v109;
      v161 = v110;
      v162 = v111;
      v163 = v112;
      v153._8_8_ = v101;
      v153._0_8_ = v100;
      v154._8_8_ = v103;
      v154._0_8_ = v102;
      v155 = v104;
      v156 = v105;
      v157 = v106;
      v158 = v107;
      v4._4_4_ = v16;
      v4._0_4_ = v15;
      v4._8_8_ = v97;
      v152._8_8_ = v99;
      v152._0_8_ = v98;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v4,1);
      v50 = core::ptr::null_mut__;
      v15 = 0;
    }
  }
// label_1010bb158:
  v42 = &mut v10;
  a3 = v47;
  if v54 as u64 & 1 != 0 {
    v147 = v92;
    v148 = v93;
    v149 = v94;
    v150 = v95;
    v151 = v96;
    v142._8_8_ = v87;
    v142._0_8_ = v86;
    v143._0_16_ = v88._0_16_;
    v145 = v90;
    v146 = v91;
    v144._0_16_ = v89._0_16_;
    v13._0_16_ = v14._0_16_;
    v5._0_16_ = v13._0_16_;
    v141._0_16_ = v85._0_16_;
    v13._0_4_ = SUB164(v14._0_16_,0);
    v6 = v13._0_4_;
    v13._0_16_ = v5._0_16_;
    __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v12,v13 as u64 | 4,v6);
    v53 = v125;
    if v125 != core::ptr::null_mut__ {
      v51 = v127;
      v42 = v126;
      a2 = (&mut v15 as u64 | 4) as *mut u64;
      a4 = core::ptr::null_mut__;
      v48 = v15;
      loop {
        if v48 == 0x80 {
          v159 = v108;
          v160 = v109;
          v161 = v110;
          v162 = v111;
          v163 = v112;
          v153._8_8_ = v101;
          v153._0_8_ = v100;
          v154._8_8_ = v103;
          v154._0_8_ = v102;
          v155 = v104;
          v156 = v105;
          v157 = v106;
          v158 = v107;
          v4._4_4_ = v16;
          v4._0_4_ = v15;
          v4._8_8_ = v97;
          v152._8_8_ = v99;
          v152._0_8_ = v98;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v4,1);
          v48 = 0;
          v15 = 0;
        }
        v26 = v127;
        v49 = v126;
        v33 = v125;
        v54 = (v48 as u64) as *mut *mut u64;
        v50 = (0x80 - v54 as i64) as *mut u64;
        v47 = v50;
        if ((v53 as i64 - a4 as i64) as *mut u64) <= v50 {
          v47 = (v53 as i64 - a4 as i64) as *mut u64;
        }
        v47 = (v47 as i64 + a4 as i64) as *mut u64;
        a3 = v47; // branch-flip
        if v47 <= a4 {
// label_1010bb2a4:
          v47 = a3;
          if a3 == a4 {
            /* kuna: unstructured goto to label_1010bb2ac */ panic!("kuna: unstructured goto to label_1010bb2ac");
          }
          v4._8_8_ = v125 as u64;
          v4._0_8_ = v12;
          v152._8_8_ = v127 as u64;
          v152._0_8_ = v126 as u64;
          v153._8_8_ = v129;
          v153._0_8_ = v128;
          v154._8_8_ = v131;
          v154._0_8_ = v130;
          if a4 != 0x80 as *mut u64 { // branch-flip
            v36 = 1 << (a4 as u64 & 0x3f);
            v19 = a4 as u64 & 0x40 == 0;
            v20 = v36;
            if v19 {
              v20 = 0;
            }
            v21 = 0;
            if v19 {
              v21 = v36;
            }
            if a4 as u64 & 0xffffff80 != 0 {
              v21 = 0;
              v20 = 0;
            }
            if (v126 as u64 & v21 != 0 || v127 as u64 & v20 != 0 || (a4 == v125)) {
              if a3 as u64 & 0xffffff80 != 0 {
                /* kuna: unstructured goto to label_1010bb360 */ panic!("kuna: unstructured goto to label_1010bb360");
              }
// label_1010bb38c:
              v20 = (v26 as u64) >> (a3 as u64 & 0x3f);
              if a3 as u64 & 0x40 == 0 {
                v20 = ((v26 as i64) << 1) << (!(a3 as u32 & 0x7f) as u64 & 0x3f) | (v49 as u64) >> (a3 as u64 & 0x3f);
              }
              if (v20 & 1 != 0 || (a3 == v33)) {
                /* kuna: unstructured goto to label_1010bb3c0 */ panic!("kuna: unstructured goto to label_1010bb3c0");
              }
// label_1010bb42c:
              __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a3);
            }
            else {
              v57 = v125;
              __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a4);
              if a3 as u64 & 0xffffff80 == 0 {
                /* kuna: unstructured goto to label_1010bb38c */ panic!("kuna: unstructured goto to label_1010bb38c");
              }
// label_1010bb360:
              if a3 != v33 {
                /* kuna: unstructured goto to label_1010bb42c */ panic!("kuna: unstructured goto to label_1010bb42c");
              }
// label_1010bb3c0:
            }
            if ((a3 < a4 || (v49 = (a3 as i64 - a4 as i64) as *mut u64, v33 < a3)) || ((a4 != v33 && (((a4 != core::ptr::null_mut__ && (*((v4._0_8_ as i64 + a4 as i64) as *mut u8) <= 0xbf)) || ((a3 != v33 && (*((v4._0_8_ as i64 + a3 as i64) as *mut u8) <= 0xbf)))))))) {
              __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v4._0_8_,v33,a4,a3,0x10957c640);
              break;
            }
            v24 = (v4._0_8_ as i64 + a4 as i64) as *mut u8;
            if v50 < v49 {
              /* kuna: unstructured goto to label_1010bbd24 */ panic!("kuna: unstructured goto to label_1010bbd24");
            }
          }
          else {
            v49 = core::ptr::null_mut__;
            v24 = 0x1 as *mut u8;
          }
          memcpy((a2 as i64 + v54 as i64) as *mut u8,v24,v49 as u64);
          v48 += v49 as i32;
          v15 = v48;
        }
        else {
          loop {
            v36 = 1 << (v47 as u64 & 0x3f);
            v19 = v47 as u64 & 0x40 == 0;
            v20 = v36;
            if v19 {
              v20 = 0;
            }
            v21 = 0;
            if v19 {
              v21 = v36;
            }
            if v47 as u64 & 0xffffff80 != 0 {
              v21 = 0;
              v20 = 0;
            }
            a3 = v47;
            if (v53 == v47 || (v21 & v42 as u64 != 0 || v20 & v51 as u64 != 0)) {
              /* kuna: unstructured goto to label_1010bb2a4 */ panic!("kuna: unstructured goto to label_1010bb2a4");
            }
            v47 = (v47 as i64 + -1) as *mut u64;
            if !(a4 < v47) {
              break;
            }
          }
// label_1010bb2ac:
          if v48 != 0 { // branch-flip
            v159 = v108;
            v160 = v109;
            v161 = v110;
            v162 = v111;
            v163 = v112;
            v153._8_8_ = v101;
            v153._0_8_ = v100;
            v154._8_8_ = v103;
            v154._0_8_ = v102;
            v155 = v104;
            v156 = v105;
            v157 = v106;
            v158 = v107;
            v4._4_4_ = v16;
            v4._0_4_ = v15;
            v4._8_8_ = v97;
            v152._8_8_ = v99;
            v152._0_8_ = v98;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v4,1);
            v48 = 0;
            v15 = 0;
            a3 = a4;
          }
          else {
            v48 = 0;
            a3 = a4;
          }
        }
        v19 = a3 < v53;
        a4 = a3;
        a3 = v47;
        if !(v19) {
          break;
        }
      }
    }
  }
  a1 = (v15 as u64) as *mut u64;
  if v15 == 0 {
    return;
  }
  if 0x40 <= v15 {
    /* kuna: unstructured goto to label_1010bb534 */ panic!("kuna: unstructured goto to label_1010bb534");
  }
  if v66 == 0 {
    /* kuna: unstructured goto to label_1010bb4b0 */ panic!("kuna: unstructured goto to label_1010bb4b0");
  }
  v30 = (v66 as u64) << 3;
  v47 = v65;
  v33 = v29;
  loop {
    v36 = *v47;
    v29 = &mut v33[1];
    v20 = *v33;
    if *((v36 + 0x10) as *mut u32) & 1 != 0 {
      /* kuna: unstructured goto to label_1010bb4c8 */ panic!("kuna: unstructured goto to label_1010bb4c8");
    }
    v21 = *((v36 + 0x728) as *mut u32) as u64;
    if v21 <= v20 {
      break;
    }
    v47 = (v36 + v20 * 8 + 0x730) as *mut u64;
    v30 -= 8;
    v33 = v29;
    if v30 == 0 {
      /* kuna: unstructured goto to label_1010bb4b0 */ panic!("kuna: unstructured goto to label_1010bb4b0");
    }
  }
  /* kuna: unstructured goto to label_1010bbbb8 */ panic!("kuna: unstructured goto to label_1010bbbb8");
// label_1010bbadc:
  v24 = (v4._0_8_ as i64 + a3 as i64) as *mut u8;
  a4 = v113;
  if (0x81 as *mut u64) <= v49 {
// label_1010bbd24:
    v4._8_8_ = v49 as u64;
    v4._0_8_ = v24;
    /* kuna: unstructured goto to label_1010bbd28 */ panic!("kuna: unstructured goto to label_1010bbd28");
  }
  /* kuna: unstructured goto to label_1010bbae8 */ panic!("kuna: unstructured goto to label_1010bbae8");
  loop {
    v47 = (v36 + v20 * 8 + 0x730) as *mut u64;
    v31 -= 8;
    v33 = v49;
    if v31 == 0 {
      break;
    }
// label_1010bab00:
    v36 = *v47;
    v49 = &mut v33[1];
    v20 = *v33;
    if *((v36 + 0x10) as *mut u32) & 1 != 0 {
      if *((v36 + 0x728) as *mut u32) > v20 {
        v30 = v36 + v20 * 0x84;
        v1 = (v30 + 0x72c) as *mut u32;
        v19 = v67 <= a2;
        a2 = (a2 as i64 - v67 as i64) as *mut u64;
        if v19 && a2 != core::ptr::null_mut__ { // branch-flip
          a1 = (*v1 as u64) as *mut u64;
          v58 = (a1 as i64 - a2 as i64) as *mut u64;
          v54 = ((a2 <= a1 && v58 != core::ptr::null_mut__) as u64) as *mut *mut u64;
          if a2 > a1 || v58 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1010bb048 */ panic!("kuna: unstructured goto to label_1010bb048");
          }
        }
        else {
          v48 = *v1;
          if 0x3f < v48 {
            /* kuna: unstructured goto to label_1010bac00 */ panic!("kuna: unstructured goto to label_1010bac00");
          }
          a2 = core::ptr::null_mut__;
          v58 = (v48 as u64) as *mut u64;
          v54 = ((v58 != core::ptr::null_mut__) as u64) as *mut *mut u64;
          a1 = v58;
          if v58 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1010bb048 */ panic!("kuna: unstructured goto to label_1010bb048");
          }
        }
        __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v4,v30 + 0x730,a1);
        v42 = (a1 as u64 & 0x7f) as *mut u64;
        v36 = -1 << (a1 as u64 & 0x3f);
        v48 = a1 as u32;
        v19 = a1 as u64 & 0x40 == 0;
        v20 = v36;
        if v19 {
          v20 = v36 | 0x7fffffffffffffff >> (!v48 as u64 & 0x3f);
        }
        v21 = 0;
        if v19 {
          v21 = v36;
        }
        v50 = 0xffffffffffffffff as *mut u64;
        if v48 <= 0x7f {
          v50 = !v20 as *mut u64;
        }
        v47 = 0xffffffffffffffff as *mut u64;
        if v48 <= 0x7f {
          v47 = !v21 as *mut u64;
        }
        if a2 == 0x80 as *mut u64 {
          v58 = core::ptr::null_mut__;
          v141._0_16_ = ZEXT816(0);
          v13._0_8_ = 0x1 as *mut u8;
          v142._0_16_ = v141._0_16_;
          v143._0_16_ = v141._0_16_;
          /* kuna: unstructured goto to label_1010bb030 */ panic!("kuna: unstructured goto to label_1010bb030");
        }
        v21 = a2 as u64 & 0x7f;
        v36 = 1 << (a2 as u64 & 0x3f);
        v19 = a2 as u64 & 0x40 == 0;
        v20 = v36;
        if v19 {
          v20 = 0;
        }
        v35 = 0;
        if v19 {
          v35 = v36;
        }
        if a2 as u64 & 0xffffff80 != 0 {
          v35 = 0;
          v20 = 0;
        }
        v36 = v152._0_8_;
        v33 = v152._8_8_ as *mut u64;
        v49 = v4._8_8_ as *mut u64;
        v59 = v53;
        if (v152._0_8_ & v35 == 0 && v152._8_8_ & v20 == 0 && (a2 != v4._8_8_ as *mut u64)) {
          /* kuna: unstructured goto to label_1010baf34 */ panic!("kuna: unstructured goto to label_1010baf34");
        }
        if 0x7f < v48 {
          /* kuna: unstructured goto to label_1010baf54 */ panic!("kuna: unstructured goto to label_1010baf54");
        }
        /* kuna: unstructured goto to label_1010bac88 */ panic!("kuna: unstructured goto to label_1010bac88");
      }
// label_1010bac00:
      v54 = core::ptr::null_mut__;
      v33 = v50;
      if v53 as i32 == 0 {
        /* kuna: unstructured goto to label_1010bb070 */ panic!("kuna: unstructured goto to label_1010bb070");
      }
      /* kuna: unstructured goto to label_1010bac08 */ panic!("kuna: unstructured goto to label_1010bac08");
    }
    v21 = *((v36 + 0x728) as *mut u32) as u64;
    if v21 <= v20 {
      /* kuna: unstructured goto to label_1010bbbb8 */ panic!("kuna: unstructured goto to label_1010bbbb8");
    }
  }
// label_1010bb4b0:
  v20 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
  v36 = v34;
// label_1010bb4c8:
  if v20 < *((v36 + 0x728) as *mut u32) {
    v30 = v36 + v20 * 0x84;
    v48 = *((v30 + 0x72c) as *mut u32);
    v24 = (v48 as u64 + a1 as i64) as *mut u8;
    if (0x81 as *mut u8) <= v24 {
      v20 = &mut v15 as u64 | 4;
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v17,v20,a1);
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v18,v30 + 0x730,*((v30 + 0x72c) as *mut u32));
      v47 = v115;
      v42 = v114;
      v29 = v113;
      a3 = ((v24 as u64) >> 1) as *mut u64;
      a4 = (a3 as i64 - v113 as i64) as *mut u64;
      if v113 <= a3 && a4 != core::ptr::null_mut__ {
        loop {
          v21 = 1 << (a4 as u64 & 0x3f);
          v19 = a4 as u64 & 0x40 == 0;
          v36 = v21;
          if v19 {
            v36 = 0;
          }
          v35 = 0;
          if v19 {
            v35 = v21;
          }
          if a4 as u64 & 0xffffff80 != 0 {
            v35 = 0;
            v36 = 0;
          }
          v19 = v35 & v120 as u64 == 0;
          v3 = v36 & v121 as u64 == 0;
          v36 = ((v19 && v3) && v119 != a4) as u64;
          if !(((v19 && v3) && v119 != a4 && (a4 = (a4 as i64 + -1) as *mut u64, a4 != core::ptr::null_mut__))) {
            break;
          }
        }
        v4._8_8_ = v119 as u64;
        v4._0_8_ = v18;
        v152._8_8_ = v121 as u64;
        v152._0_8_ = v120 as u64;
        v153._0_16_ = v122._0_16_;
        v154._8_8_ = v124;
        v154._0_8_ = v123;
        v53 = (a4 as u64 & 0xffffff80) as *mut u64;
        v21 = a4 as u64 & 0x7f;
        v42 = v120;
        v47 = v121;
        a2 = v119;
        a3 = v119;
        if (v120 as u64 & 1 == 0 && (v119 != core::ptr::null_mut__)) {
          /* kuna: unstructured goto to label_1010bbca0 */ panic!("kuna: unstructured goto to label_1010bbca0");
        }
        if v53 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1010bb664 */ panic!("kuna: unstructured goto to label_1010bb664");
        }
        /* kuna: unstructured goto to label_1010bb640 */ panic!("kuna: unstructured goto to label_1010bb640");
      }
      loop {
        v36 = 1 << (a3 as u64 & 0x3f);
        v19 = a3 as u64 & 0x40 == 0;
        v20 = v36;
        if v19 {
          v20 = 0;
        }
        v21 = 0;
        if v19 {
          v21 = v36;
        }
        if a3 as u64 & 0xffffff80 != 0 {
          v21 = 0;
          v20 = 0;
        }
        v19 = v21 & v114 as u64 == 0;
        v3 = v20 & v115 as u64 == 0;
        v20 = (v113 != a3 && (v19 && v3)) as u64;
        if !((v113 != a3 && (v19 && v3) && (a3 = (a3 as i64 + -1) as *mut u64, a3 != core::ptr::null_mut__))) {
          break;
        }
      }
      v4._8_8_ = v113 as u64;
      v4._0_8_ = v17 as *mut u8;
      v152._8_8_ = v115 as u64;
      v152._0_8_ = v114 as u64;
      v154._8_8_ = v118;
      v154._0_8_ = v117;
      v153._0_16_ = v116._0_16_;
      a1 = (a3 as u64 & 0x7f) as *mut u64;
      v36 = -1 << (a3 as u64 & 0x3f);
      v19 = a3 as u64 & 0x40 == 0;
      v35 = v36;
      if v19 {
        v35 = v36 | 0x7fffffffffffffff >> (!(a3 as u32) as u64 & 0x3f);
      }
      v32 = 0;
      if v19 {
        v32 = v36;
      }
      v21 = a3 as u64 & 0xffffff80;
      v36 = 0xffffffffffffffff;
      if v21 == 0 {
        v36 = !v35;
      }
      v53 = 0xffffffffffffffff as *mut u64;
      if v21 == 0 {
        v53 = !v32 as *mut u64;
      }
      a2 = v29;
      if (v114 as u64 & 1 != 0 || (v113 == core::ptr::null_mut__)) {
        if v21 != 0 {
          /* kuna: unstructured goto to label_1010bb988 */ panic!("kuna: unstructured goto to label_1010bb988");
        }
// label_1010bb964:
        v35 = (v47 as u64) >> (a3 as u64 & 0x3f);
        if a3 as u64 & 0x40 == 0 {
          v35 = ((v47 as i64) << 1) << (!(a1 as u32) as u64 & 0x3f) | (v42 as u64) >> (a3 as u64 & 0x3f);
        }
        if v35 & 1 == 0 {
          /* kuna: unstructured goto to label_1010bb988 */ panic!("kuna: unstructured goto to label_1010bb988");
        }
      }
      else {
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,0);
        if v21 == 0 {
          /* kuna: unstructured goto to label_1010bb964 */ panic!("kuna: unstructured goto to label_1010bb964");
        }
// label_1010bb988:
        if a3 != v29 {
          /* kuna: unstructured goto to label_1010bbc40 */ panic!("kuna: unstructured goto to label_1010bbc40");
        }
      }
      v30 = v4._0_8_ as i64;
      if v29 < a3 {
        /* kuna: unstructured goto to label_1010bbc58 */ panic!("kuna: unstructured goto to label_1010bbc58");
      }
      loop {
        if (v29 == core::ptr::null_mut__ || (a3 == v29)) {
          break;
        }
        v30 = v4._0_8_ as i64;
        if 0xc0 <= *((v4._0_8_ as i64 + a3 as i64) as *mut u8) {
          break;
        }
// label_1010bbc58:
        loop {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,v29,0,a3,0x10957c640);
// label_1010bbc70:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a3);
          v33 = (a3 as i64 - v29 as i64) as *mut u64;
          v30 = v4._0_8_ as i64;
          a4 = v29;
          if v29 <= a3 {
            /* kuna: unstructured goto to label_1010bb774 */ panic!("kuna: unstructured goto to label_1010bb774");
          }
// label_1010bbc88:
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,a2,a4,a3,0x10957c640);
// label_1010bbca0:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,0);
          if v53 == core::ptr::null_mut__ {
// label_1010bb640:
            v35 = (v47 as u64) >> (v21 & 0x3f);
            if v21 & 0x40 == 0 {
              v35 = ((v47 as i64) << 1) << (!(v21 as u32) as u64 & 0x3f) | (v42 as u64) >> (v21 & 0x3f);
            }
            if v35 & 1 == 0 {
              /* kuna: unstructured goto to label_1010bb664 */ panic!("kuna: unstructured goto to label_1010bb664");
            }
// label_1010bb66c:
            v27 = v4._0_8_;
            v29 = a4;
            v33 = v53;
            if a2 < a4 {
              /* kuna: unstructured goto to label_1010bbc24 */ panic!("kuna: unstructured goto to label_1010bbc24");
            }
// label_1010bb678:
            v29 = a4;
            if (a2 != core::ptr::null_mut__ && (a4 != a2)) {
              v27 = v4._0_8_;
              v53 = v33;
              if *((v4._0_8_ as i64 + a4 as i64) as *mut u8) <= 0xbf {
                /* kuna: unstructured goto to label_1010bbc24 */ panic!("kuna: unstructured goto to label_1010bbc24");
              }
            }
            if ((0x80 - a1 as i64) as *mut u64) < a4 {
              /* kuna: unstructured goto to label_1010bbd74 */ panic!("kuna: unstructured goto to label_1010bbd74");
            }
            memcpy((v20 + a1 as i64) as *mut u8,v4._0_8_,a4 as u64);
            v53 = v121;
            v47 = v120;
            a2 = v119;
            v15 = a1 as i32 + a4 as i32;
            v4._8_8_ = v119 as u64;
            v4._0_8_ = v18;
            v152._8_8_ = v121 as u64;
            v152._0_8_ = v120 as u64;
            v154._8_8_ = v124;
            v154._0_8_ = v123;
            v153._0_16_ = v122._0_16_;
            v35 = -1 << (a3 as u64 & 0x3f);
            v19 = a3 as u64 & 0x40 == 0;
            v20 = v35;
            if v19 {
              v20 = v35 | 0x7fffffffffffffff >> (!(a3 as u32) as u64 & 0x3f);
            }
            v32 = 0;
            if v19 {
              v32 = v35;
            }
            v42 = (a3 as u64 & 0xffffff80) as *mut u64;
            a1 = 0xffffffffffffffff as *mut u64;
            if v42 == core::ptr::null_mut__ {
              a1 = !v20 as *mut u64;
            }
            v20 = 0xffffffffffffffff;
            if v42 == core::ptr::null_mut__ {
              v20 = !v32;
            }
            v32 = 1 << (v21 & 0x3f);
            v19 = v21 & 0x40 == 0;
            v35 = v32;
            if v19 {
              v35 = 0;
            }
            v2 = 0;
            if v19 {
              v2 = v32;
            }
            if v33 != core::ptr::null_mut__ {
              v2 = 0;
              v35 = 0;
            }
            if (v120 as u64 & v2 != 0 || v121 as u64 & v35 != 0 || (a4 == v119)) {
              if v42 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1010bb760 */ panic!("kuna: unstructured goto to label_1010bb760");
              }
// label_1010bb73c:
              v35 = (v53 as u64) >> (a3 as u64 & 0x3f);
              if a3 as u64 & 0x40 == 0 {
                v35 = ((v53 as i64) << 1) << (!(a3 as u32 & 0x7f) as u64 & 0x3f) | (v47 as u64) >> (a3 as u64 & 0x3f);
              }
              if v35 & 1 == 0 {
                /* kuna: unstructured goto to label_1010bb760 */ panic!("kuna: unstructured goto to label_1010bb760");
              }
            }
            else {
              __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a4);
              if v42 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1010bb73c */ panic!("kuna: unstructured goto to label_1010bb73c");
              }
// label_1010bb760:
              if a3 != a2 {
                /* kuna: unstructured goto to label_1010bbc70 */ panic!("kuna: unstructured goto to label_1010bbc70");
              }
            }
            v33 = (a3 as i64 - a4 as i64) as *mut u64;
            v30 = v4._0_8_ as i64;
            if a4 <= a3 {
// label_1010bb774:
              v30 = v4._0_8_ as i64;
              a4 = v29;
              if a3 <= a2 {
                if (v29 == a2 || (((v36 as i32 != 0 || (0xc0 <= *((v4._0_8_ as i64 + v29 as i64) as *mut u8))) && ((a3 == a2 || (0xc0 <= *((v4._0_8_ as i64 + a3 as i64) as *mut u8))))))) {
                  v48 = !(v21 as u32);
                  v19 = v21 & 0x40 == 0;
                  v36 = (v153._8_8_ & a1 as u64) >> (v21 & 0x3f);
                  v128 = v36;
                  if v19 {
                    v128 = ((v153._8_8_ & a1 as u64) << 1) << (v48 as u64 & 0x3f) | (v153._0_8_ & v20) >> (v21 & 0x3f);
                  }
                  v129 = 0;
                  if v19 {
                    v129 = v36;
                  }
                  v42 = ((v53 as u64 & a1 as u64) >> (v21 & 0x3f)) as *mut u64;
                  v126 = v42;
                  if v19 {
                    v126 = (((v53 as u64 & a1 as u64) << 1) << (v48 as u64 & 0x3f) | (v47 as u64 & v20) >> (v21 & 0x3f)) as *mut u64;
                  }
                  v127 = core::ptr::null_mut__;
                  if v19 {
                    v127 = v42;
                  }
                  v36 = (v154._8_8_ & a1 as u64) >> (v21 & 0x3f);
                  v130 = v36;
                  if v19 {
                    v130 = ((v154._8_8_ & a1 as u64) << 1) << (v48 as u64 & 0x3f) | (v154._0_8_ & v20) >> (v21 & 0x3f);
                  }
                  v131 = 0;
                  if v19 {
                    v131 = v36;
                  }
                  v12 = (v4._0_8_ as i64 + v29 as i64) as *mut u8;
                  v125 = v33;
                  __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v13,&mut v12);
                  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v4,v7);
                  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v7,v4,1);
                  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v7);
                  v159 = v108;
                  v160 = v109;
                  v161 = v110;
                  v162 = v111;
                  v163 = v112;
                  v153._8_8_ = v101;
                  v153._0_8_ = v100;
                  v154._8_8_ = v103;
                  v154._0_8_ = v102;
                  v155 = v104;
                  v156 = v105;
                  v157 = v106;
                  v158 = v107;
                  v4._4_4_ = v16;
                  v4._0_4_ = v15;
                  v4._8_8_ = v97;
                  v152._8_8_ = v99;
                  v152._0_8_ = v98;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v4,1);
                  v24 = v13;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v24,1); // return-dupe
                  return;
                }
              }
            }
            /* kuna: unstructured goto to label_1010bbc88 */ panic!("kuna: unstructured goto to label_1010bbc88");
          }
// label_1010bb664:
          if a4 == a2 {
            /* kuna: unstructured goto to label_1010bb66c */ panic!("kuna: unstructured goto to label_1010bb66c");
          }
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a4);
          v27 = v4._0_8_;
          v29 = a4;
          v33 = v53;
          if a4 <= a2 {
            /* kuna: unstructured goto to label_1010bb678 */ panic!("kuna: unstructured goto to label_1010bb678");
          }
// label_1010bbc24:
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v27,a2,0,v29,0x10957c640);
// label_1010bbc40:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a3);
          v30 = v4._0_8_ as i64;
          if !(v29 < a3) {
            break;
          }
        }
      }
      v141._8_8_ = v47 as u64 & v36;
      v141._0_8_ = v42 as u64 & v53 as u64;
      v142._8_8_ = v153._8_8_ & v36;
      v142._0_8_ = v153._0_8_ & v53 as u64;
      v143._8_8_ = v154._8_8_ & v36;
      v143._0_8_ = v154._0_8_ & v53 as u64;
      v13._8_8_ = a3 as u64;
      v13._0_8_ = v4._0_8_;
      __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(&mut v12,v13);
      v4._8_8_ = v113 as u64;
      v4._0_8_ = v17 as *mut u8;
      v152._8_8_ = v115 as u64;
      v152._0_8_ = v114 as u64;
      v153._0_16_ = v116._0_16_;
      v154._8_8_ = v118;
      v154._0_8_ = v117;
      if a3 != 0x80 as *mut u64 {
        v35 = 1 << (a1 as u64 & 0x3f);
        v19 = a1 as u64 & 0x40 == 0;
        v36 = v35;
        if v19 {
          v36 = 0;
        }
        v32 = 0;
        if v19 {
          v32 = v35;
        }
        if v21 != 0 {
          v32 = 0;
          v36 = 0;
        }
        if (v114 as u64 & v32 == 0 && v115 as u64 & v36 == 0 && (v49 = v115, a3 != v113)) {
          /* kuna: unstructured goto to label_1010bbd10 */ panic!("kuna: unstructured goto to label_1010bbd10");
        }
        loop {
          if a2 as u64 & 0xffffff80 != 0 { // branch-flip
// label_1010bba94:
            if a2 == v113 {
              /* kuna: unstructured goto to label_1010bba9c */ panic!("kuna: unstructured goto to label_1010bba9c");
            }
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a2);
          }
          else {
            v36 = (v115 as u64) >> (a2 as u64 & 0x3f);
            if a2 as u64 & 0x40 == 0 {
              v36 = ((v115 as i64) << 1) << (!(a2 as u32 & 0x7f) as u64 & 0x3f) | (v114 as u64) >> (a2 as u64 & 0x3f);
            }
            if v36 & 1 == 0 {
              /* kuna: unstructured goto to label_1010bba94 */ panic!("kuna: unstructured goto to label_1010bba94");
            }
// label_1010bba9c:
          }
          v49 = (a2 as i64 - a3 as i64) as *mut u64;
          if ((a3 <= a2 && (a2 <= v113)) && ((a3 == v113 || (((v20 as i32 != 0 || (0xc0 <= *((v4._0_8_ as i64 + a3 as i64) as *mut u8))) && ((a2 == v113 || (0xc0 <= *((v4._0_8_ as i64 + a2 as i64) as *mut u8))))))))) {
            /* kuna: unstructured goto to label_1010bbadc */ panic!("kuna: unstructured goto to label_1010bbadc");
          }
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v4._0_8_,v113,a3,a2,0x10957c640);
// label_1010bbd10:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v4,a3);
          v115 = v49;
        }
      }
      v49 = core::ptr::null_mut__;
      v24 = 0x1 as *mut u8;
// label_1010bbae8:
      a3 = &mut v13[4] as *mut u64;
      memcpy(a3,v24,v49 as u64);
      v4._0_8_ = v18;
      a4 = v119;
      if ((0x80 - v49 as i64) as *mut u64) < v119 {
// label_1010bbd74:
        loop {
          v4._8_8_ = a4 as u64;
// label_1010bbd28:
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107814b58,0x2b,v4,0x109567f40,0x10957bef0);
// label_1010bbd4c:
          v4._8_8_ = a2 as u64;
          v4._0_8_ = a3 as *mut u8;
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107814b58,0x2b,v4,0x109567f40,0x10957bf08);
          v4._0_8_ = v28;
        }
      }
      memcpy((a3 as i64 + v49 as i64) as *mut u8,v18,v119 as u64);
      v13._0_4_ = v119 as i32 + v49 as i32;
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v4,v7);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v7,v4,1);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v7);
      v159 = v136;
      v160 = v137;
      v161 = v138;
      v162 = v139;
      v163 = v140;
      v155 = v132;
      v156 = v133;
      v157 = v134;
      v158 = v135;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v4,1);
      v159 = v147;
      v160 = v148;
      v161 = v149;
      v162 = v150;
      v163 = v151;
      v153._0_16_ = v142._0_16_;
      v154._0_16_ = v143._0_16_;
      v157 = v145;
      v158 = v146;
      v155 = v144._0_8_;
      v156 = v144._8_8_;
      v152._0_16_ = v141._0_16_;
      v4._0_8_ = v13._0_8_;
      v4._8_8_ = v13._8_8_;
      /* kuna: unstructured goto to label_1010bb558 */ panic!("kuna: unstructured goto to label_1010bb558");
    }
    memcpy((&mut v16 as i64 + a1 as i64) as *mut u8,(v30 + 0x730) as *mut (),v48 as u64);
    v15 = v48 + a1 as i32;
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v4,v7);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v7,v4,1);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v7);
  }
// label_1010bb534:
  v159 = v108;
  v160 = v109;
  v161 = v110;
  v162 = v111;
  v163 = v112;
  v153._8_8_ = v101;
  v153._0_8_ = v100;
  v154._8_8_ = v103;
  v154._0_8_ = v102;
  v155 = v104;
  v156 = v105;
  v157 = v106;
  v158 = v107;
  v152._8_8_ = v99;
  v152._0_8_ = v98;
  v4._0_8_ = CONCAT44(v16,v15) as *mut u8;
  v4._8_8_ = v97;
// label_1010bb558:
  v24 = v4;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v24,1);
  return;
}
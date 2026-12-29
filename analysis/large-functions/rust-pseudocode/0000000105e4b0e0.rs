// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105e4b0e0
// Symbol: __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader15encoded_batches
// Demangled: <deltadb::storage::delta_runs::RunReader>::encoded_batches

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader15encoded_batches(mut a0: *mut i64, mut a1: *mut u8, mut a2: *mut u8, mut a3: *mut u8) // return-dupe x4, ite-dedupe
{
  let mut v1: *mut u16; // tmp
  let mut v2: u64; // x25
  let mut v3: u64; // x24
  let mut v4: u64; // x26
  let mut v5: u8; // stack - 0x100 | stack - 0x1d8 | stack - 0x1e0 | stack - 0xb0 | w10 | w22
  let mut v6: [u8; 16]; // q0 | q1 | stack - 0x190 | stack - 0x1c3 | stack - 0x1c7 | stack - 0x1cb | stack - 0x1d7 | stack - 0x220 | stack - 0xb0 | stack - 0xc8 | x1:x0
  let mut v7: [u8; 16]; // q0 | stack - 0x128 | stack - 0x130 | x8 | x9
  let mut v8: [u8; 16]; // q0 | stack - 0xa3 | stack - 0xa7 | stack - 0xa8 | stack - 0xd0
  let mut v9: *mut (); // stack - 0x280 | x0 | x9
  let mut v10: u8; // stack - 0xf8
  let mut v11: u32; // stack - 0xf7
  let mut v12: u32; // stack - 0xf3
  let mut v13: [u8; 6]; // stack - 0xae
  let mut v14: [u8; 17]; // stack - 0x71
  let mut v15: *mut u8; // stack - 0x108 | stack - 0x118 | stack - 0x1d0 | x2 | x23 | x26 | x8 | x9
  let mut v16: u8; // stack - 0x100 | w10
  let mut v17: u8; // stack - 0x100 | stack - 0x1c0 | stack - 0x1d8 | stack - 0x1e0 | stack - 0xb0 | tmpzr | w11 | w13 | w22 | zr
  let mut v18: u8; // stack - 0x100 | stack - 0x1d8 | stack - 0x1e0 | stack - 0xb0 | w10 | w11 | w22 | w8
  let mut v19: *mut u8; // stack - 0xe8 | x8
  let mut v20: *mut u8; // stack - 0xd0 | x25 | x8
  let mut v21: u8; // stack - 0x190 | w9
  let mut v22: u8; // stack - 0x1d8 | stack - 0x1e0 | stack - 0xa8 | stack - 0xb0 | stack - 0xf8 | w22
  let mut v23: i64; // stack - 0x130 | x8
  let mut v24: bool; // tmpzr | w8 | zr
  let mut v25: i32; // stack - 0x1f0 | stack - 0x9f | stack - 0xef | w0 | w14 | w8 | w9
  let mut v26: *mut u8; // stack - 0x110 | stack - 0x120 | stack - 0x1c8 | stack - 0x1e0 | stack - 0x220 | stack - 0x98 | stack - 0xc8 | stack - 0xd8 | x0 | x1 | x12 | x19 | x22 | x25 | x28 | x3 | x8
  let mut v27: *mut *mut u8; // stack - 0x1f0 | stack - 0x200 | x0 | x19
  let mut v28: u64; // x0 | x11 | x14 | x21
  let mut v29: *mut (); // stack - 0x280 | x0 | x9
  let mut v30: *mut *mut u8; // x0 | x19
  let mut v31: *mut u8; // stack - 0x1b8 | stack - 0xc8 | stack - 0xe0 | x1 | x11 | x20 | x23 | x26 | x28 | x9
  let mut v32: *mut u8; // x1
  let mut v33: u8; // w8
  let mut v34: *mut i64; // x10 | x8
  let mut v35: *mut u8; // stack - 0x1b8 | stack - 0xd0 | x19 | x25 | x26 | x3 | x8 | x9
  let mut v36: *mut u8; // stack - 0xd0 | x25 | x26 | x8
  let mut v37: u64; // d0 | stack - 0x100 | stack - 0x160 | stack - 0x80 | x11 | x19 | x20 | x21 | x25 | x8
  let mut v38: *mut u8; // stack - 0x108 | stack - 0x118 | stack - 0x208 | stack - 0x220 | stack - 0x238 | stack - 0xb0 | stack - 0xc8 | stack - 0xd8 | x0 | x1 | x19 | x2 | x20 | x22 | x23 | x24 | x3 | x8 | x9
  let mut v39: i64; // x8
  let mut v40: *mut u8; // stack - 0xc8 | x28 | x9
  let mut v41: *mut u64; // x9
  let mut v42: *mut u64; // x9
  let mut v43: i64; // x9
  let mut v44: u32; // stack - 0x208 | w10 | w26
  let mut v45: *mut i64; // x10 | x8
  let mut v46: i64; // stack - 0x130 | stack - 0x1c8 | stack - 0xa8 | x0 | x1 | x10 | x2 | x21 | x25 | x8 | x9
  let mut v47: u8; // b0 | d0 | h0 | s0 | stack - 0xaf | w11
  let mut v48: i64; // d0 | stack - 0x128 | stack - 0x250 | x10 | x11 | x22 | x8 | x9
  let mut v49: u64; // x10 | x11
  let mut v50: u64; // x15
  let mut v51: u64; // x16
  let mut v52: i64; // q0 | stack - 0x178 | stack - 0x200 | stack - 0x248 | x17 | x8
  let mut v53: *mut u8; // stack - 0x120 | stack - 0x1e0 | stack - 0x98 | stack - 0xd8 | x19 | x22 | x8
  let mut v54: *mut [u8; 16]; // x10 | x19
  let mut v55: *mut u8; // stack - 0x200 | stack - 0x208 | stack - 0x230 | stack - 0x270 | stack - 0xa7 | stack - 0xc0 | stack - 0xd8 | x1 | x12 | x15 | x19 | x20 | x22 | x24 | x26 | x8 | x9
  let mut v56: *mut u64; // x19
  let mut v57: *mut u8; // stack - 0x118 | stack - 0x1b8 | stack - 0x1d8 | stack - 0x200 | stack - 0x208 | stack - 0x260 | stack - 0xa7 | stack - 0xc0 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x0 | x1 | x12 | x15 | x19 | x20 | x22 | x24 | x26 | x28 | x5 | x8 | x9
  let mut v58: *mut u8; // stack - 0x108 | stack - 0x1a8 | stack - 0x1c8 | stack - 0x200 | stack - 0x208 | stack - 0x278 | stack - 0xa7 | stack - 0xd0 | stack - 0xd8 | x0 | x1 | x12 | x15 | x20 | x21 | x25 | x26 | x28 | x5 | x8
  let mut v59: u64; // x20
  let mut v60: *mut u8; // stack - 0x108 | stack - 0x118 | stack - 0x1b8 | stack - 0x1d8 | stack - 0x200 | stack - 0x208 | stack - 0x238 | stack - 0x260 | stack - 0xa7 | stack - 0xb0 | stack - 0xc0 | stack - 0xd8 | x0 | x1 | x12 | x15 | x19 | x2 | x20 | x22 | x23 | x24 | x26 | x8 | x9
  let mut v61: *mut u8; // stack - 0x108 | stack - 0x1e0 | stack - 0x1f8 | stack - 0x208 | stack - 0xd8 | x1 | x10 | x19 | x20 | x22 | x24 | x26 | x28 | x8 | x9
  let mut v62: *mut u8; // stack - 0x108 | stack - 0x1f8 | stack - 0x208 | stack - 0xd0 | x25 | x26 | x8
  let mut v63: i64; // x27
  let mut v64: u64; // d0 | d1 | stack - 0x170 | stack - 0x180 | stack - 0x183 | stack - 0x1c8 | stack - 0x1d8 | stack - 0x210 | x0 | x8 | x9
  let mut v65: u8; // h1
  let mut v66: u8; // s1
  let mut v67: u8; // s1
  let mut v68: u8; // d1
  let mut v69: u8; // d1
  let mut v70: u8; // d1
  let mut v71: u8; // d1
  let mut v72: *mut (); // stack - 0x280 | x0 | x10 | x9
  let mut v73: *mut u8; // stack - 0x110 | stack - 0x1d0 | stack - 0x268 | x8 | x9
  let mut v74: u64; // stack - 0x210 | stack - 0x258 | x19 | x8 | x9
  let mut v75: *mut u8; // stack - 0x230 | x1 | x19 | x27 | x8
  let mut v76: *mut u8; // d0 | stack - 0x110 | stack - 0x220 | stack - 0xc8 | x25 | x3
  let mut v77: u64; // q0 | stack - 0x218
  let mut v78: u64; // stack - 0x170 | stack - 0x210 | stack - 0x258 | x1 | x8 | x9
  let mut v79: *mut u8; // stack - 0x208 | stack - 0xd8 | x1 | x10 | x19 | x22 | x24 | x25 | x8 | x9
  let mut v80: *mut *mut u8; // stack - 0x200 | x0 | x9
  let mut v81: *mut u8; // q1 | stack - 0x108 | stack - 0x1c8 | stack - 0x1f8 | stack - 0x98 | x10 | x24 | x26 | x8 | x9
  let mut v82: *mut *mut u8; // stack - 0x1f0 | x0 | x20 | x8
  let mut v83: *mut [u8; 16]; // stack - 0x1e8 | stack - 0xaf | x10 | x13 | x14 | x8 | x9
  let mut v84: [u8; 7]; // stack - 0x1df | stack - 0xff
  let mut v85: u32; // stack - 0x1d7 | stack - 0xa7 | stack - 0xf7
  let mut v86: u32; // stack - 0x1d3 | stack - 0xa3 | stack - 0xf3
  let mut v87: i32; // stack - 0x1cf | stack - 0x9f | stack - 0xef | w17
  let mut v88: u32; // stack - 0x1cb
  let mut v89: u32; // stack - 0x1c7
  let mut v90: [u8; 3]; // stack - 0x1c3
  let mut v91: *mut *mut u8; // stack - 0x1c0 | stack - 0x1e0 | x11
  let mut v92: *mut u8; // stack - 0x118 | stack - 0x1b8 | stack - 0x1d8 | stack - 0x260 | x26 | x8 | x9
  let mut v93: *mut u8; // stack - 0x118 | stack - 0x1b0 | stack - 0x1d0 | x9
  let mut v94: *mut u8; // stack - 0x110 | stack - 0x1a8 | stack - 0x1c8 | stack - 0x278 | x10 | x28 | x8
  let mut v95: *mut u8; // stack - 0x108 | stack - 0x1a0 | x8
  let mut v96: [u8; 7]; // stack - 0x18f
  let mut v97: u8; // stack - 0x188
  let mut v98: u32; // stack - 0x187
  let mut v99: u32; // stack - 0x183
  let mut v100: i32; // stack - 0x17f | w13
  let mut v101: [u8; 3]; // stack - 0x17b
  let mut v102: i64; // q0 | stack - 0x178 | stack - 0x200 | x8
  let mut v103: [u8; 16]; // q0 | q2 | stack - 0x170 | stack - 0x210 | stack - 0x90 | x19 | x21 | x8
  let mut v104: u64; // stack - 0x160 | stack - 0x80 | x19 | x8
  let mut v105: [u8; 16]; // q0 | stack - 0x150
  let mut v106: [u8; 16]; // q1 | stack - 0x140
  let mut v107: i64; // stack - 0x128 | x8 | x9
  let mut v108: *mut u8; // stack - 0x120 | x19 | x8
  let mut v109: *mut u8; // stack - 0x110 | stack - 0x1c8 | stack - 0x220 | stack - 0x268 | x0 | x10 | x19 | x25 | x9
  let mut v110: *mut u8; // stack - 0x108 | stack - 0x118 | x1 | x2 | x23 | x26 | x8
  let mut v111: [u8; 7]; // stack - 0xff
  let mut v112: u8; // stack - 0xf8
  let mut v113: u32; // stack - 0xf7
  let mut v114: u32; // stack - 0xf3
  let mut v115: i32; // stack - 0x1f0 | stack - 0x9f | stack - 0xef | w0 | w14 | w8 | w9
  let mut v116: *mut u8; // stack - 0xe0 | x0 | x20 | x8 | x9
  let mut v117: *mut u8; // stack - 0xd8 | x19 | x2 | x20 | x22 | x5 | x8
  let mut v118: *mut u8; // stack - 0x220 | stack - 0xc8 | x28 | x3
  let mut v119: *mut u8; // stack - 0xc0 | x20 | x4 | x9
  let mut v120: u8; // stack - 0xaf | w8
  let mut v121: [u8; 6]; // stack - 0xae
  let mut v122: u8; // stack - 0x1d8 | stack - 0xa8 | stack - 0xf8
  let mut v123: u32; // stack - 0x1d7 | stack - 0xa7 | stack - 0xf7
  let mut v124: u32; // stack - 0x1d3 | stack - 0xa3 | stack - 0xf3
  let mut v125: i32; // stack - 0x1cf | stack - 0x1f0 | stack - 0x9f | stack - 0xef | w14 | w4 | w8 | w9
  let mut v126: [u8; 3]; // stack - 0x1cb | stack - 0x9b
  let mut v127: *mut u8; // q1 | stack - 0x1c8 | stack - 0x1f8 | stack - 0x98 | x19 | x8 | x9
  let mut v128: [u8; 16]; // q0 | q2 | stack - 0x170 | stack - 0x90
  let mut v129: u64; // stack - 0x160 | stack - 0x80 | x19 | x8
  
  v57 = ((a3 as i64) << 5) as *mut u8;
  v75 = a2; // branch-flip
  v55 = v57;
  v38 = a3;
  if a3 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(a1);
    v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,8) as *mut u8;
    if v26 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105e4c718 */ panic!("kuna: unstructured goto to label_105e4c718");
    }
    memcpy(v26,a2,v57 as u64);
    v109 = v26;
    v84 = ((v14 as u64) >> 8) as [u8; 7];
    v17 = v14 as u8;
    v15 = a3;
    v110 = a3;
    if a3 != 0x1 as *mut u8 {
      /* kuna: unstructured goto to label_105e4c668 */ panic!("kuna: unstructured goto to label_105e4c668");
    }
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&mut v15);
  }
  else {
    v15 = core::ptr::null_mut__;
    v109 = 0x8 as *mut u8;
    v110 = core::ptr::null_mut__;
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&mut v15);
  }
// label_105e4b90c:
  if v110 != core::ptr::null_mut__ {
    a2 = &mut v16;
    v61 = core::ptr::null_mut__;
    v62 = v110;
    v46 = 0;
    v48 = v62 as i64 * 0x20 + v61 as i64 * -0x20;
    v26 = &mut v57[8];
// label_105e4b754:
    v76 = v109;
    a3 = 0x62 as *mut u8;
    v57 = &mut v109[v61 as i64 * 0x20];
    v37 = *(&mut v57[8] as *mut u64);
    v111 = (v37 >> 8) as [u8; 7];
    v16 = v37 as u8;
    v5 = v16;
    v113 = ((*(&mut v57[0x10] as *mut u64) as u64) >> 8) as u32;
    v11 = v113;
    v112 = *(&mut v57[0x10] as *mut u64) as u8;
    v10 = v112;
    v115 = ((*(&mut v57[0x15] as *mut u64) as u64) >> 0x20) as i32;
    v114 = *(&mut v57[0x15] as *mut u64) as u32;
    v12 = v114;
    v60 = CONCAT44(v114,v113) as *mut u8;
    v83 = CONCAT17(v112,v111) as *mut [u8; 16];
    v44 = v16 as u32;
    v79 = CONCAT44(v79._4_4_,v44) as *mut u8;
    if v37 & 1 != 0 { // branch-flip
      loop {
        v84 = ((*(v26 as *mut u64) as u64) >> 8) as [u8; 7];
        v17 = *(v26 as *mut u64) as u8;
        v85 = ((*(&mut v26[8] as *mut u64) as u64) >> 8) as u32;
        v22 = *(&mut v26[8] as *mut u64) as u8;
        v86 = *(&mut v26[0xd] as *mut u64) as u32;
        if (v17 == 0 || (CONCAT44(v86,v85) as *mut u8 != v60 || CONCAT17(v22,v84) as *mut [u8; 16] != v83)) {
          /* kuna: unstructured goto to label_105e4b848 */ panic!("kuna: unstructured goto to label_105e4b848");
        }
        v46 += 1;
        v26 = &mut v26[0x20];
        v48 -= 0x20;
        if !(v48 != 0) {
          break;
        }
      }
    }
    else {
      loop {
        v84 = ((*(v26 as *mut u64) as u64) >> 8) as [u8; 7];
        v17 = *(v26 as *mut u64) as u8;
        v85 = ((*(&mut v26[8] as *mut u64) as u64) >> 8) as u32;
        v22 = *(&mut v26[8] as *mut u64) as u8;
        v87 = ((*(&mut v26[0xd] as *mut u64) as u64) >> 0x20) as i32;
        v86 = *(&mut v26[0xd] as *mut u64) as u32;
        if (v17 != 0 || ((CONCAT17(v22,v84) != CONCAT17(v112,v111) || CONCAT44(v86,v85) != CONCAT44(v114,v113)) || v87 != v115)) {
          /* kuna: unstructured goto to label_105e4b848 */ panic!("kuna: unstructured goto to label_105e4b848");
        }
        v46 += 1;
        v26 = &mut v26[0x20];
        v48 -= 0x20;
        if !(v48 != 0) {
          break;
        }
      }
    }
    v81 = v62;
    /* kuna: unstructured goto to label_105e4b850 */ panic!("kuna: unstructured goto to label_105e4b850");
  }
  v58 = core::ptr::null_mut__;
  v27 = &mut v15;
  v57 = v15;
  /* kuna: unstructured goto to label_105e4b918 */ panic!("kuna: unstructured goto to label_105e4b918");
// label_105e4b848:
  v81 = &mut v61[v46];
// label_105e4b850:
  v58 = *(&mut a1[0x10] as *mut *mut u8);
  v26 = *(v57 as *mut *mut u8);
  v84 = ((v26 as u64) >> 8) as [u8; 7];
  v17 = v26 as u8;
  v64 = *(*(&mut v57[8] as *mut [u8; 16]) as *mut u64);
  v86._0_3_ = ((v64 as u64) >> 0x28) as [u8; 3];
  v85 = ((v64 as u64) >> 8) as u32;
  v22 = v64 as u8;
  v87 = ((*(&mut v57[0x10] as *mut u64) as u64) >> 8) as i32;
  v86._3_1_ = *(&mut v57[0x10] as *mut u64) as u8;
  v89 = ((*(&mut v57[0x15] as *mut u64) as u64) >> 0x20) as u32;
  v88 = *(&mut v57[0x15] as *mut u64) as u32;
  v6._0_16_ = *(&mut v57[8] as *mut [u8; 16]);
  v123 = SUB164(v6._0_16_,9);
  v122 = SUB161(v6._0_16_,8);
  v121 = SUB166(v6._0_16_,2);
  v120 = SUB161(v6._0_16_,1);
  v18 = SUB161(v6._0_16_,0);
  v125 = ((*(&mut v57[0x15] as *mut u64) as u64) >> 0x20) as i32;
  v124 = *(&mut v57[0x15] as *mut u64) as u32;
  if *(&mut v58[0x18] as *mut i64) != 0 {
    v28 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&mut v58[0x20],&mut v22);
    v25 = v115;
    v46 = 0;
    v48 = *(v58 as *mut i64);
    v49 = *(&mut v58[8] as *mut u64);
    v47 = (v28 >> 0x39) as u8;
    loop {
      v28 &= v49;
      v64 = *((v48 + v28) as *mut u64);
      v65 = ((v64 as u64) >> 8) as u8;
      v66 = ((v64 as u64) >> 0x10) as u8;
      v67 = ((v64 as u64) >> 0x18) as u8;
      v68 = ((v64 as u64) >> 0x20) as u8;
      v69 = ((v64 as u64) >> 0x28) as u8;
      v70 = ((v64 as u64) >> 0x30) as u8;
      v71 = ((v64 as u64) >> 0x38) as u8;
      v50 = CONCAT17(-(v71 == v47),CONCAT16(-(v70 == v47),CONCAT15(-(v69 == v47),CONCAT14(-(v68 == v47),CONCAT13(-(v67 == v47),CONCAT12(-(v66 == v47),CONCAT11(-(v65 == v47),-(v64 as u8 == v47)))))))) & 0x8080808080808080;
      if v50 != 0 {
        if v18 & 1 != 0 { // branch-flip
          loop {
            v51 = (v50 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v50 >> 7 & 0xff00ff00ff00ff) << 8;
            v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
            v51 = v28 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v49;
            v52 = v48 + v51 * -0x20;
            if (*((v52 + -0x20) as *mut u8) == v18 && (v27 = *((v52 + -0x1f) as *mut *mut *mut u8), CONCAT44(v124,v123) == *((v52 + -0x17) as *mut i64) && CONCAT17(v122,CONCAT61(v121,v120)) as *mut *mut u8 == v27)) {
              /* kuna: unstructured goto to label_105e4b25c */ panic!("kuna: unstructured goto to label_105e4b25c");
            }
            v50 = v50 - 1 & v50;
            if !(v50 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v51 = (v50 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v50 >> 7 & 0xff00ff00ff00ff) << 8;
            v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
            v51 = v28 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v49;
            v52 = v48 + v51 * -0x20;
            if (*((v52 + -0x20) as *mut u8) == v18 && (v27 = CONCAT17(v122,CONCAT61(v121,v120)) as *mut *mut u8, (v27 == *((v52 + -0x1f) as *mut *mut *mut u8) && CONCAT44(v124,v123) == *((v52 + -0x17) as *mut i64)) && v125 == *((v52 + -0xf) as *mut i32))) {
              /* kuna: unstructured goto to label_105e4b25c */ panic!("kuna: unstructured goto to label_105e4b25c");
            }
            v50 = v50 - 1 & v50;
            if !(v50 != 0) {
              break;
            }
          }
        }
      }
      v58 = v60;
      if NEON_umaxv(CONCAT17(-(v71 == 0xff),CONCAT16(-(v70 == 0xff),CONCAT15(-(v69 == 0xff),CONCAT14(-(v68 == 0xff),CONCAT13(-(v67 == 0xff),CONCAT12(-(v66 == 0xff),CONCAT11(-(v65 == 0xff),-(v64 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v46 += 8;
      v28 += v46;
    }
  }
  v60 = v58;
  if v62 <= v61 {
    /* kuna: unstructured goto to label_105e4c6f4 */ panic!("kuna: unstructured goto to label_105e4c6f4");
  }
  v27 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(a1,&mut v16,0,v26) as *mut *mut u8;
// label_105e4b8cc:
  v61 = v81;
  v62 = v110;
  if v110 <= v81 {
    /* kuna: unstructured goto to label_105e4b8dc */ panic!("kuna: unstructured goto to label_105e4b8dc");
  }
  /* kuna: unstructured goto to label_105e4b794 */ panic!("kuna: unstructured goto to label_105e4b794");
// label_105e4b25c:
  if v61 < v81 {
    v78 = *((v48 + v51 * -0x20 + -8) as *mut u64);
    v82 = CONCAT44(v82._4_4_,v115) as *mut *mut u8;
    loop {
      v62 = (v44 as u64) as *mut u8;
      a3 = 0x62 as *mut u8;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v27);
      v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x310,8) as *mut u8;
      if v57 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105e4c6e8 */ panic!("kuna: unstructured goto to label_105e4c6e8");
      }
      v19 = 0x62 as *mut u8;
      v116 = v57;
      v117 = core::ptr::null_mut__;
      if v61 < v81 {
        v57 = core::ptr::null_mut__;
        loop {
          loop {
            if (0x62 as *mut u8) <= v57 {
              /* kuna: unstructured goto to label_105e4b464 */ panic!("kuna: unstructured goto to label_105e4b464");
            }
            v58 = v110;
            v57 = v60;
            if v110 <= v61 {
              /* kuna: unstructured goto to label_105e4c6cc */ panic!("kuna: unstructured goto to label_105e4c6cc");
            }
            v26 = *(&mut v76[v61 as i64 * 0x20] as *mut *mut u8);
            v18 = v5;
            v124 = v12;
            v123 = v11;
            v122 = v10;
            v121 = (v37 >> 0x10) as [u8; 6];
            v13 = v121;
            v120 = (v37 >> 8) as u8;
            v47 = v120;
            v125 = v25;
            v127 = v26;
            v27 = __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEyE5rangeB18_INtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusiveB18_EEB1d_(&mut v17,&mut a1[0x60],&mut v18) as *mut *mut u8;
            v58 = v117;
            v46 = CONCAT35(v90,CONCAT41(v89,v88._3_1_));
            if CONCAT71(v84,v17) != 0 {
              break;
            }
            if v46 != 0 {
              /* kuna: unstructured goto to label_105e4b360 */ panic!("kuna: unstructured goto to label_105e4b360");
            }
// label_105e4b42c:
            if v117 == v19 {
              v27 = __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecdE8grow_oneCslBJGJYIEZkg_4tiff(&mut v19) as *mut *mut u8;
            }
            *(&mut v116[v58 as i64 * 8] as *mut *mut u8) = v26;
            v117 = &mut v58[1];
            v61 = &mut v61[1];
            v57 = v117;
            if v61 == v81 {
              /* kuna: unstructured goto to label_105e4b45c */ panic!("kuna: unstructured goto to label_105e4b45c");
            }
          }
          if CONCAT71(v84,v17) != v46 { // branch-flip
            if v46 == 0 {
              /* kuna: unstructured goto to label_105e4c010 */ panic!("kuna: unstructured goto to label_105e4c010");
            }
          }
          else if CONCAT35(v88 as [u8; 3],CONCAT41(v87,v86._3_1_)) as *mut u8 == v92 {
            /* kuna: unstructured goto to label_105e4b42c */ panic!("kuna: unstructured goto to label_105e4b42c");
          }
// label_105e4b360:
          if v92 != core::ptr::null_mut__ { // branch-flip
            v31 = v92;
            if v46 == 0 {
              /* kuna: unstructured goto to label_105e4c650 */ panic!("kuna: unstructured goto to label_105e4c650");
            }
          }
          else {
            v48 = v46;
            loop {
              v46 = *((v48 + 0x160) as *mut i64);
              if v46 == 0 {
                /* kuna: unstructured goto to label_105e4c650 */ panic!("kuna: unstructured goto to label_105e4c650");
              }
              v31 = (*((v48 + 0x1c0) as *mut u16) as u64) as *mut u8;
              v48 = v46;
              if !(v31 == core::ptr::null_mut__) {
                break;
              }
            }
          }
          v54 = (v46 + &mut v31[-1] as i64 * 0x20) as *mut [u8; 16];
          v6._0_16_ = *v54;
          v98 = SUB164(v6._0_16_,9);
          v97 = SUB161(v6._0_16_,8);
          v96 = SUB167(v6._0_16_,1);
          v21 = SUB161(v6._0_16_,0);
          v64 = *(&mut (*v54)[0xd] as *mut u64);
          v100 = ((v64 as u64) >> 0x20) as i32;
          v99 = v64 as u32;
          v125 = v25;
          v120 = v47;
          v121 = v13;
          v122 = v10;
          v123 = v11;
          v124 = v12;
          if v21 != v44 {
            /* kuna: unstructured goto to label_105e4b42c */ panic!("kuna: unstructured goto to label_105e4b42c");
          }
          if v37 & 1 == 0 {
            if (SUB168(v6._0_16_,1) == v83 && CONCAT44(v99,v98) as *mut u8 == v60) && v100 == v25 {
              /* kuna: unstructured goto to label_105e4b424 */ panic!("kuna: unstructured goto to label_105e4b424");
            }
            /* kuna: unstructured goto to label_105e4b42c */ panic!("kuna: unstructured goto to label_105e4b42c");
          }
          if CONCAT44(v99,v98) as *mut u8 != v60 || SUB168(v6._0_16_,1) != v83 {
            /* kuna: unstructured goto to label_105e4b42c */ panic!("kuna: unstructured goto to label_105e4b42c");
          }
// label_105e4b424:
          if *((v46 + &mut v31[-1] as i64 * 8 + 0x168) as *mut *mut u8) < v26 {
            /* kuna: unstructured goto to label_105e4b42c */ panic!("kuna: unstructured goto to label_105e4b42c");
          }
          v61 = &mut v61[1];
          v57 = v117;
          if !(v61 != v81) {
            break;
          }
        }
// label_105e4b45c:
        v61 = v81;
        if v57 == core::ptr::null_mut__ {
// label_105e4b740:
          if v19 != core::ptr::null_mut__ {
            v46 = (v19 as i64) << 3;
            v57 = v116;
            v27 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v46,8) as *mut *mut u8; // crossjump-dupe
          }
          /* kuna: unstructured goto to label_105e4b298 */ panic!("kuna: unstructured goto to label_105e4b298");
        }
// label_105e4b464:
        v27 = __RNvNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17predecessor_pages(&mut v17,*(a1 as *mut i64),*(&mut a1[8] as *mut i64),*((*(&mut a1[0x10] as *mut i64) + 0x60) as *mut u64),v78,v116,v57) as *mut *mut u8;
        v58 = CONCAT35(v86 as [u8; 3],CONCAT41(v85,v22)) as *mut u8;
        if CONCAT71(v84,v17) != 1 {
          v6._5_4_ = v88;
          v6._0_5_ = CONCAT41(v87,v86._3_1_);
          v6._9_4_ = v89;
          v6._13_3_ = v90;
          v119 = SUB168(v6._0_16_,8);
          v118 = CONCAT35(v88 as [u8; 3],CONCAT41(v87,v86._3_1_)) as *mut u8;
          v20 = v58;
          if v117 != core::ptr::null_mut__ {
            v62 = &mut v116[v117 as i64 * 8];
            v31 = v116;
            loop {
              loop {
                v57 = &mut v31[8];
                v26 = *(v31 as *mut *mut u8);
                if (v26 as i64) < 0 {
                  v64 = 2;
                  /* kuna: unstructured goto to label_105e4b92c */ panic!("kuna: unstructured goto to label_105e4b92c");
                }
                __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapxINtNtBc_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEE5rangexINtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusivexEEB1v_(&mut v17,&mut v20,v26);
                v34 = CONCAT35(v90,CONCAT41(v89,v88._3_1_)) as *mut i64;
                v31 = v57;
                if CONCAT71(v84,v17) as *mut i64 != core::ptr::null_mut__ {
                  break;
                }
                if v34 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105e4b50c */ panic!("kuna: unstructured goto to label_105e4b50c");
                }
// label_105e4b4b4:
                __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(a1,&mut v16,0,v26);
                if v57 == v62 {
                  /* kuna: unstructured goto to label_105e4b58c */ panic!("kuna: unstructured goto to label_105e4b58c");
                }
              }
              if CONCAT71(v84,v17) as *mut i64 != v34 { // branch-flip
                if v34 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105e4c010 */ panic!("kuna: unstructured goto to label_105e4c010");
                }
              }
              else if CONCAT35(v88 as [u8; 3],CONCAT41(v87,v86._3_1_)) as *mut u8 == v92 {
                /* kuna: unstructured goto to label_105e4b4b4 */ panic!("kuna: unstructured goto to label_105e4b4b4");
              }
// label_105e4b50c:
              if v92 != core::ptr::null_mut__ { // branch-flip
                v35 = v92;
                if v34 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105e4c650 */ panic!("kuna: unstructured goto to label_105e4c650");
                }
              }
              else {
                v45 = v34;
                loop {
                  v34 = *v45 as *mut i64;
                  if v34 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105e4c650 */ panic!("kuna: unstructured goto to label_105e4c650");
                  }
                  v35 = (*(&mut v45[0x2d] as *mut u16) as u64) as *mut u8;
                  v45 = v34;
                  if !(v35 == core::ptr::null_mut__) {
                    break;
                  }
                }
              }
              if &mut v34[v35 as i64] == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105e4b4b4 */ panic!("kuna: unstructured goto to label_105e4b4b4");
              }
              v46 = v34[v35 as i64];
              if v46 <= -1 {
                /* kuna: unstructured goto to label_105e4b920 */ panic!("kuna: unstructured goto to label_105e4b920");
              }
              if v34[v35 as i64 * 3 + 0xb] == 0 {
                /* kuna: unstructured goto to label_105e4c5f8 */ panic!("kuna: unstructured goto to label_105e4c5f8");
              }
              v35 = *((v34[v35 as i64 * 3 + 10] + v34[v35 as i64 * 3 + 0xb] * 0x58 + -0x28) as *mut *mut u8);
              if v35 <= v26 {
                v35 = v26;
              }
              __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(a1,&mut v16,v46,v35);
              if !(v57 != v62) {
                break;
              }
            }
          }
// label_105e4b58c:
          v24 = v58 != core::ptr::null_mut__;
          if (v58 != core::ptr::null_mut__ && (v119 != core::ptr::null_mut__)) {
            v62 = core::ptr::null_mut__;
            v57 = v119;
            v31 = v118;
            loop {
              if !v24 {
                /* kuna: unstructured goto to label_105e4c6dc */ panic!("kuna: unstructured goto to label_105e4c6dc");
              }
              v35 = v58; // branch-flip
              if v62 != core::ptr::null_mut__ {
                v35 = v62;
                v36 = v62;
                v40 = v31;
                if ((*(&mut v62[0x16a] as *mut u16) as u64) as *mut u8) <= v31 {
// label_105e4b600:
                  loop {
                    v36 = *(v35 as *mut *mut u8);
                    if v36 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105e4c65c */ panic!("kuna: unstructured goto to label_105e4c65c");
                    }
                    v58 = &mut v58[1];
                    v1 = &mut v35[0x168] as *mut u16;
                    v40 = (*v1 as u64) as *mut u8;
                    v35 = v36;
                    if !(*(&mut v36[0x16a] as *mut u16) <= *v1) {
                      break;
                    }
                  }
                }
              }
              else {
                while v31 != core::ptr::null_mut__ {
                  v31 = &mut v31[-1];
                  v35 = *(&mut v35[0x170] as *mut *mut u8);
                }
                v58 = core::ptr::null_mut__;
                v40 = core::ptr::null_mut__;
                v36 = v35;
                if *(&mut v35[0x16a] as *mut i16) == 0 {
                  /* kuna: unstructured goto to label_105e4b600 */ panic!("kuna: unstructured goto to label_105e4b600");
                }
              }
              if v58 != core::ptr::null_mut__ { // branch-flip
                v31 = &mut v36[&mut v40[0x2f] as i64 * 8];
                loop {
                  v62 = *(v31 as *mut *mut u8);
                  v31 = &mut v62[0x170];
                  v58 = &mut v58[-1];
                  if !(v58 != core::ptr::null_mut__) {
                    break;
                  }
                }
                v31 = core::ptr::null_mut__;
                v46 = *(&mut v36[&mut v40[1] as i64 * 8] as *mut i64);
              }
              else {
                v31 = &mut v40[1];
                v46 = *(&mut v36[&mut v40[1] as i64 * 8] as *mut i64);
                v62 = v36;
              }
              if v46 < 0 {
                /* kuna: unstructured goto to label_105e4b920 */ panic!("kuna: unstructured goto to label_105e4b920");
              }
              v85 = v113;
              v22 = v112;
              v84 = v111;
              v17 = v16;
              v87 = v115;
              v86 = v114;
              v90 = ((v46 as u64) >> 0x28) as [u8; 3];
              v89 = ((v46 as u64) >> 8) as u32;
              v88._3_1_ = v46 as u8;
              __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBL_(&mut v18,&mut v36[(v40 as i64 * 3 + 0xc) * 8]);
              __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtBb_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEE6insertB1c_(&mut v21,&mut a1[0x48],&mut v17,&mut v18);
              v46 = CONCAT71(v96,v21);
              if v46 != -1 {
                v26 = CONCAT35(v99 as [u8; 3],CONCAT41(v98,v97)) as *mut u8;
                v48 = CONCAT35(v101,CONCAT41(v100,v99._3_1_));
                if v48 != 0 {
                  v58 = &mut v26[0x20];
                  loop {
                    if *(&mut v58[-0x20] as *mut i64) != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v58[-0x18] as *mut i64),*(&mut v58[-0x20] as *mut i64) << 4,8);
                    }
                    v52 = *(&mut v58[-8] as *mut i64);
                    if v52 != -1 && v52 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v58 as *mut i64),v52 << 4,8);
                    }
                    v58 = &mut v58[0x58];
                    v48 -= 1;
                    if !(v48 != 0) {
                      break;
                    }
                  }
                }
                a3 = a1;
                if v46 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v46 * 0x58,8);
                }
              }
              v58 = core::ptr::null_mut__;
              v24 = 1;
              v57 = &mut v57[-1];
              if !(v57 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          v27 = __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&mut v20) as *mut *mut u8;
          /* kuna: unstructured goto to label_105e4b740 */ panic!("kuna: unstructured goto to label_105e4b740");
        }
        /* kuna: unstructured goto to label_105e4b948 */ panic!("kuna: unstructured goto to label_105e4b948");
      }
      v46 = 0x310;
      v27 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v46,8) as *mut *mut u8;
// label_105e4b298:
      if !(v61 < v81) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_105e4b8cc */ panic!("kuna: unstructured goto to label_105e4b8cc");
// label_105e4b920:
  v64 = 3;
// label_105e4b92c:
  v58 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error15TryFromIntErrorE4fromCs3D23YHuNlAj_7deltadb(v64) as *mut u8;
  v27 = __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&mut v20) as *mut *mut u8;
// label_105e4b948:
  v57 = v15;
  if v19 != core::ptr::null_mut__ {
    v27 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,(v19 as i64) << 3,8) as *mut *mut u8;
    v57 = v15;
  }
  /* kuna: unstructured goto to label_105e4b918 */ panic!("kuna: unstructured goto to label_105e4b918");
// label_105e4b8dc:
  v58 = core::ptr::null_mut__;
  v57 = v15;
// label_105e4b918:
  if v57 != core::ptr::null_mut__ {
    v27 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,(v15 as i64) << 5,8) as *mut *mut u8;
  }
  if v58 != core::ptr::null_mut__ {
    *a0 = -1;
    a0[1] = v58 as i64;
    return;
  }
  v15 = core::ptr::null_mut__;
  v110 = core::ptr::null_mut__;
  if v38 != core::ptr::null_mut__ {
    v46 = 0;
    v55 = &mut v75[v55 as i64];
    v83 = (&mut v18 as u64 | 1) as *mut [u8; 16];
    v82 = 0x8 as *mut *mut u8;
// label_105e4c0ac:
    v57 = &mut v17;
    v5 = v75[8];
    if v5 != 2 {
      v61 = *(v75 as *mut *mut u8);
      v6._0_16_ = *(&mut v75[9] as *mut [u8; 16]);
      v87 = SUB164(v6._0_16_,8);
      v86 = SUB164(v6._0_16_,4);
      v85 = SUB164(v6._0_16_,0);
      v64 = *(&mut v75[0x18] as *mut u64);
      v90 = ((v64 as u64) >> 0x28) as [u8; 3];
      v89 = ((v64 as u64) >> 8) as u32;
      v88._0_3_ = SUB163(v6._0_16_,0xc);
      v88._3_1_ = v64 as u8;
      v84 = ((v61 as u64) >> 8) as [u8; 7];
      v17 = v61 as u8;
      v22 = v5;
      v6._0_16_ = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader11batch_entry(a1,&mut v17);
      v26 = SUB168(v6._0_16_,8);
      v27 = SUB168(v6._0_16_,0);
      if v27 as u64 & 1 == 0 {
        if v26 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105e4c09c */ panic!("kuna: unstructured goto to label_105e4c09c");
        }
        v62 = *(&mut v26[0x10] as *mut *mut u8);
        a2 = (v62 as i64 * 0x10) as *mut u8;
        if (v62 as u64) >> 0x3c == 0 && a2 <= (0x7ffffffffffffff8 as *mut u8) {
          v60 = *(&mut v26[0x30] as *mut *mut u8);
          v48 = *(&mut v26[0x48] as *mut i64);
          v52 = *(&mut v26[0x50] as *mut i64);
          v6._0_16_ = *(&mut v26[0x38] as *mut [u8; 16]);
          v81 = *(&mut v26[0x40] as *mut *mut u8);
          v57 = *(&mut v26[8] as *mut *mut u8);
          if a2 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v27);
            v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,8) as *mut *mut u8;
            v58 = v62;
            v80 = v27;
            if v27 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105e4c404 */ panic!("kuna: unstructured goto to label_105e4c404");
            }
          }
          else {
            v79 = core::ptr::null_mut__;
            v80 = 0x8 as *mut *mut u8;
            v58 = v79;
          }
          v79 = v58;
          if v62 != core::ptr::null_mut__ {
            v27 = memcpy(v80,v57,a2 as u64);
          }
          if *(&mut v26[0x18] as *mut i64) != -1 { // branch-flip
            v27 = core::ptr::null_mut__;
            v78 = *(&mut v26[0x28] as *mut u64);
            a2 = (v78 * 0x10) as *mut u8;
            v57 = &mut v17;
            if (v78 >> 0x3c != 0 || ((0x7ffffffffffffff8 as *mut u8) < a2)) {
              /* kuna: unstructured goto to label_105e4c408 */ panic!("kuna: unstructured goto to label_105e4c408");
            }
            v26 = *(&mut v26[0x20] as *mut *mut u8);
            if a2 != core::ptr::null_mut__ { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
              v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,8) as *mut ();
              v27 = 0x8 as *mut *mut u8;
              if v29 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105e4c408 */ panic!("kuna: unstructured goto to label_105e4c408");
              }
              v72 = v29;
              v74 = v78;
              v9 = v29;
            }
            else {
              v74 = 0;
              v29 = 0x8 as *mut ();
              v72 = 0x8 as *mut ();
              v9 = v72;
            }
            if v78 != 0 { // branch-flip
              v27 = memcpy(v29,v26,a2 as u64);
              v57 = v15;
              v73 = v109;
              v72 = v9;
            }
            else {
              v78 = 0;
              v57 = v15;
              v73 = v109;
            }
          }
          else {
            v74 = 0xffffffffffffffff;
            v57 = v15;
            v73 = v109;
          }
          v15 = v57;
          v109 = v73;
          if v60 != v61 {
            if v79 != core::ptr::null_mut__ {
              v27 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,(v79 as i64) << 4,8) as *mut *mut u8;
            }
            if v74 - 1 <= 0xfffffffffffffffd {
              v27 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v74 << 4,8) as *mut *mut u8;
            }
            /* kuna: unstructured goto to label_105e4c09c */ panic!("kuna: unstructured goto to label_105e4c09c");
          }
          *v83 = *(&mut v75[9] as *mut [u8; 16]);
          *(v83[1] as *mut u32) = *(&mut v75[0x19] as *mut u32);
          v18 = v5;
          v127 = v81;
          if v57 != core::ptr::null_mut__ {
            v37 = 0x10;
            if v5 & 1 == 0 {
              v37 = 0x14;
            }
            loop {
              v58 = (*(&mut v57[0x272] as *mut u16) as u64) as *mut u8;
              v63 = (v58 as i64) << 5;
              v26 = 0xffffffffffffffff as *mut u8;
              v60 = v57;
              loop {
                if v63 == 0 {
                  /* kuna: unstructured goto to label_105e4c328 */ panic!("kuna: unstructured goto to label_105e4c328");
                }
                v31 = &mut v60[0x20];
                v33 = v5 - *v60;
                if v33 == b'\0' {
                  v25 = memcmp(v83,&mut v60[1],v37);
                  v33 = 0 < v25;
                  if v25 <= -1 {
                    v33 = 0xff;
                  }
                  if (v25 == 0 && (v33 = *(&mut v60[0x18] as *mut *mut u8) < v81, v81 < *(&mut v60[0x18] as *mut *mut u8))) {
                    v33 = 0xff;
                  }
                }
                v26 = &mut v26[1];
                v63 -= 0x20;
                v60 = v31;
                if !(v33 == 0x1) {
                  break;
                }
              }
              v58 = v26;
              if v33 == b'\0' {
                v86._0_3_ = ((v57 as u64) >> 0x28) as [u8; 3];
                v85 = ((v57 as u64) >> 8) as u32;
                v22 = v57 as u8;
                v88._0_3_ = ((v73 as u64) >> 0x28) as [u8; 3];
                v87 = ((v73 as u64) >> 8) as i32;
                v86._3_1_ = SUB81(v73,0);
                v90 = ((v26 as u64) >> 0x28) as [u8; 3];
                v89 = ((v26 as u64) >> 8) as u32;
                v88._3_1_ = SUB81(v26,0);
                v17 = 2;
                /* kuna: unstructured goto to label_105e4c370 */ panic!("kuna: unstructured goto to label_105e4c370");
              }
// label_105e4c328:
              if v73 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105e4c3e0 */ panic!("kuna: unstructured goto to label_105e4c3e0");
              }
              v57 = *(&mut v57[&mut v58[0x4f] as i64 * 8] as *mut *mut u8);
              v73 = &mut v73[-1];
            }
          }
          v84 = (CONCAT62(v121,CONCAT11(v120,v5)) >> 8) as [u8; 7];
          v90 = ((v81 as u64) >> 0x28) as [u8; 3];
          v89 = ((v81 as u64) >> 8) as u32;
          v88._3_1_ = SUB81(v81,0);
          v88 = CONCAT13(v88._3_1_,v126);
          v92 = core::ptr::null_mut__;
          v17 = v5;
          v22 = v122;
          v85 = v123;
          v86 = v124;
          v87 = v125;
          /* kuna: unstructured goto to label_105e4c388 */ panic!("kuna: unstructured goto to label_105e4c388");
        }
        v82 = core::ptr::null_mut__;
        v60 = v38;
// label_105e4c404:
        v27 = v82;
// label_105e4c408:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27,a2);
// label_105e4c410:
        *a0 = -1;
        a0[1] = CONCAT35(v124 as [u8; 3],CONCAT41(v123,v122));
        if v60 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,(v60 as i64) << 4,8);
        }
        if &mut v57[-1] <= (0xfffffffffffffffd as *mut u8) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,(v57 as i64) << 4,8);
        }
        if &mut (&mut v26[a2 as i64])[0x60] != v79 {
          v57 = &mut (&mut v26[a2 as i64])[0x80];
          v37 = &mut v79[(-(a2 as i64) - v26 as i64) + -0x60] as u64 / 0x60;
          loop {
            if *(&mut v57[-0x20] as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v57[-0x18] as *mut u64),*(&mut v57[-0x20] as *mut i64) << 4,8);
            }
            if 1 <= *(&mut v57[-8] as *mut i64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v57 as *mut u64),*(&mut v57[-8] as *mut i64) << 4,8);
            }
            v57 = &mut v57[0x60];
            v37 -= 1;
            if !(v37 != 0) {
              break;
            }
          }
        }
        if v78 == 0 {
          /* kuna: unstructured goto to label_105e4c4ec */ panic!("kuna: unstructured goto to label_105e4c4ec");
        }
        v57 = (v78 * 3) as *mut u8;
        /* kuna: unstructured goto to label_105e4c4e4 */ panic!("kuna: unstructured goto to label_105e4c4e4");
      }
      /* kuna: unstructured goto to label_105e4b984 */ panic!("kuna: unstructured goto to label_105e4b984");
    }
    /* kuna: unstructured goto to label_105e4c5cc */ panic!("kuna: unstructured goto to label_105e4c5cc");
  }
  v46 = 8;
// label_105e4b9d8:
  v121 = ((v38 as u64) >> 0x10) as [u8; 6];
  v120 = ((v38 as u64) >> 8) as u8;
  v18 = v38 as u8;
  v124._0_3_ = ((v46 as u64) >> 0x28) as [u8; 3];
  v123 = ((v46 as u64) >> 8) as u32;
  v122 = v46 as u8;
  v126 = 0;
  v125 = 0;
  v124 = (v124 as [u8; 3]) as u32;
  v84 = 0xffffffffffffff;
  v17 = 0xff;
  __RNvMs3_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs8Mbv00yxnRz_4core6option6OptionIBw_hEEE11extend_withCs3D23YHuNlAj_7deltadb(&mut v18,v38,&mut v17);
  v55 = CONCAT62(v121,CONCAT11(v120,v18)) as *mut u8;
  v83 = CONCAT35(v124 as [u8; 3],CONCAT41(v123,v122)) as *mut [u8; 16];
  v82 = CONCAT35(v126,CONCAT41(v125,v124._3_1_)) as *mut *mut u8;
  v17 = v15 != core::ptr::null_mut__;
  v95 = v110;
  if !(v17 as bool) {
    v95 = core::ptr::null_mut__;
  }
  v91 = (v17 as u64) as *mut *mut u8;
  v84 = 0;
  v85 = 0;
  v22 = 0;
  v88._0_3_ = ((v15 as u64) >> 0x28) as [u8; 3];
  v87 = ((v15 as u64) >> 8) as i32;
  v86._3_1_ = v15 as u8;
  v86 = (v86._3_1_ as u32) << 0x18;
  v90 = ((v109 as u64) >> 0x28) as [u8; 3];
  v89 = ((v109 as u64) >> 8) as u32;
  v88._3_1_ = SUB81(v109,0);
  v92 = core::ptr::null_mut__;
  v93 = v15;
  v94 = v109;
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtBb_3vec3VecNtNtB1b_7history17HistoryDeltaBatchEE10dying_nextB1b_(&mut v20,&mut v17);
  a2 = v75;
// label_105e4ba3c:
  if v20 == core::ptr::null_mut__ {
// label_105e4b984:
    __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtBb_3vec3VecTNtNtNtB1c_7storage11run_headers17StoredBatchHeaderjEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1c_(&mut v17);
    *a0 = v55 as i64;
    a0[1] = v83 as i64;
    a0[2] = v82 as i64;
    return;
  }
  v54 = &mut v20[v119 as i64 * 0x20] as *mut [u8; 16];
  v6._0_16_ = *v54;
  v64 = *(v54[1] as *mut u64);
  v52 = *(&mut v54[1][8] as *mut i64);
  v37 = *(&mut v20[(v119 as i64 * 3 + 0x2f) * 8] as *mut u64);
  v103._0_16_ = *(&mut v20[(v119 as i64 * 3 + 0x2d) * 8] as *mut [u8; 16]);
  v99._0_3_ = SUB163(v6._0_16_,0xd);
  v98 = SUB164(v6._0_16_,9);
  v97 = SUB161(v6._0_16_,8);
  v96 = SUB167(v6._0_16_,1);
  v21 = SUB161(v6._0_16_,0);
  v101 = ((v64 as u64) >> 0x28) as [u8; 3];
  v100 = ((v64 as u64) >> 8) as i32;
  v99._3_1_ = v64 as u8;
  v64 = v103._0_8_;
  v102 = v52;
  v104 = v37;
  v128._0_16_ = v103._0_16_;
  v129 = v37;
  if v103._0_8_ == 0xffffffffffffffff {
    /* kuna: unstructured goto to label_105e4b984 */ panic!("kuna: unstructured goto to label_105e4b984");
  }
  v78 = v103._0_8_;
  v26 = v103._8_8_ as *mut u8;
  v121 = ((v14 as u64) >> 0x10) as [u8; 6];
  v120 = ((v14 as u64) >> 8) as u8;
  v18 = v14 as u8;
  v75 = v55;
  if 2 <= v37 { // branch-flip
    if 0x15 <= v37 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortTNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderjENCINvMB6_SBT_20sort_unstable_by_keyTyyENCNvMs_NtBY_10delta_runsNtB2M_9RunReader15encoded_batchess_0E0EB10_(v103._8_8_,v37,&mut v18);
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderjENCINvMB8_SB1m_20sort_unstable_by_keyTyyENCNvMs_NtB1r_10delta_runsNtB3g_9RunReader15encoded_batchess_0E0EB1t_(v103._8_8_,v37,1,&mut v18);
    }
    v79 = &mut (v26 as u64)[v37 * 0x60] as *mut u8;
// label_105e4bad0:
    v117 = core::ptr::null_mut__;
    v116 = 0x8 as *mut u8;
    v19 = core::ptr::null_mut__;
    a2 = core::ptr::null_mut__;
    loop {
      v38 = &mut (v26 as u64)[a2 as i64] as *mut u8;
      v60 = *(v38 as *mut *mut u8);
      if v60 == 0xffffffffffffffff as *mut u8 {
        v38 = &mut v38[0x60];
        /* kuna: unstructured goto to label_105e4bbec */ panic!("kuna: unstructured goto to label_105e4bbec");
      }
      v46 = *(&mut v38[8] as *mut i64);
      v3 = *(&mut v38[0x10] as *mut u64);
      v57 = *(&mut v38[0x18] as *mut *mut u8);
      v81 = *(&mut v38[0x20] as *mut *mut u8);
      v2 = *(&mut v38[0x48] as *mut u64);
      v4 = *(&mut v38[0x50] as *mut u64);
      v59 = *(&mut v38[0x58] as *mut u64);
      v105._0_16_ = *(&mut v38[0x28] as *mut [u8; 16]);
      v106._0_16_ = *(&mut v38[0x38] as *mut [u8; 16]);
      __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader14range_readable(&mut v18,a1,&mut v21,v52,v2,v4);
      if v18 & 1 != 0 {
        /* kuna: unstructured goto to label_105e4c410 */ panic!("kuna: unstructured goto to label_105e4c410");
      }
      v38 = v117;
      if v120 & 1 != 0 { // branch-flip
        if v117 == v19 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v19);
        }
        v61 = &mut v116[v38 as i64 * 0x60];
        *(&mut v61[0x28] as *mut [u8; 16]) = v105._0_16_;
        *(v61 as *mut *mut u8) = v60;
        *(&mut v61[8] as *mut i64) = v46;
        *(&mut v61[0x10] as *mut u64) = v3;
        *(&mut v61[0x18] as *mut *mut u8) = v57;
        *(&mut v61[0x20] as *mut *mut u8) = v81;
        *(&mut v61[0x38] as *mut [u8; 16]) = v106._0_16_;
        *(&mut v61[0x48] as *mut u64) = v2;
        *(&mut v61[0x50] as *mut u64) = v4;
        *(&mut v61[0x58] as *mut u64) = v59;
        v117 = &mut v38[1];
      }
      else {
        if v60 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,(v60 as i64) << 4,8);
        }
        if &mut v57[-1] <= (0xfffffffffffffffd as *mut u8) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,(v57 as i64) << 4,8);
        }
      }
      a2 = &mut a2[0x60];
      if !(&mut (v26 as u64)[a2 as i64] as *mut u8 != v79) {
        break;
      }
    }
  }
  else {
    v19 = core::ptr::null_mut__;
    v116 = 0x8 as *mut u8;
    v79 = (v103._8_8_ + v37 * 0x60) as *mut u8;
    v117 = core::ptr::null_mut__;
    v38 = v103._8_8_ as *mut u8;
    if v37 != 0 {
      /* kuna: unstructured goto to label_105e4bad0 */ panic!("kuna: unstructured goto to label_105e4bad0");
    }
// label_105e4bbec:
    if v79 as i64 - v38 as i64 != 0 {
      v37 = (v79 as i64 - v38 as i64) as u64 / 0x60;
      v38 = &mut v38[0x20];
      loop {
        if *(&mut v38[-0x20] as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v38[-0x18] as *mut i64),*(&mut v38[-0x20] as *mut i64) << 4,8);
        }
        if 1 <= *(&mut v38[-8] as *mut i64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v38 as *mut i64),*(&mut v38[-8] as *mut i64) << 4,8);
        }
        v38 = &mut v38[0x60];
        v37 -= 1;
        if !(v37 != 0) {
          break;
        }
      }
    }
  }
  if v64 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v64 * 0x60,8);
  }
  if v117 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105e4bf5c */ panic!("kuna: unstructured goto to label_105e4bf5c");
  }
  if v52 < 0 {
// label_105e4c6a8:
    v46 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error15TryFromIntErrorE4fromCs3D23YHuNlAj_7deltadb(2);
    *a0 = -1;
    a0[1] = v46;
    /* kuna: unstructured goto to label_105e4c4ec */ panic!("kuna: unstructured goto to label_105e4c4ec");
  }
  v61 = core::ptr::null_mut__;
// label_105e4bc88:
  v26 = v117;
  a3 = 0x18 as *mut u8;
  v37 = *(&mut v116[(v61 as i64 * 0xc + 10) * 8] as *mut u64);
  v57 = v61;
  if (v117 <= &mut v61[1] || (v37 < *(&mut v116[(&mut v61[1] as i64 * 0xc + 9) * 8] as *mut u64))) {
    v79 = &mut v61[1];
  }
  else {
    v41 = &mut v116[(v61 as i64 * 0xc + 0x21) * 8] as *mut u64;
    v28 = v37;
    loop {
      v38 = v57;
      v37 = v41[-0xb];
      if v41[-0xb] <= v28 {
        v37 = v28;
      }
      if &mut v117[-2] == v38 {
        v57 = &mut v117[-1];
        v79 = v117;
        /* kuna: unstructured goto to label_105e4bcc0 */ panic!("kuna: unstructured goto to label_105e4bcc0");
      }
      v42 = &mut v41[0xc];
      v49 = *v41;
      v57 = &mut v38[1];
      v41 = v42;
      v28 = v37;
      if !(v49 <= v37) {
        break;
      }
    }
    v79 = &mut v38[2];
  }
// label_105e4bcc0:
  v62 = *(&mut v116[(v61 as i64 * 0xc + 9) * 8] as *mut *mut u8);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader3key(&mut v18,*(&mut a1[0x10] as *mut i64),&mut v21,v52);
  if CONCAT62(v121,CONCAT11(v120,v18)) == -1 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993dbd0);
    v58 = v32;
// label_105e4c6cc:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v61,v58,0x10993c1e8);
// label_105e4c6dc:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
    v60 = v57;
// label_105e4c6e8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x310);
    /* kuna: unstructured goto to label_105e4c6f4 */ panic!("kuna: unstructured goto to label_105e4c6f4");
  }
  v20 = CONCAT62(v121,CONCAT11(v120,v18)) as *mut u8;
  v8[8] = v122;
  v8._0_8_ = v20 as u64;
  v8._9_4_ = v123;
  v8._13_3_ = v124 as [u8; 3];
  v118 = SUB168(v8._0_16_,8);
  v38 = v118;
  v119 = CONCAT35(v126,CONCAT41(v125,v124._3_1_)) as *mut u8;
  v76 = v118;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs5bytes(&mut v18,*(a1 as *mut i64),*((*(&mut a1[8] as *mut i64) + 0x18) as *mut u64),v118,v119,v62,v37);
  v78 = CONCAT62(v121,CONCAT11(v120,v18));
  v81 = CONCAT35(v124 as [u8; 3],CONCAT41(v123,v122)) as *mut u8;
  if v78 == 0xffffffffffffffff {
    *a0 = -1;
    a0[1] = v81 as i64;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v20);
    v57 = v20;
    v26 = v38;
    /* kuna: unstructured goto to label_105e4c634 */ panic!("kuna: unstructured goto to label_105e4c634");
  }
  if (v79 < v61 || (v117 <= v57)) {
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v61,v79,v117,0x10993dc18);
    /* kuna: unstructured goto to label_105e4c6a8 */ panic!("kuna: unstructured goto to label_105e4c6a8");
  }
  if v61 == v79 {
// label_105e4bd48:
    if v78 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v78,1);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v20);
    if v20 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,(v20 as i64) << 5,8);
    }
    v61 = v79;
    if v117 <= v79 {
      /* kuna: unstructured goto to label_105e4bd94 */ panic!("kuna: unstructured goto to label_105e4bd94");
    }
    /* kuna: unstructured goto to label_105e4bc88 */ panic!("kuna: unstructured goto to label_105e4bc88");
  }
  v58 = CONCAT35(v126,CONCAT41(v125,v124._3_1_)) as *mut u8;
  v57 = &mut v116[v61 as i64 * 0x60];
  v60 = (v61 as i64 * -0x60 + v79 as i64 * 0x60) as *mut u8;
// label_105e4bdd8:
  a2 = *(&mut v57[0x48] as *mut *mut u8);
  v61 = *(&mut v57[0x50] as *mut *mut u8);
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs12entry_prefix(&mut v18,*(&mut a1[0x10] as *mut i64),&mut v21,v57);
  v46 = CONCAT62(v121,CONCAT11(v120,v18));
  v48 = CONCAT35(v124 as [u8; 3],CONCAT41(v123,v122));
  if v46 == -1 {
    /* kuna: unstructured goto to label_105e4c01c */ panic!("kuna: unstructured goto to label_105e4c01c");
  }
  a3 = &mut a2[-(v62 as i64)];
  v26 = CONCAT35(v126,CONCAT41(v125,v124._3_1_)) as *mut u8;
  v31 = &mut v61[-(v62 as i64)];
  v37 = v31 as i64 - a3 as i64;
  v23 = v46;
  v107 = v48;
  v108 = v26;
  if a3 <= v31 && v31 <= v58 {
    if ((v46 - v26 as i64) as u64) < v37 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v23,v26,v37,1,1);
      v26 = v108;
    }
    if v61 != a2 {
      v108 = v26;
      memcpy(&mut v26[v107],&mut v81[a3 as i64],v37);
    }
    v108 = &mut v26[v37];
    v27 = *(&mut v57[0x58] as *mut *mut *mut u8);
    a3 = 0x18 as *mut u8;
    if v27 < v82 {
      /* kuna: unstructured goto to label_105e4be64 */ panic!("kuna: unstructured goto to label_105e4be64");
    }
    /* kuna: unstructured goto to label_105e4c708 */ panic!("kuna: unstructured goto to label_105e4c708");
  }
  __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(a3,v31,v58,0x10993dc00);
  v57 = v60;
// label_105e4c650:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1099401b0);
// label_105e4c65c:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
// label_105e4c668:
  if (0x15 as *mut u8) <= a3 {
    /* kuna: unstructured goto to label_105e4c724 */ panic!("kuna: unstructured goto to label_105e4c724");
  }
  __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB8_SB1m_20sort_unstable_by_keyTNtB1o_7ActorIdINtNtBa_3cmp7ReverseyEENCINvMs_NtNtB1q_7storage10delta_runsNtB3k_9RunReader8prefetchINtNtNtNtBa_4iter8adapters3map3MapINtNtB8_4iter4IterTNtNtB3m_7backend13StoredDeltaIdNtNtB1q_7history12DeltaBatchIdEENCNvMs2_B54_INtB54_20SqliteStorageBackendNtNtB3m_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadatas0_0EE0E0EB1q_(v26,a3,1,&mut v17);
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&mut v15);
  v55 = v57;
  v38 = a3;
  v75 = a2;
  /* kuna: unstructured goto to label_105e4b90c */ panic!("kuna: unstructured goto to label_105e4b90c");
// label_105e4c3e0:
  v85 = v123;
  v22 = v122;
  v84 = (CONCAT62(v121,CONCAT11(v120,v18)) >> 8) as [u8; 7];
  v17 = v18;
  v87 = v125;
  v86 = v124;
  v90 = ((v127 as u64) >> 0x28) as [u8; 3];
  v89 = ((v127 as u64) >> 8) as u32;
  v88._3_1_ = SUB81(v127,0);
  v88 = CONCAT13(v88._3_1_,v126);
  v93 = core::ptr::null_mut__;
  v92 = v57;
  v94 = v58;
// label_105e4c370:
// label_105e4c388:
  v91 = &mut v15;
  v30 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtBd_3vec3VecTNtNtNtB1h_7storage11run_headers17StoredBatchHeaderjEEE10or_defaultB1h_(&mut v17) as *mut *mut u8;
  v57 = v30[2];
  v27 = v30;
  if v57 == *v30 {
    v27 = __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v30) as *mut *mut u8;
  }
  v26 = &mut v30[1][v57 as i64 * 0x60];
  *(v26 as *mut *mut u8) = v79;
  *(&mut v26[8] as *mut *mut *mut u8) = v80;
  *(&mut v26[0x10] as *mut *mut u8) = v62;
  *(&mut v26[0x18] as *mut u64) = v74;
  *(&mut v26[0x20] as *mut *mut ()) = v72;
  *(&mut v26[0x28] as *mut u64) = v78;
  *(&mut v26[0x30] as *mut *mut u8) = v61;
  *(&mut v26[0x48] as *mut i64) = v48;
  *(&mut v26[0x50] as *mut i64) = v52;
  v76 = SUB168(v6._0_16_,0);
  v77 = SUB168(v6._0_16_,8);
  *(&mut v26[0x38] as *mut *mut u8) = v76;
  *(&mut v26[0x40] as *mut u64) = v77;
  *(&mut v26[0x58] as *mut i64) = v46;
  v30[2] = &mut v57[1];
// label_105e4c09c:
  v75 = &mut v75[0x20];
  v46 += 1;
  if v75 == v55 {
    /* kuna: unstructured goto to label_105e4c5cc */ panic!("kuna: unstructured goto to label_105e4c5cc");
  }
  /* kuna: unstructured goto to label_105e4c0ac */ panic!("kuna: unstructured goto to label_105e4c0ac");
// label_105e4c5cc:
  v26 = (v38 as i64 * 0x18) as *mut u8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v27);
  v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,8);
  if v46 == 0 {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v26);
// label_105e4c5f8:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993c1d0);
// label_105e4b984:
    *a0 = -1;
    a0[1] = v26 as i64;
    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecTNtNtNtB19_7storage11run_headers17StoredBatchHeaderjEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&mut v15);
    return;
  }
  /* kuna: unstructured goto to label_105e4b9d8 */ panic!("kuna: unstructured goto to label_105e4b9d8");
// label_105e4c6f4:
  v27 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v61,v62,0x10993c200) as *mut *mut u8;
// label_105e4c708:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v27,v82,0x10993dbe8);
  v53 = v26;
  v57 = v60;
// label_105e4c718:
  v26 = v53;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v57);
// label_105e4c724:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB6_SBT_20sort_unstable_by_keyTNtBV_7ActorIdINtNtB8_3cmp7ReverseyEENCINvMs_NtNtBX_7storage10delta_runsNtB2P_9RunReader8prefetchINtNtNtNtB8_4iter8adapters3map3MapINtNtB6_4iter4IterNtNtBX_7history12DeltaBatchIdENCNvB2M_15encoded_batches0EE0E0EBX_(v26,a3,&mut v17);
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&mut v15);
  v55 = v57;
  v38 = a3;
  v75 = a2;
  /* kuna: unstructured goto to label_105e4b90c */ panic!("kuna: unstructured goto to label_105e4b90c");
// label_105e4be64:
  v54 = (v83 as i64 + v27 as i64 * 0x18) as *mut [u8; 16];
  v46 = *(*v54 as *mut i64);
  if v46 != -1 && v46 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v54)[8] as *mut u64),v46,1);
  }
  v57 = &mut v57[0x60];
  v7._8_8_ = v107;
  v7._0_8_ = v23;
  *v54 = v7._0_16_;
  *(v54[1] as *mut *mut u8) = v108;
  v60 = &mut v60[-0x60];
  if v60 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105e4bd48 */ panic!("kuna: unstructured goto to label_105e4bd48");
  }
  /* kuna: unstructured goto to label_105e4bdd8 */ panic!("kuna: unstructured goto to label_105e4bdd8");
// label_105e4bd94:
  if v117 != core::ptr::null_mut__ {
    v57 = &mut v116[0x20];
    v38 = v117;
    loop {
      if *(&mut v57[-0x20] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v57[-0x18] as *mut i64),*(&mut v57[-0x20] as *mut i64) << 4,8);
      }
      v46 = *(&mut v57[-8] as *mut i64);
      if v46 != -1 && v46 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v57 as *mut i64),v46 << 4,8);
      }
      v57 = &mut v57[0x60];
      v38 = &mut v38[-1];
      if !(v38 != core::ptr::null_mut__) {
        break;
      }
    }
  }
// label_105e4bf5c:
  if v19 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,v19 as i64 * 0x60,8);
  }
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtBb_3vec3VecNtNtB1b_7history17HistoryDeltaBatchEE10dying_nextB1b_(&mut v20,&mut v17);
  /* kuna: unstructured goto to label_105e4ba3c */ panic!("kuna: unstructured goto to label_105e4ba3c");
// label_105e4c010:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993fd40);
  v46 = v39;
  v48 = v43;
// label_105e4c01c:
  *a0 = v46;
  a0[1] = v48;
  if v78 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v78,1);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v20);
  v57 = v20;
  v26 = v76;
// label_105e4c634:
  v20 = v57;
  if v57 != core::ptr::null_mut__ {
// label_105e4c4e4:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,(v57 as i64) << 5,8);
  }
// label_105e4c4ec:
  if v117 != core::ptr::null_mut__ {
    v57 = &mut v116[0x20];
    v55 = v117;
    loop {
      if *(&mut v57[-0x20] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v57[-0x18] as *mut i64),*(&mut v57[-0x20] as *mut i64) << 4,8);
      }
      v46 = *(&mut v57[-8] as *mut i64);
      if v46 != -1 && v46 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v57 as *mut i64),v46 << 4,8);
      }
      v57 = &mut v57[0x60];
      v55 = &mut v55[-1];
      if !(v55 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v19 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,v19 as i64 * 0x60,8);
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtBb_3vec3VecTNtNtNtB1c_7storage11run_headers17StoredBatchHeaderjEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1c_(&mut v17);
  if v82 != core::ptr::null_mut__ {
    v56 = (*v83 as i64 + 8) as *mut u64;
    loop {
      v46 = v56[-1];
      if v46 != -1 && v46 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v56,v46,1);
      }
      v56 = &mut v56[3];
      v82 = (v82 as i64 - 1) as *mut *mut u8;
      if !(v82 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v75 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v75 as i64 * 0x18,8);
    return;
  }
  return;
}
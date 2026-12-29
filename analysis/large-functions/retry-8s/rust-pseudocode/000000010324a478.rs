// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10324a478; symbol: __RNvNtCsjRfj4QlNGuc_5tools9edit_file16match_old_string

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools9edit_file16match_old_string(mut a0: *mut [u8; 16], mut a1: *mut *const (), mut a2: *mut u8, mut a3: *mut *const (), mut a4: u64, mut a5: u64, mut a6: u64) // return-dupe x5
{
  let mut v1: *mut *const (); // stack - 0x88 | x24 | x25
  let mut v2: *mut i32; // stack - 0x3e8 | x25
  let mut v3: u32; // w8
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: [u8; 16]; // tmp
  let mut v7: [u8; 16]; // tmp
  let mut v8: [u8; 16]; // tmp
  let mut v9: [u8; 16]; // stack - 0x3d6 | stack - 0x3d8
  let mut v10: u16; // stack - 0x1f0
  let mut v11: [u8; 16]; // d0 | q0 | stack - 0x21c | stack - 0x220 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x430 | stack - 0x438 | w8 | x1 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x3 | x8 | x9
  let mut v12: [u8; 12]; // q0 | stack - 0x228 | stack - 0x230 | stack - 0x3f0 | stack - 0x3f8 | w8 | w9 | x1:x0 | x20 | x24 | x26 | x27 | x28 | x8 | x9
  let mut v13: *mut *const (); // d0 | stack - 0x3b8 | stack - 0x3f0 | stack - 0x438 | stack - 0x468 | x0 | x1 | x19 | x8 | x9
  let mut v14: u64; // stack - 0x450 | x4
  let mut v15: u64; // stack - 0x448 | x5
  let mut v16: u64; // stack - 0x3bc | stack - 0x3c0 | x1 | x9
  let mut v17: *mut u64; // stack - 0x408 | x1 | x26 | x8
  let mut v18: u32; // stack - 0x220
  let mut v19: *mut *const (); // stack - 0x3c8 | stack - 0x3d8 | stack - 0x3e8 | w19 | w27 | w8 | x1 | x20 | x22 | x3 | x8
  let mut v20: [[u8; 16]; 2]; // q0 | stack - 0x230 | stack - 0x348
  let mut v21: [u8; 8]; // q0 | stack - 0x3d0 | stack - 0x3e0 | stack - 0x3f0 | x10 | x19 | x2 | x26 | x27
  let mut v22: *mut *const (); // stack - 0x80
  let mut v23: *mut *const (); // stack - 0x240 | stack - 0x250 | stack - 0x88 | x0 | x23 | x24 | x25 | x8
  let mut v24: [u8; 17]; // stack - 0x71
  let mut v25: u8; // tmpzr | zr
  let mut v26: bool; // tmpzr | zr
  let mut v27: i32; // w0
  let mut v28: u32; // w0
  let mut v29: u64; // x0 | x22 | x9
  let mut v30: i64; // stack - 0x3a0 | stack - 0x3c8 | x0 | x1 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  let mut v31: *mut u64; // stack - 0x228 | x0 | x20 | x24 | x26 | x27 | x8
  let mut v32: *mut u64; // stack - 0x408 | x1 | x12 | x26 | x9
  let mut v33: *mut [u8; 16]; // stack - 0x398 | stack - 0x400 | stack - 0x460 | stack - 0x470 | x0 | x1 | x19 | x21 | x23 | x25 | x27 | x28 | x8
  let mut v34: u64; // stack - 0x230 | stack - 0x3c8 | x1 | x19 | x2 | x25 | x28 | x8 | x9
  let mut v35: u64; // x3
  let mut v36: u32; // stack - 0x3d8 | w19 | w8
  let mut v37: u64; // d0 | q0 | stack - 0x3f8 | stack - 0x468 | stack - 0x480 | x0 | x1 | x10 | x19 | x21 | x22 | x24 | x26 | x8
  let mut v38: *mut i64; // x8
  let mut v39: *mut i32; // stack - 0x3f0 | stack - 0x488 | x0 | x20 | x26 | x8 | x9
  let mut v40: *mut *const (); // stack - 0x208 | stack - 0x218 | stack - 0x228 | stack - 0x438 | stack - 0x468 | stack - 0x478 | x1 | x19 | x24 | x3 | x8 | x9
  let mut v41: *mut (); // x9
  let mut v42: u64; // x24 | x9
  let mut v43: u64; // x0 | x22 | x24 | x9
  let mut v44: [u8; 8]; // stack - 0x3e0 | x1 | x19
  let mut v45: *mut u8; // x19
  let mut v46: u64; // q0 | stack - 0x3f8 | x19 | x24 | x9
  let mut v47: *mut i32; // stack - 0x3f0 | stack - 0x488 | x0 | x20 | x26 | x8 | x9
  let mut v48: *mut [u8; 16]; // stack - 0x3f0 | stack - 0x400 | stack - 0x460 | x0 | x10 | x11 | x21 | x24 | x8
  let mut v49: u32; // stack - 0x34c | w24 | w8
  let mut v50: *mut [u8; 16]; // stack - 0x228 | stack - 0x398 | stack - 0x3f0 | stack - 0x400 | stack - 0x460 | stack - 0x468 | x0 | x1 | x10 | x11 | x19 | x21 | x23 | x24 | x25 | x27 | x28 | x8 | x9
  let mut v51: *mut *const (); // stack - 0x208 | stack - 0x218 | stack - 0x228 | stack - 0x428 | stack - 0x430 | stack - 0x438 | stack - 0x468 | stack - 0x470 | stack - 0x478 | x0 | x10 | x11 | x19 | x21 | x24 | x28 | x8 | x9
  let mut v52: *mut u64; // x24
  let mut v53: *mut *const (); // stack - 0x208 | stack - 0x218 | stack - 0x220 | stack - 0x228 | stack - 0x240 | stack - 0x250 | stack - 0x3b0 | stack - 0x3f0 | stack - 0x428 | stack - 0x490 | stack - 0x88 | x0 | x1 | x10 | x23 | x24 | x25 | x26 | x28 | x3 | x8
  let mut v54: i64; // stack - 0x3a0 | x1 | x19 | x25 | x8
  let mut v55: i64; // x1 | x19 | x26
  let mut v56: *mut (); // stack - 0x4a0 | x0 | x26 | x9
  let mut v57: *mut i32; // x20 | x26
  let mut v58: u32; // w27 | w8
  let mut v59: [u8; 8]; // stack - 0x3e0 | x10 | x19 | x26 | x27 | x8
  let mut v60: *mut [u8; 16]; // stack - 0x228 | stack - 0x398 | x1 | x10 | x19 | x27 | x28
  let mut v61: *mut *const (); // stack - 0x430 | stack - 0x470 | x0 | x1 | x24 | x25 | x26 | x28 | x3 | x8 | x9
  let mut v62: *mut u8; // x10 | x19 | x28
  let mut v63: *mut [u8; 16]; // stack - 0x460 | x0 | x19 | x28 | x9
  let mut v64: [u8; 16]; // d0 | q0
  let mut v65: [u8; 12]; // w1:x0
  let mut v66: *mut (); // stack - 0x4a0 | x26 | x8 | x9
  let mut v67: u64; // stack - 0x498 | x19
  let mut v68: *mut i32; // stack - 0x3f0 | stack - 0x488 | x0 | x8 | x9
  let mut v69: *mut u64; // stack - 0x480 | x0 | x10 | x8 | x9
  let mut v70: u64; // stack - 0x468 | stack - 0x478 | x8 | x9
  let mut v71: u64; // stack - 0x468 | stack - 0x478 | x10 | x8 | x9
  let mut v72: *mut [u8; 16]; // stack - 0x398 | stack - 0x400 | stack - 0x460 | x0 | x10 | x11 | x19 | x21 | x25 | x27 | x28 | x8 | x9
  let mut v73: *mut [u8; 16]; // stack - 0x458 | x0 | x11 | x27
  let mut v74: u64; // stack - 0x440 | x6
  let mut v75: *mut *const (); // q0 | stack - 0x3b0 | stack - 0x3e8 | stack - 0x420 | stack - 0x430 | x1 | x21 | x3 | x8 | x9
  let mut v76: *mut *const (); // stack - 0x220 | stack - 0x3e0 | stack - 0x428 | x1 | x10 | x19 | x8
  let mut v77: *mut *const (); // stack - 0x3b0 | stack - 0x420 | stack - 0x430 | x8
  let mut v78: u64; // stack - 0x418
  let mut v79: u8; // stack - 0x410
  let mut v80: *mut [u8; 16]; // stack - 0x398 | stack - 0x400 | stack - 0x460 | x0 | x19 | x21 | x25 | x27 | x28 | x8
  let mut v81: u64; // stack - 0x230 | stack - 0x3f8 | x19 | x8
  let mut v82: [u8; 16]; // q0 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x3e0 | stack - 0x3f0 | x19 | x24 | x26 | x27 | x28 | x8
  let mut v83: *mut *const (); // stack - 0x220 | stack - 0x3b8 | x0 | x8 | x9
  let mut v84: *mut *const (); // stack - 0x3af | stack - 0x3b0 | stack - 0x420 | stack - 0x430 | w10 | w8 | x1 | x8 | x9
  let mut v85: [u8; 16]; // q0 | stack - 0x230 | stack - 0x3a8 | x10 | x24 | x25 | x8
  let mut v86: *mut [u8; 16]; // stack - 0x398 | x19 | x25 | x27 | x28 | x8
  let mut v87: i64; // stack - 0x390 | x8
  let mut v88: u64; // stack - 0x388
  let mut v89: u64; // stack - 0x380
  let mut v90: *mut *const (); // stack - 0x378 | x8
  let mut v91: u64; // stack - 0x370
  let mut v92: i64; // stack - 0x368 | x1
  let mut v93: u64; // stack - 0x360
  let mut v94: u64; // stack - 0x358
  let mut v95: u32; // stack - 0x350 | w9
  let mut v96: u32; // stack - 0x34c
  let mut v97: u64; // stack - 0x210 | stack - 0x328 | x9
  let mut v98: u32; // stack - 0x320 | stack - 0x480 | w8
  let mut v99: u32; // stack - 0x31c
  let mut v100: u32; // stack - 0x318 | w27
  let mut v101: *mut *const (); // stack - 0x240 | stack - 0x250 | stack - 0x88 | x0 | x23
  let mut v102: u64; // stack - 0x248 | x1 | x25
  let mut v103: *mut *const (); // stack - 0x240 | stack - 0x250 | stack - 0x88 | x0 | x23
  let mut v104: u32; // stack - 0x224
  let mut v105: u32; // stack - 0x21c | w10
  let mut v106: u32; // stack - 0x218
  let mut v107: u32; // stack - 0x214
  let mut v108: u64; // stack - 0x210 | x9
  let mut v109: *mut *const (); // stack - 0x208 | stack - 0x218 | stack - 0x228 | x24
  let mut v110: u64; // stack - 0x200
  let mut v111: u8; // stack - 0x1f8
  let mut v112: u16; // stack - 0x1f0 | w10
  
  v66 = core::ptr::null_mut__;
  v14 = a4;
  v15 = a5;
  v74 = a6;
  if a3 == core::ptr::null_mut__ {
    v49 = *((*(a1 as *mut i64) + 0x20) as *mut u32);
    v16 = ((v16._4_4_ as u64) << 0x20) as i64;
    v11._0_16_ = ZEXT816(0);
    if v49 != 0 { // branch-flip
      v30 = v49 as u64 * 0x38;
      v55 = *(a1 as *mut i64) + 0x28;
      v21._0_16_ = v11._0_16_;
      v82._0_16_ = v11._0_16_;
      loop {
        v54 = v55 + 0x38;
        __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v11,v55,1);
        v30 -= 0x38;
        v55 = v54;
        if !(v30 != 0) {
          break;
        }
      }
    }
    else {
      v11._0_8_ = core::ptr::null_mut__;
    }
    *(*a0 as *mut u64) = 1;
    *(&mut (*a0)[8] as *mut u64) = 1;
    *(a0[1] as *mut u64) = 2;
    *(a0[3] as *mut u64) = 0;
    /* kuna: unstructured goto to label_10324a808 */ panic!("kuna: unstructured goto to label_10324a808");
  }
  v50 = (*a2 as u64) as *mut [u8; 16];
  v48 = *(a1 as *mut *mut [u8; 16]);
  v33 = &mut v48[2][8] as *mut [u8; 16];
  v16 = ((v16._4_4_ as u64) << 0x20) as *mut u8;
  v11._0_16_ = ZEXT816(0);
  v21._0_16_ = v11._0_16_; // branch-flip
  v82._0_16_ = v11._0_16_;
  if *(v48[2] as *mut u32) != 0 {
    v30 = *(v48[2] as *mut u32) as u64 * 0x38;
    v60 = &mut v48[2][8] as *mut [u8; 16];
    loop {
      v44 = &mut v60[3][8] as *mut [u8; 16];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v11,v60,1);
      v30 -= 0x38;
      v60 = v44 as *mut [u8; 16];
      if !(v30 != 0) {
        break;
      }
    }
    v34 = v11._0_8_ as u64;
  }
  else {
    v34 = 0;
  }
  v11._0_16_ = ZEXT816(8) << 0x40;
  v4._8_8_ = 0;
  v4._0_8_ = v19 as u64;
  v21._0_16_ = v4._0_16_ << 0x40;
  v4._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE9find_byteCsjRfj4QlNGuc_5tools(a1,0,v34,v50);
  v30 = SUB168(v4._0_16_,8);
  if SUB168(v4._0_16_,0) == 1 {
    loop {
      if __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10matches_atCsjRfj4QlNGuc_5tools(a1,v30,a2,a3) & 1 != 0 {
        v44 = v21._0_8_;
        if v21._0_8_ == v11._0_8_ as [u8; 8] {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecjE8grow_oneCs3pIKjI4cEDT_11apply_patch(v11);
        }
        *((v11._8_8_ as i64 + v44 as i64 * 8) as *mut i64) = v30;
        v21._0_8_ = &mut (v44 as *mut u8)[1] as [u8; 8];
      }
      v4._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE9find_byteCsjRfj4QlNGuc_5tools(a1,v30 + 1,v34,v50);
      v30 = SUB168(v4._0_16_,8);
      if !(SUB168(v4._0_16_,0) & 1 != 0) {
        break;
      }
    }
  }
  v59 = v21._0_8_;
  if v21._0_8_ != 0 { // branch-flip
    if v21._0_8_ == 1 {
      v50 = *(v11._8_8_ as *mut *mut [u8; 16]);
      v53 = 0x8000000000000001 as *mut *const ();
      /* kuna: unstructured goto to label_10324a7ac */ panic!("kuna: unstructured goto to label_10324a7ac");
    }
    v37 = v11._0_8_ as u64 ^ 0x8000000000000000;
    v50 = v11._8_8_ as *mut [u8; 16];
    v53 = v11._0_8_;
    if 0 <= (v11._0_8_ as i64) {
      v37 = 2;
    }
  }
  else {
    v53 = 0x8000000000000000 as *mut *const ();
// label_10324a7ac:
    if v11._0_8_ != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,(v11._0_8_ as i64) << 3,8);
    }
    v37 = v53 as u64 ^ 0x8000000000000000;
    if 0 <= (v53 as i64) {
      v37 = 2;
    }
  }
  if v37 == 1 {
    v11._0_8_ = &mut (*v50)[a3 as i64] as *mut u8;
    *(*a0 as *mut u64) = 1;
    *(&mut (*a0)[8] as *mut u64) = 1;
    *(a0[1] as *mut u64) = 2;
    *(a0[3] as *mut *mut [u8; 16]) = v50;
// label_10324a808:
    *(&mut a0[3][8] as *mut *mut *const ()) = v11._0_8_;
    a0[4][0] = 0;
    return;
  }
  if v37 != 2 {
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(v12,a1);
    v56 = v12._0_8_ as *mut ();
    v16 = (v16 as u64 & 0xffffffff00000000) as *mut u8;
    v11._0_16_ = ZEXT816(0);
    v21._0_16_ = v11._0_16_; // branch-flip
    v82._0_16_ = v11._0_16_;
    if *((v12._0_8_ + 0x20) as *mut u32) != 0 {
      v30 = *((v12._0_8_ + 0x20) as *mut u32) as u64 * 0x38;
      v55 = v12._0_8_ + 0x28;
      loop {
        v54 = v55 + 0x38;
        __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v11,v55,1);
        v30 -= 0x38;
        v55 = v54;
        if !(v30 != 0) {
          break;
        }
      }
      v59 = ((v19 as u32) as u64) as *mut [u8; 16];
      v40 = ((v19 as u32 + 1) as u64) as *mut *const ();
      if v19 as u32 != 0xffffffff {
        v51 = ((v40 as i64) << 4) as *mut *const ();
        /* kuna: unstructured goto to label_10324a8bc */ panic!("kuna: unstructured goto to label_10324a8bc");
      }
      v13 = core::ptr::null_mut__;
      v75 = 0x8 as *mut *const ();
      v76 = core::ptr::null_mut__;
      v90 = 0x1 as *mut *const ();
      v61 = core::ptr::null_mut__;
// label_10324a9f0:
      v11._8_8_ = v75;
      v11._0_8_ = v13;
      v20[0]._0_16_ = v12._0_16_;
      v97 = v108;
      v19 = core::ptr::null_mut__;
      v21._0_8_ = v76 as [u8; 8];
      v95 = 0;
      v82._0_16_ = ZEXT816(8);
      v16 = core::ptr::null_mut__;
      v83 = 0x1 as *mut *const ();
      v84 = core::ptr::null_mut__;
      v98 = 0;
      v85._0_16_ = ZEXT816(8) << 0x40;
      v86 = core::ptr::null_mut__;
      v87 = 0;
      v88 = 4;
      v89 = 0;
      v91 = 0;
      v92 = 0;
      v93 = 1;
      v94 = 0;
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v16,0,a3,1,1);
      memcpy(&mut v83[v84 as i64],a2,a3 as u64);
      v75 = &mut a3[v84 as i64];
      v95 = 0;
      v13 = v83;
      v76 = core::ptr::null_mut__;
      v78 = 0xa0000000a;
      v79 = 1;
      v77 = v75;
      v84 = v75;
      __RNvXs0_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_12CharSearcherNtB5_15ReverseSearcher15next_match_back(v12,&mut v13);
      if v12._0_8_ == 1 {
        v51 = v12._8_8_ as *mut *const ();
        if (v12._8_8_ < v84 && ((v51 = (v12._8_8_ as i64 + 1) as *mut *const (), v84 <= v51 || (0xc0 <= (v83[v51 as i64] as u8))))) {
          v5._8_8_ = 0;
          v5._0_8_ = v51 as u64;
          v12._0_16_ = v5._0_16_ << 0x40;
          v105 = ((v83 as u64) >> 0x20) as u32;
          v18 = v83 as u32;
          v108 = 0;
          v110 = 0xa0000000a;
          v111 = 1;
          v112 = 0;
          v109 = v51;
          v40 = v51;
          loop {
            v107 = ((v40 as u64) >> 0x20) as u32;
            v106 = SUB84(v40,0);
            v45 = CONCAT44(v105,v18) as *mut u8;
            __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v17,&mut v18);
            v10 = v112;
            v34 = v12._0_8_;
            if v17 != 0x1 as *mut u64 { // branch-flip
              if v112 & 0x100 != 0 {
                break;
              }
              v112 = CONCAT11(1,v112 as u8);
              if (v10 & 1 == 0 && (v12._8_8_ == v12._0_8_ as *mut [u8; 16])) {
                break;
              }
              v62 = CONCAT44(v105,v18) as *mut u8;
              v50 = (v12._8_8_ as i64 - v12._0_8_) as *mut [u8; 16];
            }
            else {
              v50 = (v81 - v12._0_8_) as *mut [u8; 16];
              v12._0_8_ = v81;
              v62 = v45;
            }
            v62 = &mut v62[v34];
            v59 = v50 as [u8; 8];
            if ((v50 != core::ptr::null_mut__ && ((&mut v62[v50 as i64])[-1] == b'\n')) && (v59 = &mut v50[-1][0xf] as *mut [u8; 16], v59 != 0)) {
              if (&mut v62[v50 as i64])[-2] == b'\r' {
                v59 = &mut v50[-1][0xe] as [u8; 8];
              }
            }
            if (v59 as i64) < 0 {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v53);
              /* kuna: unstructured goto to label_10324ad20 */ panic!("kuna: unstructured goto to label_10324ad20");
            }
            if v59 != 0 { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v59,1) as *mut *const ();
              if v53 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v59); // return-dupe
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              memcpy(v53,v62,v59 as u64);
              v61 = v53;
            }
            else {
              v61 = 0x1 as *mut *const ();
              v53 = 0x1 as *mut *const ();
            }
            v34 = v82._8_8_;
            if v82._8_8_ as *mut *const () == v19 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v19);
            }
            v40 = CONCAT44(v107,v106) as *mut *const ();
            v31 = (v82._0_8_ + v34 * 0x18) as *mut u64;
            *v31 = v59;
            v31[1] = v61 as u64;
            v31[2] = v59;
            v82._8_8_ = (v34 + 1) as u64;
            if !(v112 & 0x100 == 0) {
              break;
            }
          }
          v45 = v11;
          __RINvMNtCshxvaOLs88l5_5alloc6stringNtB3_6String13replace_rangeINtNtNtCs8Mbv00yxnRz_4core3ops5range7RangeTojEECsjRfj4QlNGuc_5tools(&mut v16,v51,1,0,0x109691998);
          v51 = v11 as *mut *const ();
          __RNvMNtNtCsjRfj4QlNGuc_5tools9edit_file23streaming_fuzzy_matcherNtB2_21StreamingFuzzyMatcher22resolve_location_fuzzy(v12,v11);
          if v86 != core::ptr::null_mut__ {
            v31 = (v85._8_8_ + 8) as *mut u64;
            v50 = v86;
            loop {
              if v31[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v31,v31[-1] << 3,4);
              }
              v31 = &mut v31[5];
              v50 = &mut v50[-1][0xf] as *mut [u8; 16];
              if !(v50 != core::ptr::null_mut__) {
                break;
              }
            }
          }
// label_10324ad20:
          if v85._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85._8_8_,v85._0_8_ * 0x28,8);
          }
          *(&mut v51[0x48] as *mut [u8; 16]) = v12._0_16_;
          *(&mut v51[0x58] as *mut u64) = CONCAT44(v105,v18);
          v53 = v51;
          v49 = v96;
          /* kuna: unstructured goto to label_10324ad54 */ panic!("kuna: unstructured goto to label_10324ad54");
        }
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v83,v84,0,v51,0x109691980);
// label_10324bc48:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,CONCAT44(v105,v18));
// label_10324bc54:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a2,v21._0_8_);
        /* kuna: unstructured goto to label_10324bc60 */ panic!("kuna: unstructured goto to label_10324bc60");
      }
      v45 = v11;
      v53 = v61;
      v49 = v96;
// label_10324ad54:
      if ((0x2 as *mut [u8; 16]) <= v86 && (v95 & 1 != 0)) {
        v53 = (v49 as u64) as *mut *const ();
        v55 = v85._8_8_ + v86 as i64 * 0x28;
        v36 = 0xffffffff;
        v59 = 0xc9;
        v30 = v85._8_8_;
        loop {
          v54 = v30;
          v58 = v36;
          if 0xc9 <= v36 {
            v58 = 0xc9;
          }
          loop {
            v30 = v54 + 0x28;
            v28 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCsjRfj4QlNGuc_5tools(&mut v45[0xa8],*((v54 + 0x18) as *mut u64));
            v3 = v28 - v49;
            v36 = -v3;
            if v49 <= v28 && v3 != 0 {
              v36 = v3;
            }
            if v36 < v58 {
              break;
            }
            v54 = v30;
            if v30 == v55 {
              /* kuna: unstructured goto to label_10324ad58 */ panic!("kuna: unstructured goto to label_10324ad58");
            }
          }
          if !(v30 != v55) {
            break;
          }
        }
      }
// label_10324ad58:
      if v84 != core::ptr::null_mut__ {
        v12._0_16_ = *(&mut v45[0x30] as *mut [u8; 16]);
        v105 = ((*(&mut v45[0x40] as *mut u64) as u64) >> 0x20) as u32;
        v18 = *(&mut v45[0x40] as *mut u64) as u32;
        v16 = core::ptr::null_mut__;
        v83 = 0x1 as *mut *const ();
        v84 = core::ptr::null_mut__;
        v34 = v82._8_8_;
        if v82._8_8_ as *mut *const () == v19 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v19);
        }
        v50 = (v82._0_8_ + v34 * 0x18) as *mut [u8; 16];
        *v50 = v12._0_16_;
        *(v50[1] as *mut u64) = CONCAT44(v105,v18);
        v82._8_8_ = (v34 + 1) as u64;
        v53 = v11 as *mut *const ();
        __RNvMNtNtCsjRfj4QlNGuc_5tools9edit_file23streaming_fuzzy_matcherNtB2_21StreamingFuzzyMatcher22resolve_location_fuzzy(v12,v11);
        if v86 != core::ptr::null_mut__ {
          v31 = (v85._8_8_ + 8) as *mut u64;
          v50 = v86;
          loop {
            if v31[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v31,v31[-1] << 3,4);
            }
            v31 = &mut v31[5];
            v50 = &mut v50[-1][0xf] as *mut [u8; 16];
            if !(v50 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v85._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85._8_8_,v85._0_8_ * 0x28,8);
        }
        v85._0_16_ = v12._0_16_;
        v86 = CONCAT44(v105,v18) as *mut [u8; 16];
      }
      v72 = v86;
      if v86 == core::ptr::null_mut__ {
        v69 = (v98 as u64) as *mut u64;
        v70 = v99 as u64;
        v32 = 0x8000000000000000 as *mut u64;
        v50 = (v100 as u64) as *mut [u8; 16];
        v71 = v70;
// label_10324b0d4:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsjRfj4QlNGuc_5tools(v20);
        if v11._0_8_ != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,(v11._0_8_ as i64) << 4,8);
        }
        if v82._8_8_ != 0 {
          v31 = (v82._0_8_ + 8) as *mut u64;
          v30 = v82._8_8_;
          loop {
            if v31[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v31,v31[-1],1);
            }
            v31 = &mut v31[3];
            v30 -= 1;
            if !(v30 != 0) {
              break;
            }
          }
        }
        if v19 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82._0_8_,v19 as i64 * 0x18,8);
        }
        if v16 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v16,1);
        }
        if v86 != core::ptr::null_mut__ {
          v31 = (v85._8_8_ + 8) as *mut u64;
          v60 = v86;
          loop {
            if v31[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v31,v31[-1] << 3,4);
            }
            v31 = &mut v31[5];
            v60 = &mut v60[-1][0xf] as *mut [u8; 16];
            if !(v60 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v85._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85._8_8_,v85._0_8_ * 0x28,8);
        }
        if v87 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,v87 << 3,4);
        }
        if v92 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v93,v92,1);
        }
        if 0 <= (v32 as i64) {
// label_10324b1f8:
          v46 = v69 as u64 & 0xffffffff | v70 << 0x20;
          v37 = v50 as u64 & 0xffffffff | v71 << 0x20;
          v17 = v32;
          v80 = v72;
          v81 = v46;
          __RNvNtCsjRfj4QlNGuc_5tools9edit_file14rope_line_text(&mut v13,a1,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCsjRfj4QlNGuc_5tools(a1,v53));
          v51 = v75;
          if v46 != 0 { // branch-flip
            v34 = *(&mut (*v72)[8] as *mut u64);
            v35 = *(v72[1] as *mut u64);
          }
          else {
            v35 = 0;
            v34 = 1;
          }
          v4._0_16_ = __RNvNtNtCsjRfj4QlNGuc_5tools9edit_file8reindent20compute_indent_delta(v75,v76,v34,v35);
          v33 = SUB168(v4._0_16_,8);
          v29 = SUB168(v4._0_16_,0);
          v2 = &mut v68[v66 as i64 * 2];
          v11._8_8_ = v2 as *mut *const ();
          v11._0_8_ = v68 as *mut *const ();
          v19 = a1;
          v21._0_8_ = &mut v17 as [u8; 8];
          v39 = v68;
          v46 = 2;
// label_10324b324:
          v23 = v21 as *mut *const ();
          v22 = v21 as *mut *const ();
          v43 = v29;
          v50 = v33;
          if v39 != v2 {
            v47 = v39;
            loop {
              v57 = &mut v39[2];
              if *v39 != 0 {
                __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCNvNtCsjRfj4QlNGuc_5tools9edit_file16match_old_strings0_0INtB7_5FnMutTRTmmEEE8call_mutBU_(v12,&mut v22,v47);
                if v12[8] != 2 {
                  /* kuna: unstructured goto to label_10324b36c */ panic!("kuna: unstructured goto to label_10324b36c");
                }
              }
              v47 = v57;
              v39 = v57;
              if v57 == v2 {
                break;
              }
            }
          }
          if v46 != 2 {
            v43 = v46;
            v50 = v72;
          }
          /* kuna: unstructured goto to label_10324b3e4 */ panic!("kuna: unstructured goto to label_10324b3e4");
        }
        if v32 as u64 & 0x7ffffffffffffff != 0 {
          if v32 as u64 & 0x7ffffffffffffff == 1 {
            /* kuna: unstructured goto to label_10324b1f8 */ panic!("kuna: unstructured goto to label_10324b1f8");
          }
          v48 = (v69 as u64 & 0xffffffff | v70 << 0x20) as *mut [u8; 16];
          a2 = (v50 as u64 & 0xffffffff | v71 << 0x20) as *mut u8;
          v11._8_8_ = &mut v48[a2 as i64] as *mut *const ();
          v11._0_8_ = v48 as *mut *const ();
          v19 = a1;
          v21._0_8_ = 0x14;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1I_4take4TakeIB1E_INtNtNtB1M_5slice4iter4IterINtNtNtB1M_3ops5range5RangejEENCNvNtCsjRfj4QlNGuc_5tools9edit_file16match_old_strings3_0EENCINvB3O_18format_match_linesB2K_E0EE9from_iterB3Q_(v12,v11);
          v55 = v12._8_8_ as i64;
          v30 = CONCAT44(v105,v18);
          __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(v11,v12._8_8_,v30,___writing_to_a_String_cannot_failserialization_failedstream_did_not_contain_valid_UTF_8internal_error__entered_unreachable_codetitleurltext__,2);
          if v30 != 0 {
            v31 = (v55 + 8) as *mut u64;
            loop {
              if v31[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v31,v31[-1],1);
              }
              v31 = &mut v31[3];
              v30 -= 1;
              if !(v30 != 0) {
                break;
              }
            }
          }
          a3 = core::ptr::null_mut__;
          if v12._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v12._0_8_ * 0x18,8);
          }
          a1 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v25 = a2 == 0x15 as *mut u8;
          if (0x15 as *mut u8) <= a2 {
            v13 = &mut a2[-0x14] as *mut *const ();
            v12._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as *mut [u8; 16];
            v12._0_8_ = &mut v13 as u64;
            v27 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x1096905b8,0x1093a9d12,v12);
            v33 = v72;
            v73 = a0;
            if v27 != 0 {
              /* kuna: unstructured goto to label_10324bba8 */ panic!("kuna: unstructured goto to label_10324bba8");
            }
          }
          v12._0_16_ = v11._0_16_;
          v105 = SUB84(v21._0_8_,4);
          v18 = SUB84(v21._0_8_,0);
          v11._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v11._0_8_ = &mut v14 as *mut *const ();
          v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
          v21._0_8_ = &mut v15 as [u8; 8];
          v82._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
          v82._0_8_ = v12 as u64;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut a0[1][8],0x1093aa059,v11);
          *(a0[1] as *mut *mut u8) = a2;
          *(a0[3] as *mut u16) = 0x404;
          *a0 = dat_106fe7120;
          if v12._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,v12._0_8_,1);
          }
          if v72 == core::ptr::null_mut__ {
            return;
          }
          v32 = ((v72 as i64) << 4) as *mut u64;
          v34 = 8; // return-dupe
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v32,v34); // return-dupe
          return;
        }
        v6._8_8_ = 0;
        v6._0_8_ = a3 as u64;
        v11._0_16_ = v6._0_16_ << 0x40;
        v19 = a3;
        v21._0_8_ = a2 as [u8; 8];
        v7._8_8_ = 0;
        v7._0_8_ = a3 as u64;
        v82._0_16_ = v7._0_16_ << 0x40;
        v16 = 0xa0000000a as *mut u8;
        v83 = CONCAT71(v83._1_7_,1) as *mut *const ();
        v84 = CONCAT62(v84._2_6_,1) as *mut *const ();
        loop {
          v59 = v21._0_8_;
          __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v12,v21);
          v53 = v84;
          v34 = v11._0_8_ as u64;
          if v12._0_8_ != 1 { // branch-flip
            if v84 as u64 & 0x100 != 0 {
              break;
            }
            v84._0_2_ = CONCAT11(1,v84 as u8);
            if (v53 as u64 & 1 == 0 && (v11._8_8_ == v11._0_8_)) {
              break;
            }
            v30 = v11._8_8_ as i64 - v11._0_8_ as i64;
            v59 = v21._0_8_;
          }
          else {
            v11._4_4_ = v105;
            v11._0_4_ = v18;
            v30 = v12._8_8_ as i64 - v34;
          }
          v4._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre18trim_start_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v59 as i64 + v34,v30);
          if (7 <= SUB168(v4._0_16_,8) && (*SUB168(v4._0_16_,0) == 0x3c3c3c3c && *((SUB168(v4._0_16_,0) as i64 + 3) as *mut i32) == 0x3c3c3c3c)) {
            v4._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v59 as i64 + v34,v30);
            v40 = SUB168(v4._0_16_,8);
            v51 = SUB168(v4._0_16_,0);
            v53 = v40;
            if (0xa0 as *mut *const ()) <= v40 {
              v53 = 0xa0 as *mut *const ();
            }
            v61 = v40;
            if (((0xa1 as *mut *const ()) <= v40 && (v61 = v53, (v51[v53 as i64] as u8) <= 0xbf)) && (v61 = &mut v53[-1], (v51[v61 as i64] as u8) <= 0xbf)) {
              v61 = &mut v53[-2];
              if (v51[&mut v53[-2] as i64] as u8) <= 0xbf {
                v61 = &mut v53[-3];
              }
            }
            if v61 == core::ptr::null_mut__ {
              v73 = a0;
              if v51 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_10324bc10 */ panic!("kuna: unstructured goto to label_10324bc10");
              }
              /* kuna: unstructured goto to label_10324bbd4 */ panic!("kuna: unstructured goto to label_10324bbd4");
            }
            v25 = v61 == v40;
            v73 = a0;
            if v40 <= v61 {
              /* kuna: unstructured goto to label_10324bbcc */ panic!("kuna: unstructured goto to label_10324bbcc");
            }
            if 0xc0 > (v51[v61 as i64] as u8) {
              /* kuna: unstructured goto to label_10324bc10 */ panic!("kuna: unstructured goto to label_10324bc10");
            }
            /* kuna: unstructured goto to label_10324bbd4 */ panic!("kuna: unstructured goto to label_10324bbd4");
          }
          if !(v84 as u64 & 0x100 == 0) {
            break;
          }
        }
        v17 = core::ptr::null_mut__;
        v80 = 0x1 as *mut [u8; 16];
        v81 = 0;
        v73 = a0;
        /* kuna: unstructured goto to label_10324b6c0 */ panic!("kuna: unstructured goto to label_10324b6c0");
      }
      v53 = v85._8_8_ as *mut *const ();
      v56 = ((v86 as i64) << 4) as *mut ();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v69 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v56,8) as *mut u64;
      if v69 != core::ptr::null_mut__ {
        v37 = v72 as u64 & 7;
        if 8 <= v72 { // branch-flip
          v30 = 0;
          v51 = &mut (v53 as u64)[0xb8] as *mut *const ();
          v32 = &mut v69[8];
          loop {
            v46 = *(&mut v51[-0x98] as *mut u64);
            v32[-8] = *(&mut v51[-0xa0] as *mut u64);
            v32[-7] = v46;
            v46 = *(&mut v51[-0x70] as *mut u64);
            v32[-6] = *(&mut v51[-0x78] as *mut u64);
            v32[-5] = v46;
            v46 = *(&mut v51[-0x48] as *mut u64);
            v32[-4] = *(&mut v51[-0x50] as *mut u64);
            v32[-3] = v46;
            v46 = *(&mut v51[-0x20] as *mut u64);
            v32[-2] = *(&mut v51[-0x28] as *mut u64);
            v32[-1] = v46;
            v46 = *(&mut v51[8] as *mut u64);
            *v32 = *(v51 as *mut u64);
            v32[1] = v46;
            v46 = *(&mut v51[0x30] as *mut u64);
            v32[2] = *(&mut v51[0x28] as *mut u64);
            v32[3] = v46;
            v46 = *(&mut v51[0x58] as *mut u64);
            v32[4] = *(&mut v51[0x50] as *mut u64);
            v32[5] = v46;
            *(&mut v32[6] as *mut [u8; 16]) = *(&mut v51[0x78] as *mut [u8; 16]);
            v30 -= 8;
            v51 = &mut v51[0x140];
            v32 = &mut v32[0x10];
            if !(-v30 != v72 as u64 & 0xfffffffffffffff8) {
              break;
            }
          }
          if v37 != 0 {
            v30 = -v30;
            /* kuna: unstructured goto to label_10324aefc */ panic!("kuna: unstructured goto to label_10324aefc");
          }
        }
        else {
          v30 = 0;
// label_10324aefc:
          v50 = &mut v69[v30 * 2] as *mut [u8; 16];
          v60 = &mut (v53 as u64)[v30 * 0x28 + 0x18] as *mut [u8; 16];
          loop {
            v63 = &mut v50[1];
            *v50 = *v60;
            v37 -= 1;
            v50 = v63;
            v60 = &mut v60[2][8] as *mut [u8; 16];
            if !(v37 != 0) {
              break;
            }
          }
        }
        if v72 != 0x1 as *mut [u8; 16] { // branch-flip
          v70 = (v69 as u64) >> 0x20;
          v71 = (v72 as u64) >> 0x20;
          v32 = 0x8000000000000002 as *mut u64;
          v50 = v72;
        }
        else {
          v53 = *v69 as *mut *const ();
          v67 = v69[1];
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x10,8);
          if v86 != core::ptr::null_mut__ { // branch-flip
            v30 = v86 as i64 * 0x28;
            v38 = (v85._8_8_ + 0x10) as *mut i64;
            v68 = 0x4 as *mut i32;
            loop {
              if (v38[1] as *mut *const () == v53 && (v38[2] == v67)) {
                v51 = v38[-1] as *mut *const ();
                v56 = *v38 as *mut ();
                __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsjRfj4QlNGuc_5tools(v12,v56,0,4,8);
                v60 = v12._8_8_;
                v59 = v12._8_8_ as [u8; 8];
                if v12._0_8_ == 1 {
                  /* kuna: unstructured goto to label_10324bc48 */ panic!("kuna: unstructured goto to label_10324bc48");
                }
                v68 = CONCAT44(v105,v18) as *mut i32;
                if v56 != core::ptr::null_mut__ { // branch-flip
                  memcpy(v68,v51,(v56 as i64) << 3);
                }
                else {
                  v56 = core::ptr::null_mut__;
                }
                /* kuna: unstructured goto to label_10324b008 */ panic!("kuna: unstructured goto to label_10324b008");
              }
              v38 = &mut v38[5];
              v30 -= 0x28;
              if !(v30 != 0) {
                break;
              }
            }
            v60 = core::ptr::null_mut__;
            v56 = core::ptr::null_mut__;
          }
          else {
            v56 = core::ptr::null_mut__;
            v60 = core::ptr::null_mut__;
            v68 = 0x4 as *mut i32;
          }
// label_10324b008:
          v32 = v82._8_8_ as *mut u64;
          v30 = v82._8_8_ * 0x18;
          v50 = v60;
          if (v82._8_8_ as u64) <= (0x555555555555555 as *mut u64) {
            /* kuna: unstructured goto to label_10324b034 */ panic!("kuna: unstructured goto to label_10324b034");
          }
          v34 = 0;
          loop {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v34,v30);
            v56 = v41;
            v50 = v60;
// label_10324b034:
            if v30 == 0 {
              v72 = 0x8 as *mut [u8; 16];
              /* kuna: unstructured goto to label_10324b0c4 */ panic!("kuna: unstructured goto to label_10324b0c4");
            }
            v60 = v82._0_8_ as *mut [u8; 16];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v34 = 8;
            v72 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v30,8) as *mut [u8; 16];
            if !(v72 == core::ptr::null_mut__) {
              break;
            }
          }
          if v32 != core::ptr::null_mut__ {
            v52 = v32;
            v63 = v72;
            loop {
              if v30 == 0 {
                break;
              }
              v52 = (v52 as i64 + -1) as *mut u64;
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v60);
              *v63 = v12._0_16_;
              *(v63[1] as *mut u64) = CONCAT44(v105,v18);
              v30 -= 0x18;
              v63 = &mut v63[1][8] as *mut [u8; 16];
              v60 = &mut v60[1][8] as *mut [u8; 16];
              if !(v52 != core::ptr::null_mut__) {
                break;
              }
            }
          }
// label_10324b0c4:
          v70 = (v32 as u64) >> 0x20;
          v71 = (v50 as u64) >> 0x20;
          v69 = v32;
          v66 = v56;
        }
        /* kuna: unstructured goto to label_10324b0d4 */ panic!("kuna: unstructured goto to label_10324b0d4");
      }
    }
    else {
      v59 = 0;
      v40 = 0x1 as *mut *const ();
      v51 = 0x10 as *mut *const ();
// label_10324a8bc:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,8);
      if v30 != 0 {
        v75 = v30 as *mut *const ();
        v76 = core::ptr::null_mut__;
        v51 = core::ptr::null_mut__;
        v13 = v40;
        loop {
          v49 = v51 as u32;
          v61 = ((v49 + 1) as u64) as *mut *const ();
          v53 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCsjRfj4QlNGuc_5tools(v12,v51,0) as *mut *const ();
          v16 = (v16 as u64 & 0xffffffff00000000) as *mut u8;
          v11._0_16_ = ZEXT816(0);
          v21._0_16_ = v11._0_16_; // branch-flip
          v82._0_16_ = v11._0_16_;
          if *((v56 as i64 + 0x20) as *mut u32) != 0 {
            v30 = *((v56 as i64 + 0x20) as *mut u32) as u64 * 0x38;
            v55 = v56 as i64 + 0x28;
            loop {
              v54 = v55 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v11,v55,1);
              v30 -= 0x38;
              v55 = v54;
              if !(v30 != 0) {
                break;
              }
            }
            v30 = v11._0_8_ as i64;
            v36 = v19 as u32;
            v37 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCsjRfj4QlNGuc_5tools(v12,v51,0);
            if v36 <= v49 {
              /* kuna: unstructured goto to label_10324a9d0 */ panic!("kuna: unstructured goto to label_10324a9d0");
            }
            v37 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCsjRfj4QlNGuc_5tools(v12,v49 + 1,0) + !v37;
            if v76 == v13 {
              /* kuna: unstructured goto to label_10324a8e8 */ panic!("kuna: unstructured goto to label_10324a8e8");
            }
          }
          else {
            v37 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCsjRfj4QlNGuc_5tools(v12,v51,0);
            v30 = 0;
// label_10324a9d0:
            v37 = v30 - v37;
            if v76 == v13 {
// label_10324a8e8:
              v51 = v76;
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs3pIKjI4cEDT_11apply_patch(&mut v13);
              v76 = v51;
            }
          }
          v32 = (v75 as i64 + v76 as i64 * 0x10) as *mut u64;
          *v32 = v53 as u64;
          v32[1] = &mut v53[v37 & 0xffffffff] as u64;
          v76 = &mut v76[1];
          v51 = v61;
          if !(v49 != v59 as u32) {
            break;
          }
        }
        v90 = &mut v40[1];
        /* kuna: unstructured goto to label_10324a9f0 */ panic!("kuna: unstructured goto to label_10324a9f0");
      }
// label_10324bc60:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v51);
// label_10324bc6c:
      v23 = &mut v53[1];
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_Formatting_argument_out_of_range_,0x41,0x109691ef8);
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v56);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v59);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
  }
  v11._8_8_ = &mut (*v50)[v59 as i64 * 8] as *mut *const ();
  v11._0_8_ = v50 as *mut *const ();
  v19 = a1;
  v21._0_8_ = 0x14;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1I_4take4TakeINtNtB1I_6copied6CopiedINtNtNtB1M_5slice4iter4IterjEEENCINvNtCsjRfj4QlNGuc_5tools9edit_file18format_match_linesB2K_E0EE9from_iterB3J_(v12,v11);
  a1 = v12._8_8_ as *mut *const ();
  v30 = CONCAT44(v105,v18);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(v11,v12._8_8_,v30,___writing_to_a_String_cannot_failserialization_failedstream_did_not_contain_valid_UTF_8internal_error__entered_unreachable_codetitleurltext__,2);
  if v30 != 0 {
    a3 = &mut a1[8];
    loop {
      if *(&mut a3[-8] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a3 as *mut u64),*(&mut a3[-8] as *mut i64),1);
      }
      a3 = &mut a3[0x18];
      v30 -= 1;
      if !(v30 != 0) {
        break;
      }
    }
  }
  v48 = core::ptr::null_mut__;
  if v12._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v12._0_8_ * 0x18,8);
  }
  v25 = v59 == 0x15;
  if (v59 as u64) <= 0x14 {
// label_10324a70c:
    v12._0_16_ = v11._0_16_;
    v105 = SUB84(v21._0_8_,4);
    v18 = SUB84(v21._0_8_,0);
    v11._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v11._0_8_ = &mut v14 as *mut *const ();
    v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
    v21._0_8_ = &mut v15 as [u8; 8];
    v82._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
    v82._0_8_ = v12 as u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut a0[1][8],0x1093aa0d4,v11);
    *(a0[1] as *mut [u8; 8]) = v59;
    *(a0[3] as *mut u16) = 0x403;
    *a0 = dat_106fe7120;
    if v12._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,v12._0_8_,1);
    }
    if v53 == core::ptr::null_mut__ {
      return;
    }
    v32 = ((v53 as i64) << 3) as *mut u64;
    v48 = v50;
    v34 = 8;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v32,v34);
    return;
  }
  v13 = (v59 as i64 - 0x14) as *mut *const ();
  v12._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as *mut [u8; 16];
  v12._0_8_ = &mut v13 as u64;
  v27 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x1096905b8,0x1093a9d12,v12);
  v33 = v44 as *mut [u8; 16];
  if v27 == 0 {
    /* kuna: unstructured goto to label_10324a70c */ panic!("kuna: unstructured goto to label_10324a70c");
  }
// label_10324bba8:
  v61 = 0x1096918a0 as *mut *const ();
  v4._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_writing_to_a_String_cannot_failserialization_failedstream_did_not_contain_valid_UTF_8internal_error__entered_unreachable_codetitleurltext__,0x1f,v24,0x1096918a0,0x1096905e8);
  v40 = SUB168(v4._0_16_,8);
  v51 = SUB168(v4._0_16_,0);
// label_10324bbcc:
  if (!(v25 as bool) || (v51 == core::ptr::null_mut__)) {
// label_10324bc10:
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v51,v40,0);
// label_10324bc20:
    v12._8_8_ = v75 as *mut [u8; 16];
    v12._0_8_ = v13 as u64;
    v105 = ((v76 as u64) >> 0x20) as u32;
    v18 = v76 as u32;
  }
  else {
// label_10324bbd4:
    v12._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools as *mut [u8; 16];
    v12._0_8_ = &mut v13 as u64;
    v13 = v51;
    v75 = v61;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v17,0x1093a9ebe,v12);
// label_10324b6c0:
    v37 = 0;
    v11._0_8_ = core::ptr::null_mut__;
    v19 = a3;
    v21._0_8_ = a2 as [u8; 8];
    v8._8_8_ = 0;
    v8._0_8_ = a3 as u64;
    v82._0_16_ = v8._0_16_ << 0x40;
    v16 = 0xa0000000a as *mut u8;
    v83 = CONCAT71(v83._1_7_,1) as *mut *const ();
    v84 = (v84 as u64 & 0xffffffffffff0000) as *mut *const ();
    v11._8_8_ = a3;
    loop {
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v12,v21);
      if v12._0_4_ & 1 == 0 {
        if (v84 as u64 & 0x100 == 0 && ((v84 as u64 & 1 != 0 || (v11._8_8_ != v11._0_8_)))) {
          v37 += 1;
        }
        break;
      }
      v11._0_8_ = CONCAT44(v105,v18) as *mut *const ();
      v37 += 1;
      if !(v84._1_1_ != 0x1) {
        break;
      }
    }
    v16 = (v16 as u64 & 0xffffffff00000000) as *mut u8;
    v11._0_16_ = ZEXT816(0);
    v21._0_16_ = v11._0_16_; // branch-flip
    v82._0_16_ = v11._0_16_;
    if *(v48[2] as *mut u32) != 0 {
      v30 = *(v48[2] as *mut u32) as u64 * 0x38;
      loop {
        __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v11,v33,1);
        v30 -= 0x38;
        v33 = &mut v33[3][8] as *mut [u8; 16];
        if !(v30 != 0) {
          break;
        }
      }
      v34 = v11._0_8_ as u64;
    }
    else {
      v34 = 0;
    }
    v65 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCsjRfj4QlNGuc_5tools(a1,v34);
    v40 = (SUB128(v65,0) & 0xffffffff) as *mut *const ();
    if SUB124(v65,8) != 0 {
      v40 = &mut v40[1];
    }
    if v40 != core::ptr::null_mut__ {
      v51 = &mut v40[-1];
      if ((v70 & 0xffffffff) as *mut *const ()) <= &mut v40[-1] {
        v51 = (v70 & 0xffffffff) as *mut *const ();
      }
      if v69 as u64 & 1 == 0 {
        v51 = core::ptr::null_mut__;
      }
      v53 = core::ptr::null_mut__;
      if (0x14 as *mut *const ()) <= v51 {
        v53 = &mut v51[-0x14];
      }
      if v37 <= 1 {
        v37 = 1;
      }
      v61 = &mut v51[v37];
      if CARRY8(v51 as u64,v37) {
        v61 = 0xffffffffffffffff as *mut *const ();
      }
      v51 = &mut v61[0x14];
      if (0xffffffffffffffec as *mut *const ()) <= v61 {
        v51 = 0xffffffffffffffff as *mut *const ();
      }
      if v51 <= v40 {
        v40 = v51;
      }
      v61 = &mut v53[0x50];
      v51 = v61;
      if v40 <= v61 {
        v51 = v40;
      }
      v4._0_16_ = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(v51,v12,0x14);
      v37 = SUB168(v4._0_16_,8);
      v56 = SUB168(v4._0_16_,0);
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsjRfj4QlNGuc_5tools(v11,v37,0,1,1);
      v34 = v11._8_8_ as u64;
      a2 = v11._8_8_ as *mut u8;
      v59 = a0 as [u8; 8];
      if v11._0_4_ & 1 != 0 {
        /* kuna: unstructured goto to label_10324bc54 */ panic!("kuna: unstructured goto to label_10324bc54");
      }
      v59 = v21._0_8_;
      if v37 != 0 {
        memcpy(v21._0_8_ as *mut (),v56,v37);
      }
      if v34 as *mut u8 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v34,1);
      }
      v13 = core::ptr::null_mut__;
      v75 = 0x1 as *mut *const ();
      v76 = core::ptr::null_mut__;
      if v40 <= v53 {
// label_10324ba28:
        if v61 < v40 {
          v23 = &mut v40[-(v51 as i64)];
          v12._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as *mut [u8; 16];
          v12._0_8_ = &mut v23 as u64;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x1093aa149,v12);
          v34 = v11._8_8_ as u64;
          __RNvNtCsjRfj4QlNGuc_5tools9edit_file25append_stale_excerpt_text(&mut v13,v11._8_8_,v21._0_8_);
          if v11._0_8_ != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v11._0_8_,1);
          }
        }
        v12._8_8_ = v75 as *mut [u8; 16];
        v12._0_8_ = v13 as u64;
        v53 = v76;
        /* kuna: unstructured goto to label_10324bad0 */ panic!("kuna: unstructured goto to label_10324bad0");
      }
      if v37 >> 0x10 == 0 {
        loop {
          if (v76 != core::ptr::null_mut__ && (__RNvNtCsjRfj4QlNGuc_5tools9edit_file25append_stale_excerpt_text(&mut v13,0x107e8829d,1) == 0)) {
            /* kuna: unstructured goto to label_10324bc20 */ panic!("kuna: unstructured goto to label_10324bc20");
          }
          v1 = &mut v53[1];
          v11._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v11._0_8_ = &mut v23 as *mut *const ();
          v9._2_6_ = v19._2_6_;
          v9._0_2_ = SUB162(v4._0_16_,8);
          v9._8_8_ = 0;
          v21._0_16_ = v9._0_16_ << 0x40;
          v23 = v1;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x107e8840d,v11);
          v34 = v12._0_8_;
          v35 = v12._8_8_ as u64;
          v37 = __RNvNtCsjRfj4QlNGuc_5tools9edit_file25append_stale_excerpt_text(&mut v13,v12._8_8_,CONCAT44(v105,v18));
          if v37 & 1 == 0 {
// label_10324bad8:
            v12._8_8_ = v75 as *mut [u8; 16];
            v12._0_8_ = v13 as u64;
            v105 = ((v76 as u64) >> 0x20) as u32;
            v18 = v76 as u32;
            if v34 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v34,1);
            }
            /* kuna: unstructured goto to label_10324bb00 */ panic!("kuna: unstructured goto to label_10324bb00");
          }
          v30 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCsjRfj4QlNGuc_5tools(a1,v53,0);
          __RNvMs9_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_9BTreeNodeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB7_9allocator12ArcAllocatorE12summary_withCsjRfj4QlNGuc_5tools(v11,&mut v48[1],1);
          v37 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCsjRfj4QlNGuc_5tools(a1,v53,0);
          if (v19 as u32) <= (v53 as u32) { // branch-flip
            v37 = v11._0_8_ as i64 - v37;
          }
          else {
            v37 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCsjRfj4QlNGuc_5tools(a1,v53 as u32 + 1,0) + !v37;
          }
          v5._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27checked_char_boundary_rangeCsjRfj4QlNGuc_5tools(a1,v30,v30 + (v37 & 0xffffffff),0x109691ee0);
          v53 = SUB168(v5._0_16_,0);
          v23 = v53;
          v12._0_16_ = __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB7_9allocator12ArcAllocatorE14parent_trackerCsjRfj4QlNGuc_5tools(a1);
          v106 = 0;
          v105 = ((a1 as u64) >> 0x20) as u32;
          v18 = a1 as u32;
          __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECsjRfj4QlNGuc_5tools(v12,&mut v23,1);
          memcpy(v11,v12,0x1a0);
          v101 = v53;
          v102 = SUB168(v5._0_16_,8);
          v103 = v53;
          loop {
            v5._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCsjRfj4QlNGuc_5tools(v11);
            if SUB168(v5._0_16_,0) == 0 {
              break;
            }
            if __RNvNtCsjRfj4QlNGuc_5tools9edit_file25append_stale_excerpt_text(&mut v13,SUB168(v5._0_16_,0),SUB168(v5._0_16_,8)) & 1 == 0 {
              /* kuna: unstructured goto to label_10324bad8 */ panic!("kuna: unstructured goto to label_10324bad8");
            }
          }
          if v34 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v34,1);
          }
          v53 = v1;
          if !(v1 < v51) {
            break;
          }
        }
        /* kuna: unstructured goto to label_10324ba28 */ panic!("kuna: unstructured goto to label_10324ba28");
      }
      /* kuna: unstructured goto to label_10324bc6c */ panic!("kuna: unstructured goto to label_10324bc6c");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut u64;
    if v31 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
    }
    *v31 = CONCAT17(dat_107e88405,dat_107e883fe);
    *((v31 as i64 + 7) as *mut u64) = CONCAT71(dat_107e88406,dat_107e88405);
    v53 = 0xf as *mut *const ();
    v12._8_8_ = v31 as *mut [u8; 16];
    v12._0_8_ = 0xf;
    v73 = a0;
// label_10324bad0:
    v105 = ((v53 as u64) >> 0x20) as u32;
    v18 = v53 as u32;
  }
// label_10324bb00:
  v11._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v11._0_8_ = &mut v14 as *mut *const ();
  v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v21._0_8_ = &mut v15 as [u8; 8];
  v82._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
  v82._0_8_ = &mut v17 as u64;
  v16 = v12;
  v83 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v73[1][8],0x1093aa003,v11);
  if v12._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,v12._0_8_,1);
  }
  *(v73[1] as *mut *mut [u8; 16]) = v72;
  *(v73[3] as *mut u16) = 0x302;
  *v73 = dat_106fe7120;
  if v17 == core::ptr::null_mut__ {
    return;
  }
  v34 = 1;
  v48 = v80;
  v32 = v17;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v32,v34);
  return;
// label_10324b36c:
  v39 = &mut v47[2];
  if v12[8] != v105 as u8 {
    /* kuna: unstructured goto to label_10324b324 */ panic!("kuna: unstructured goto to label_10324b324");
  }
  if v12[8] & 1 != 0 {
    /* kuna: unstructured goto to label_10324b324 */ panic!("kuna: unstructured goto to label_10324b324");
  }
  v26 = v12._0_8_ & 0xffffffff != 0;
  v42 = v26 as u64;
  v48 = ((v12._0_8_ & 0xffffffff) - v104 as u64) as *mut [u8; 16];
  if !v26 {
    v48 = (((v12._0_8_ as u64) >> 0x20) - v18 as u64) as *mut [u8; 16];
  }
  if v46 == 2 {
    v39 = &mut v47[2];
    v46 = v42;
    v72 = v48;
    /* kuna: unstructured goto to label_10324b324 */ panic!("kuna: unstructured goto to label_10324b324");
  }
  if !(v46 == v42 && v72 == v48) {
    /* kuna: unstructured goto to label_10324b3e4 */ panic!("kuna: unstructured goto to label_10324b3e4");
  }
  /* kuna: unstructured goto to label_10324b324 */ panic!("kuna: unstructured goto to label_10324b324");
// label_10324b3e4:
  v64._8_8_ = 1;
  v64._0_8_ = 1;
  *a0 = v64._0_16_;
  *(a0[1] as *mut u64) = v29;
  *(&mut a0[1][8] as *mut *mut [u8; 16]) = v33;
  *(a0[2] as *mut u64) = v43;
  *(&mut a0[2][8] as *mut *mut [u8; 16]) = v50;
  *(a0[3] as *mut *mut *const ()) = v53;
  *(&mut a0[3][8] as *mut u64) = v67;
  a0[4][0] = 1;
  if v13 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v13,1);
  }
  if v37 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v37 << 3,4);
  }
  if v81 != 0 {
    v31 = &mut (*v80)[8] as *mut u64;
    v37 = v81;
    loop {
      if *(*(&mut v31[-1] as *mut [u8; 16]) as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v31,*(*(&mut v31[-1] as *mut [u8; 16]) as *mut i64),1);
      }
      v31 = &mut v31[3];
      v37 -= 1;
      if !(v37 != 0) {
        break;
      }
    }
  }
  if v17 == core::ptr::null_mut__ {
    return;
  }
  v32 = (v17 as i64 * 0x18) as *mut u64;
  v48 = v80;
  v34 = 8;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v32,v34);
  return;
}
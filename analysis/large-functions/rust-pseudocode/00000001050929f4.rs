// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1050929f4
// Symbol: __RNvNtCsd3o7nXBhynO_6thread7comment20file_comment_context
// Demangled: thread::comment::file_comment_context

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread7comment20file_comment_context(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: i64, mut a3: u64)
{
  let mut v1: *mut *mut *mut *mut *mut *mut u64; // stack - 0x238 | x10 | x9
  let mut v2: *mut *mut *mut *mut *mut *mut u64; // x28
  let mut v3: u32; // tmp
  let mut v4: [u8; 16]; // q1 | stack - 0x138 | stack - 0x140 | x1:x0 | x8
  let mut v5: [u8; 16]; // q0 | stack - 0x128 | stack - 0x130 | x8
  let mut v6: bool; // tmp
  let mut v7: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x210 | stack - 0xa8 | x10 | x23 | x8 | x9
  let mut v8: *mut *const (); // stack - 0x258 | stack - 0x278 | stack - 0xb0 | x0 | x23 | x8
  let mut v9: u64; // stack - 0xc8 | x1 | x20
  let mut v10: u64; // stack - 0x158 | stack - 0x1bc | w8
  let mut v11: [u8; 16]; // q0 | stack - 0xd0 | x1 | x20 | x8
  let mut v12: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x188 | stack - 0x200 | stack - 0x88 | x0 | x1 | x21 | x24 | x8
  let mut v13: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1a8 | stack - 0xf8 | x1 | x19 | x24 | x8 | x9
  let mut v14: *mut *mut *mut *mut *mut *mut u64; // stack - 0x168 | stack - 0x280 | stack - 0x290 | stack - 0xb8 | stack - 0xf0 | x1 | x10 | x19 | x20 | x21 | x24 | x26 | x28 | x8
  let mut v15: i64; // stack - 0x140 | x8
  let mut v16: u32; // stack - 0xdc | w8
  let mut v17: i64; // stack - 0xd8 | x9
  let mut v18: i64; // stack - 0x128 | x8
  let mut v19: *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x110 | x1
  let mut v20: bool; // cy | tmpcy | w8 | w9
  let mut v21: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x178 | stack - 0x188 | stack - 0x1a8 | stack - 0x200 | stack - 0x248 | stack - 0x88 | stack - 0xa8 | stack - 0xf8 | x0 | x1 | x24 | x8 | x9
  let mut v22: *mut (); // stack - 0x1f8 | stack - 0x218 | x0 | x23
  let mut v23: *mut *const (); // stack - 0x258 | stack - 0x278 | stack - 0xb0 | x0 | x1 | x23 | x8
  let mut v24: u64; // stack - 0x78 | x1 | x11 | x13 | x16 | x2 | x22 | x23 | x8 | x9
  let mut v25: u64; // x1 | x11 | x13 | x8 | x9
  let mut v26: *mut *mut *mut *mut *mut *mut u64; // stack - 0x290 | stack - 0xb8 | x1 | x20 | x24 | x8
  let mut v27: bool; // w9
  let mut v28: *mut i64; // stack - 0x1d8 | x8 | x9
  let mut v29: u64; // x10 | x3
  let mut v30: *mut *mut *mut *mut *mut *mut u64; // stack - 0x1e8 | x10 | x19 | x20 | x9
  let mut v31: *mut *mut *mut *mut *mut *mut u64; // stack - 0x168 | stack - 0x280 | stack - 0xb8 | stack - 0xf0 | x10 | x21 | x28 | x8
  let mut v32: i64; // stack - 0x240 | x1 | x11 | x13 | x15 | x21 | x8 | x9
  let mut v33: *mut u64; // x11 | x12 | x13 | x14
  let mut v34: *mut *mut *mut *mut *mut *mut u64; // stack - 0x1a0 | x11 | x21
  let mut v35: i64; // stack - 0x130 | x12 | x13 | x20 | x26 | x8
  let mut v36: *mut *const (); // stack - 0x278 | stack - 0x80 | stack - 0xb0 | stack - 0xb8 | x0 | x10 | x12 | x19 | x20 | x21 | x26
  let mut v37: i64; // stack - 0x1f0 | x1 | x10 | x12 | x15 | x19 | x9
  let mut v38: i64; // x13
  let mut v39: i64; // x14
  let mut v40: *mut *mut *mut *mut *mut *mut u64; // x19 | x27 | x9
  let mut v41: *mut *mut *mut *mut *mut *mut u64; // stack - 0x148 | stack - 0x1b8 | stack - 0x1c8 | stack - 0x1e8 | stack - 0x238 | stack - 0xb8 | stack - 0xf0 | x10 | x19 | x20 | x23 | x8 | x9
  let mut v42: *mut *mut *mut *mut *mut *mut u64; // stack - 0x1e8 | x20 | x23 | x24 | x8
  let mut v43: *mut *mut *mut *mut *mut *mut u64; // stack - 0x100 | stack - 0x150 | stack - 0x1d0 | stack - 0x1e8 | stack - 0xb8 | x19 | x20 | x21 | x22 | x24 | x26 | x27 | x8 | x9
  let mut v44: [u8; 8]; // stack - 0x100 | stack - 0x110 | stack - 0x118 | stack - 0x218 | stack - 0x250 | x11 | x20 | x21 | x22 | x23 | x9
  let mut v45: *mut i64; // stack - 0x1b0 | x15 | x22 | x9
  let mut v46: *mut *const (); // stack - 0x220 | stack - 0xb0 | x0 | x22 | x8
  let mut v47: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x178 | stack - 0xf8 | x19 | x24 | x9
  let mut v48: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x178 | stack - 0x1a8 | stack - 0x210 | stack - 0x248 | stack - 0x270 | stack - 0x88 | stack - 0xa8 | stack - 0xf8 | x1 | x21 | x23 | x24 | x8 | x9
  let mut v49: *mut *mut *mut *mut *mut *mut u64; // stack - 0x148 | stack - 0x1c8 | x10 | x12 | x24 | x28 | x8 | x9
  let mut v50: *mut *mut *mut *mut *mut *mut u64; // x24
  let mut v51: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x188 | stack - 0x200 | stack - 0x208 | stack - 0x88 | x0 | x24 | x25 | x8 | x9
  let mut v52: *mut *mut *mut *mut *mut *mut u64; // stack - 0x268 | x25 | x26 | x27
  let mut v53: *mut *mut *mut *mut *mut *mut u64; // x27
  let mut v54: *mut *mut *mut *mut *mut *mut u64; // x19 | x27 | x8 | x9
  let mut v55: *mut *mut *mut *mut *mut *mut u64; // stack - 0x168 | stack - 0xb8 | stack - 0xf0 | x10 | x12 | x28
  let mut v56: *mut *const (); // stack - 0x210 | stack - 0x288 | stack - 0xb0 | x0 | x9
  let mut v57: *mut *const (); // stack - 0x278 | stack - 0xb0 | x0 | x23
  let mut v58: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x270 | stack - 0xa8 | x8 | x9
  let mut v59: *mut *const (); // stack - 0x220 | stack - 0xb0 | x0 | x22
  let mut v60: *mut (); // stack - 0x218 | x0 | x8
  let mut v61: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x210 | stack - 0xa8 | x23 | x8 | x9
  let mut v62: *mut *mut *mut *mut *mut *mut u64; // stack - 0x150 | stack - 0x1d0 | x8 | x9
  let mut v63: *mut *mut *mut *mut *mut *mut u64; // stack - 0x148 | stack - 0x1c8 | x8 | x9
  let mut v64: u32; // stack - 0x158 | stack - 0x1bc | w8
  let mut v65: *mut *mut *mut *mut *mut *mut u64; // stack - 0x148 | stack - 0x1b8 | stack - 0x1c8 | stack - 0x1e8 | stack - 0x238 | x10 | x20 | x23 | x8 | x9
  let mut v66: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1a8 | stack - 0xf8 | x1 | x24 | x8 | x9
  let mut v67: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x188 | stack - 0x200 | stack - 0x88 | x0 | x24 | x25 | x8 | x9
  let mut v68: u64; // stack - 0x170 | x8
  let mut v69: i64; // stack - 0x160 | x10 | x8
  let mut v70: *mut *mut *mut *mut *mut *mut u64; // stack - 0x150 | stack - 0x1d0 | x9
  let mut v71: *mut *mut *mut *mut *mut *mut u64; // stack - 0x148 | stack - 0x1c8 | x8
  let mut v72: i64; // stack - 0x138 | x8
  let mut v73: i64; // stack - 0x130 | x20 | x26 | x8
  let mut v74: i64; // d0 | stack - 0x120 | x8
  let mut v75: [u8; 8]; // q0 | ram 0x106fe71c0 | stack - 0x118 | stack - 0x250 | x20 | x21 | x22 | x23 | x8 | x9
  let mut v76: *mut (); // q1 | stack - 0x108 | stack - 0x218 | x0 | x8
  let mut v77: *mut *mut *mut *mut *mut *mut u64; // stack - 0x100 | x20 | x22 | x8
  let mut v78: *mut *mut *mut *mut *mut *mut u64; // stack - 0x168 | stack - 0xb8 | stack - 0xf0 | x10 | x20 | x28
  let mut v79: u64; // stack - 0xe8
  let mut v80: u64; // stack - 0x78 | stack - 0xc0 | x21 | x8
  let mut v81: *mut *const (); // stack - 0x210 | stack - 0x220 | stack - 0x258 | stack - 0x278 | stack - 0x288 | stack - 0xb0 | x0 | x10 | x19 | x20 | x21 | x22 | x23 | x8 | x9
  let mut v82: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x210 | stack - 0x248 | stack - 0x270 | stack - 0xa8 | x1 | x23 | x24 | x3 | x8 | x9
  let mut v83: *mut *const (); // stack - 0xa0
  let mut v84: *mut u8; // stack - 0x98 | x20
  let mut v85: *mut *const (); // stack - 0x90
  let mut v86: *mut *mut *mut *mut *mut *mut u64; // stack - 0x80 | stack - 0xb8 | x22 | x26
  let mut v87: u64; // stack - 0x78 | stack - 0xc0 | x23 | x8
  
  if a2 != 2 { // branch-flip
    v4._0_16_ = __RNvMs7_Cs4f27QHmVCtk_11comment_setNtB5_10TargetMeta19selected_byte_range(&mut v10,a1);
    v37 = SUB168(v4._0_16_,8);
    v22 = SUB168(v4._0_16_,0);
    v64 = v10 as u32;
    a3 = 0x1000;
    v62 = v70;
    v63 = v71;
    v25 = *((a1 as i64 + 0x50) as *mut u64);
    v32 = v37;
    if v25 == 0 {
      /* kuna: unstructured goto to label_105092a7c */ panic!("kuna: unstructured goto to label_105092a7c");
    }
// label_105092a3c:
    v37 = v32;
    if 4 <= v25 { // branch-flip
      v32 = 0;
      v35 = 0;
      v38 = 0;
      v39 = 0;
      v29 = v25 & 0xfffffffffffffffc;
      v45 = (*((a1 as i64 + 0x48) as *mut i64) + 200) as *mut i64;
      v24 = v25 & 0xfffffffffffffffc;
      loop {
        v22 = v45[-9] as *mut ();
        v37 = *v45;
        v32 = v45[-0x12] + v32;
        v35 = v22 as i64 + v35;
        v38 = v37 + v38;
        v39 = v45[9] + v39;
        v45 = &mut v45[0x24];
        v24 -= 4;
        if !(v24 != 0) {
          break;
        }
      }
      v32 = v39 + v38 + v35 + v32;
      if v25 != v29 {
        /* kuna: unstructured goto to label_105092ae0 */ panic!("kuna: unstructured goto to label_105092ae0");
      }
    }
    else {
      v29 = 0;
      v32 = 0;
// label_105092ae0:
      v35 = v25 - v29;
      v45 = (*((a1 as i64 + 0x48) as *mut i64) + v29 * 0x48 + 0x38) as *mut i64;
      loop {
        v28 = &mut v45[9];
        v32 = *v45 + v32;
        v35 -= 1;
        v45 = v28;
        if !(v35 != 0) {
          break;
        }
      }
    }
  }
  else {
    v64 = 0;
    v10 = 0;
    v25 = *((a1 as i64 + 0x50) as *mut u64);
    v37 = 2;
    v22 = a1;
    v32 = 2;
    if v25 != 0 {
      /* kuna: unstructured goto to label_105092a3c */ panic!("kuna: unstructured goto to label_105092a3c");
    }
// label_105092a7c:
    v32 = 0;
  }
  v1 = (v32 + (v25 - (v25 != 0))) as *mut *mut *mut *mut *mut *mut u64;
  v41 = v63;
  v44 = v62 as [u8; 8];
  if v64 & 1 == 0 {
    v44 = 0;
    v41 = v1;
  }
  v25 = a3 - (v41 as i64 - v44 as i64);
  if ((v41 as i64 - v44 as i64) as u64) <= a3 {
    v54 = (v25 >> 1) as *mut *mut *mut *mut *mut *mut u64;
    v30 = core::ptr::null_mut__;
    if v54 <= (v44 as u64) {
      v30 = (v44 as i64 - v54 as i64) as *mut *mut *mut *mut *mut *mut u64;
    }
    v25 = (v25 - v44 as i64) + v30 as i64;
    v54 = (v41 as i64 + v25) as *mut *mut *mut *mut *mut *mut u64;
    if CARRY8(v41 as u64,v25) {
      v54 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64;
    }
    v41 = v1;
    if v54 <= v1 {
      v41 = v54;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v22,v37);
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v21 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10509402c */ panic!("kuna: unstructured goto to label_10509402c");
    }
    if *((a1 as i64 + 0x50) as *mut i64) != 0 {
      v37 = 0;
      v35 = *((a1 as i64 + 0x50) as *mut i64) * 0x48;
      v33 = (*((a1 as i64 + 0x48) as *mut i64) + 0x38) as *mut u64;
      v32 = v35;
      loop {
        v25 = *v33;
        if v30 <= ((v37 + v25) as *mut *mut *mut *mut *mut *mut u64) {
          v24 = v30 as i64 - v37;
          if v24 == 0 {
            /* kuna: unstructured goto to label_105092d08 */ panic!("kuna: unstructured goto to label_105092d08");
          }
          /* kuna: unstructured goto to label_105092c78 */ panic!("kuna: unstructured goto to label_105092c78");
        }
        v37 = ((v37 + v25) as *mut *mut *mut *mut *mut *mut u64) as i64 + 1;
        v33 = &mut v33[9];
        v32 -= 0x48;
        if !(v32 != 0) {
          break;
        }
      }
      /* kuna: unstructured goto to label_105092d10 */ panic!("kuna: unstructured goto to label_105092d10");
    }
    /* kuna: unstructured goto to label_105092d98 */ panic!("kuna: unstructured goto to label_105092d98");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v22,v37);
  v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut *mut *mut *mut *mut *mut *mut u64;
  if v21 == core::ptr::null_mut__ {
// label_105094020:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_10509402c:
    v65 = v41;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_105094038:
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v66,v55,0,v65,0x1098a9b78);
// label_105094054:
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v66,v55,v52,v55,0x1098a9ba8);
// label_105094070:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v44);
    v36 = v52 as *mut *const ();
// label_105094080:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v55);
// label_10509408c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v36);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v36); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  a3 >>= 1;
  v54 = (v44 as i64 + a3) as *mut *mut *mut *mut *mut *mut u64;
  if *((a1 as i64 + 0x50) as *mut i64) != 0 {
    v36 = core::ptr::null_mut__;
    v32 = *((a1 as i64 + 0x50) as *mut i64) * 0x48;
    v33 = (*((a1 as i64 + 0x48) as *mut i64) + 0x38) as *mut u64;
    v37 = v32;
    loop {
      v25 = *v33;
      if v54 <= &mut v36[v25] {
        v24 = v54 as i64 - v36 as i64;
        if v24 == 0 {
          /* kuna: unstructured goto to label_105092c94 */ panic!("kuna: unstructured goto to label_105092c94");
        }
        /* kuna: unstructured goto to label_105092c3c */ panic!("kuna: unstructured goto to label_105092c3c");
      }
      v36 = (&mut v36[v25] as i64 + 1) as *mut *const ();
      v33 = &mut v33[9];
      v37 -= 0x48;
      if !(v37 != 0) {
        break;
      }
    }
    /* kuna: unstructured goto to label_105092c9c */ panic!("kuna: unstructured goto to label_105092c9c");
  }
  v30 = (v41 as i64 - a3) as *mut *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_105092d80 */ panic!("kuna: unstructured goto to label_105092d80");
// label_105092c78:
  loop {
    if v25 <= v24 { // branch-flip
      if v25 == v24 {
        /* kuna: unstructured goto to label_105092d0c */ panic!("kuna: unstructured goto to label_105092d0c");
      }
    }
    else if 0xc0 <= *((v33[-1] + v24) as *mut u8) {
      v25 = v24;
      /* kuna: unstructured goto to label_105092d0c */ panic!("kuna: unstructured goto to label_105092d0c");
    }
    v20 = v24 != 0xffffffffffffffff;
    v24 += 1;
    if !(v20) {
      break;
    }
  }
// label_105092d08:
  v25 = 0;
// label_105092d0c:
  v30 = (v37 + v25) as *mut *mut *mut *mut *mut *mut u64;
// label_105092d10:
  v36 = core::ptr::null_mut__;
  v33 = (*((a1 as i64 + 0x48) as *mut i64) + 0x38) as *mut u64;
  loop {
    v25 = *v33;
    if v41 <= &mut v36[v25] {
      v24 = v41 as i64 - v36 as i64;
      if v24 == 0 {
        /* kuna: unstructured goto to label_105092d90 */ panic!("kuna: unstructured goto to label_105092d90");
      }
      /* kuna: unstructured goto to label_105092d5c */ panic!("kuna: unstructured goto to label_105092d5c");
    }
    v36 = (&mut v36[v25] as i64 + 1) as *mut *const ();
    v33 = &mut v33[9];
    v35 -= 0x48;
    if !(v35 != 0) {
      break;
    }
  }
  /* kuna: unstructured goto to label_105092d98 */ panic!("kuna: unstructured goto to label_105092d98");
// label_105092d5c:
  loop {
    if v25 <= v24 { // branch-flip
      if v25 == v24 {
        /* kuna: unstructured goto to label_105092d94 */ panic!("kuna: unstructured goto to label_105092d94");
      }
    }
    else if 0xc0 <= *((v33[-1] + v24) as *mut u8) {
      v25 = v24;
      /* kuna: unstructured goto to label_105092d94 */ panic!("kuna: unstructured goto to label_105092d94");
    }
    v24 -= 1;
    if !(v24 != 0) {
      break;
    }
  }
// label_105092d90:
  v25 = 0;
// label_105092d94:
  v41 = &mut v36[v25] as *mut *mut *mut *mut *mut *mut u64;
// label_105092d98:
  *v21 = v30;
  v21[1] = v41;
  v51 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_105092da0 */ panic!("kuna: unstructured goto to label_105092da0");
// label_105092c3c:
  loop {
    if v25 <= v24 { // branch-flip
      if v25 == v24 {
        /* kuna: unstructured goto to label_105092c98 */ panic!("kuna: unstructured goto to label_105092c98");
      }
    }
    else if 0xc0 <= *((v33[-1] + v24) as *mut u8) {
      v25 = v24;
      /* kuna: unstructured goto to label_105092c98 */ panic!("kuna: unstructured goto to label_105092c98");
    }
    v24 -= 1;
    if !(v24 != 0) {
      break;
    }
  }
// label_105092c94:
  v25 = 0;
// label_105092c98:
  v54 = &mut v36[v25] as *mut *mut *mut *mut *mut *mut u64;
// label_105092c9c:
  v37 = 0;
  v30 = (v41 as i64 - a3) as *mut *mut *mut *mut *mut *mut u64;
  v33 = (*((a1 as i64 + 0x48) as *mut i64) + 0x38) as *mut u64;
  loop {
    v25 = *v33;
    if v30 <= ((v37 + v25) as *mut *mut *mut *mut *mut *mut u64) {
      v24 = v30 as i64 - v37;
      if v24 == 0 {
        /* kuna: unstructured goto to label_105092d78 */ panic!("kuna: unstructured goto to label_105092d78");
      }
      /* kuna: unstructured goto to label_105092cec */ panic!("kuna: unstructured goto to label_105092cec");
    }
    v37 = ((v37 + v25) as *mut *mut *mut *mut *mut *mut u64) as i64 + 1;
    v33 = &mut v33[9];
    v32 -= 0x48;
    if !(v32 != 0) {
      break;
    }
  }
  /* kuna: unstructured goto to label_105092d80 */ panic!("kuna: unstructured goto to label_105092d80");
// label_105092cec:
  loop {
    if v25 <= v24 { // branch-flip
      if v25 == v24 {
        /* kuna: unstructured goto to label_105092d7c */ panic!("kuna: unstructured goto to label_105092d7c");
      }
    }
    else if 0xc0 <= *((v33[-1] + v24) as *mut u8) {
      v30 = (v37 + v24) as *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_105092d80 */ panic!("kuna: unstructured goto to label_105092d80");
    }
    v20 = v24 != 0xffffffffffffffff;
    v24 += 1;
    if !(v20) {
      break;
    }
  }
// label_105092d78:
  v25 = 0;
// label_105092d7c:
  v30 = (v37 + v25) as *mut *mut *mut *mut *mut *mut u64;
// label_105092d80:
  *v21 = v44 as *mut *mut *mut *mut *mut *mut u64;
  v21[1] = v54;
  v51 = 0x2 as *mut *mut *mut *mut *mut *mut *mut u64;
  v21[2] = v30;
  v21[3] = v41;
// label_105092da0:
  v15 = 0;
  v72 = 1;
  v73 = 0;
  v18 = 0;
  v74 = 1;
  v75._0_16_ = dat_106fe71c0;
  if v64 & 1 != 0 {
    __RNvNtCsd3o7nXBhynO_6thread7comment21file_comment_position(v11,a1,v62);
    __RNvNtCsd3o7nXBhynO_6thread7comment21file_comment_position(&mut v12,a1,v63);
    v81 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v83 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v14 = v11 as *mut *mut *mut *mut *mut *mut u64;
    v82 = &mut v12 as *mut *mut *mut *mut *mut *mut *mut u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v13,0x10940562e,&mut v14);
    if v12 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v12,1);
    }
    if v11._0_8_ as *mut *mut *mut *mut *mut *mut u64 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_,1);
    }
    v41 = v78;
    v47 = v13;
    __RNvMNtCsd3o7nXBhynO_6thread7commentNtB2_18FileCommentContext11push_marker(&mut v15,a2 == 0,v78,v79);
    if v47 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v47,1);
    }
  }
  if *v21 != core::ptr::null_mut__ {
    v86 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v12 = v21;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v14,0x1094056a0,&mut v12);
    v36 = v81;
    v41 = v14;
    __RNvMNtCsd3o7nXBhynO_6thread7commentNtB2_18FileCommentContext11push_marker(&mut v15,a2 == 0,v81,v82);
    if v41 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
    }
  }
  v37 = 0;
  v32 = v51 as i64 * 0x10;
  v52 = v53;
  v67 = v21;
  loop {
    if v37 != 0 {
      v11._0_8_ = *v67 as i64 - v21[v37 * 2 + -1] as i64;
      v86 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v12 = v11 as *mut *mut *mut *mut *mut *mut *mut u64;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v14,0x1094056c0,&mut v12);
      v36 = v81;
      v41 = v14;
      __RNvMNtCsd3o7nXBhynO_6thread7commentNtB2_18FileCommentContext11push_marker(&mut v15,a2 == 0,v81,v82);
      if v41 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
      }
    }
    if *((a1 as i64 + 0x50) as *mut i64) != 0 {
      v41 = core::ptr::null_mut__;
      v45 = *((a1 as i64 + 0x48) as *mut *mut i64);
      v28 = &mut v45[*((a1 as i64 + 0x50) as *mut i64) * 9];
      loop {
        v16 = *(&mut ___[*v45 * 4] as *mut u32);
        v54 = v45[7] as *mut *mut *mut *mut *mut *mut u64;
        v3 = *((v45 as i64 + 0x44) as *mut u32) - *(&mut v45[8] as *mut u32);
        v68 = v3 as u64;
        if *(&mut v45[8] as *mut u32) <= *((v45 as i64 + 0x44) as *mut u32) && v3 != 0 {
          v69 = 0;
          v40 = core::ptr::null_mut__;
          v20 = 0;
          v47 = v45[6] as *mut *mut *mut *mut *mut *mut *mut u64;
          v30 = v41;
          v44 = core::ptr::null_mut__ as [u8; 8];
          loop {
            if v20 {
              break;
            }
            loop {
              if v54 < v40 {
// label_105093144:
                v20 = 1;
                v43 = v54;
                v34 = v44 as *mut *mut *mut *mut *mut *mut u64;
                /* kuna: unstructured goto to label_105093148 */ panic!("kuna: unstructured goto to label_105093148");
              }
              if 0x10 <= ((v54 as i64 - v40 as i64) as u64) { // branch-flip
                v4._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(10,(v47 as i64 + v40 as i64) as *mut *const (),v54 as i64 - v40 as i64);
                v25 = SUB168(v4._0_16_,8);
                if SUB168(v4._0_16_,0) != 1 {
// label_105093138:
                  v40 = v54;
                  /* kuna: unstructured goto to label_105093144 */ panic!("kuna: unstructured goto to label_105093144");
                }
              }
              else {
                v25 = 0;
                if v54 == v40 {
                  /* kuna: unstructured goto to label_105093138 */ panic!("kuna: unstructured goto to label_105093138");
                }
                while ((v47 as i64 + v40 as i64) as *mut *const ())[v25] != 10 {
                  v25 += 1;
                  if v54 as i64 - v40 as i64 == v25 {
                    /* kuna: unstructured goto to label_105093138 */ panic!("kuna: unstructured goto to label_105093138");
                  }
                }
              }
              v43 = (v40 as i64 + v25) as *mut *mut *mut *mut *mut *mut u64;
              v40 = (v43 as i64 + 1) as *mut *mut *mut *mut *mut *mut u64;
              if !((v54 <= v43 || (*((v47 as i64 + v43 as i64) as *mut u8) != b'\n'))) {
                break;
              }
            }
            v20 = 0;
            v34 = (v43 as i64 + 1) as *mut *mut *mut *mut *mut *mut u64;
// label_105093148:
            v31 = v67[1];
            if v31 <= v30 {
              /* kuna: unstructured goto to label_105092f9c */ panic!("kuna: unstructured goto to label_105092f9c");
            }
            v25 = v43 as i64 - v44 as i64;
            v26 = *v67;
            v42 = v30;
            if v30 <= v26 {
              v42 = v26;
            }
            v49 = (v30 as i64 + v25) as *mut *mut *mut *mut *mut *mut u64;
            if v31 <= ((v30 as i64 + v25) as *mut *mut *mut *mut *mut *mut u64) {
              v49 = v31;
            }
            if (v42 < v49 || ((v43 as [u8; 8] == v44 && (v26 <= v30)))) {
              v36 = (v47 as i64 + v44 as i64) as *mut *const ();
              v24 = v42 as i64 - v30 as i64;
              v29 = v49 as i64 - v30 as i64;
              if (v25 < v29 || v29 < v24 || ((v24 != v25 && (((v30 < v26 && ((v36[v24] as u8) <= 0xbf)) || ((v29 != v25 && ((v36[v29] as u8) <= 0xbf)))))))) {
                __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v36,v25,v24,v29,0x1098a9b60);
                v65 = v30;
                v55 = v49;
// label_105093fe8:
                __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v66,v55,v65,v52,0x1098a9bc0);
// label_105094004:
                __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v66,v55,v65,v52,0x1098a9b90);
                v41 = v65;
                /* kuna: unstructured goto to label_105094020 */ panic!("kuna: unstructured goto to label_105094020");
              }
              v55 = (v29 - v24) as *mut *mut *mut *mut *mut *mut u64;
              v66 = &mut v36[v24] as *mut *mut *mut *mut *mut *mut *mut u64;
              v17 = v69 + *(&mut v45[8] as *mut u32) as u64;
              v13 = v66;
              v78 = v55;
              if v26 <= v30 { // branch-flip
                v14 = &mut v16 as *mut *mut *mut *mut *mut u64;
                v82 = &mut v17 as *mut i64;
                v81 = __RNvXsk_NtCs8Mbv00yxnRz_4core3fmtcNtB5_7Display3fmt;
                v83 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x1090e8d38,&mut v14);
                v11._8_8_ = v86 as u64;
                v11._0_8_ = v12 as u64;
              }
              else {
                v11._0_8_ = v24 + 1;
                v14 = &mut v16 as *mut *mut *mut *mut *mut u64;
                v82 = &mut v17 as *mut i64;
                v81 = __RNvXsk_NtCs8Mbv00yxnRz_4core3fmtcNtB5_7Display3fmt;
                v84 = v11;
                v83 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                v85 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x1090e8d43,&mut v14);
                v11._8_8_ = v86 as u64;
                v11._0_8_ = v12 as u64;
              }
              v14 = v11 as *mut *mut *mut *mut *mut *mut u64;
              v81 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              v82 = &mut v13 as *mut *mut *mut *mut *mut *mut *mut u64;
              v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
              v80 = v87;
              v22 = __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x109358348,&mut v14) as *mut ();
              v24 = v87;
              v43 = v86 as *mut *mut *mut *mut *mut *mut u64;
              v48 = v12;
              v35 = v73;
              if v73 != 0 { // branch-flip
                if v15 == v73 {
                  v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v15,v73,1,1,1) as *mut ();
                }
                *((v72 + v35) as *mut u8) = 10;
                v35 += 1;
                v73 = v35;
                if a2 == 0 {
                  v44 = v75._0_8_;
                  if v18 as [u8; 8] == v75._0_8_ {
                    v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v18,v75._0_8_,1,1,1) as *mut ();
                    v35 = v73;
                  }
                  *((v74 + v44 as i64) as *mut u8) = 10;
                  v75._0_8_ = (v44 as i64 + 1) as [u8; 8];
                }
              }
              else {
                v35 = 0;
              }
              if v24 <= ((v15 - v35) as u64) { // branch-flip
                if v24 != 0 {
                  /* kuna: unstructured goto to label_105093378 */ panic!("kuna: unstructured goto to label_105093378");
                }
              }
              else {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v15,v35,v24,1,1);
                v35 = v73;
// label_105093378:
                v22 = memcpy((v72 + v35) as *mut (),v43,v24);
              }
              v73 = v35 + v24;
              if v48 != core::ptr::null_mut__ {
                v22 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v48,1) as *mut ();
              }
              if v64 & 1 == 0 {
// label_105093488:
                v27 = 0;
                v6 = 0;
                if a2 == 0 {
                  /* kuna: unstructured goto to label_1050933f0 */ panic!("kuna: unstructured goto to label_1050933f0");
                }
// label_10509346c:
                if v6 {
                  v44 = (v52 as i64 - v65 as i64) as *mut *mut *mut *mut *mut *mut u64;
                  if v52 < v65 {
                    /* kuna: unstructured goto to label_105093fe8 */ panic!("kuna: unstructured goto to label_105093fe8");
                  }
// label_105093550:
                  v43 = v77;
                  if v55 < v52 {
                    /* kuna: unstructured goto to label_105093fe8 */ panic!("kuna: unstructured goto to label_105093fe8");
                  }
                  if v65 != v55 {
                    if v65 != core::ptr::null_mut__ {
                      if *((v66 as i64 + v65 as i64) as *mut u8) <= 0xbf {
                        /* kuna: unstructured goto to label_105093fe8 */ panic!("kuna: unstructured goto to label_105093fe8");
                      }
                    }
                    if v55 != v52 {
                      if *((v66 as i64 + v52 as i64) as *mut u8) <= 0xbf {
                        /* kuna: unstructured goto to label_105093fe8 */ panic!("kuna: unstructured goto to label_105093fe8");
                      }
                    }
                  }
                  if v19 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64 { // branch-flip
                    if v19 == v77 {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v19,v19,1,1,1);
                    }
                    *((v76 as i64 + v43 as i64) as *mut u8) = 10;
                    v77 = (v43 as i64 + 1) as *mut *const ();
                    v43 = v77;
                    if ((v19 as i64 - v77 as i64) as *mut *mut *mut *mut *mut *mut u64) < (v44 as u64) {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v19,v77,v44,1,1);
                      v43 = v77;
                    }
                    if v52 != v65 {
                      v77 = v43;
                      memcpy((v76 as i64 + v43 as i64) as *mut *const (),(v66 as i64 + v65 as i64) as *mut *const (),v44 as u64);
                    }
                    v44 = (v43 as i64 + v44 as i64) as *mut *mut *mut *mut *mut *mut u64;
                  }
                  else {
                    if (v44 as i64) < 0 {
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v60);
                      v36 = v52 as *mut *const ();
                      /* kuna: unstructured goto to label_105093ef8 */ panic!("kuna: unstructured goto to label_105093ef8");
                    }
                    if v44 != 0 { // branch-flip
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v22,0xffffffffffffffff);
                      v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v44,1) as *mut ();
                      v60 = v22;
                      if v22 == core::ptr::null_mut__ {
                        /* kuna: unstructured goto to label_105094070 */ panic!("kuna: unstructured goto to label_105094070");
                      }
                    }
                    else {
                      v60 = 0x1 as *mut ();
                      v22 = v60;
                    }
                    if v52 != v65 {
                      memcpy(v22,(v66 as i64 + v65 as i64) as *mut *const (),v44 as u64);
                      v60 = v22;
                    }
                    v19 = v44 as *mut *mut *mut *mut *mut *mut u64;
                    v76 = v60;
                  }
                  v77 = v44 as *mut *mut *mut *mut *mut *mut u64;
                }
// label_105093640:
                if v11._0_8_ as *mut *mut *mut *mut *mut *mut u64 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_,1);
                }
                /* kuna: unstructured goto to label_105093048 */ panic!("kuna: unstructured goto to label_105093048");
              }
              v43 = v42;
              if v42 <= v62 {
                v43 = v62;
              }
              if v63 <= v49 {
                v49 = v63;
              }
              if v49 <= v43 {
                /* kuna: unstructured goto to label_105093488 */ panic!("kuna: unstructured goto to label_105093488");
              }
              v65 = (v43 as i64 - v42 as i64) as *mut *mut *mut *mut *mut *mut u64;
              v52 = (v49 as i64 - v42 as i64) as *mut *mut *mut *mut *mut *mut u64;
              v27 = 1;
              v6 = 1;
              if a2 != 0 {
                /* kuna: unstructured goto to label_10509346c */ panic!("kuna: unstructured goto to label_10509346c");
              }
// label_1050933f0:
              v9 = v11._8_8_;
              if v80 <= ((v18 - v75._0_8_ as i64) as u64) { // branch-flip
                v44 = v75._0_8_;
                if v80 != 0 {
                  /* kuna: unstructured goto to label_10509340c */ panic!("kuna: unstructured goto to label_10509340c");
                }
              }
              else {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v18,v75._0_8_,v80,1,1);
                v44 = v75._0_8_;
// label_10509340c:
                v22 = memcpy((v74 + v44 as i64) as *mut (),v9 as *mut (),v80);
              }
              v44 = (v44 as i64 + v80) as *mut *mut *mut *mut *mut *mut u64;
              v75._0_8_ = v44;
              if v27 {
                if v65 != core::ptr::null_mut__ {
                  if v55 <= v65 { // branch-flip
                    if v65 != v55 {
                      /* kuna: unstructured goto to label_105094038 */ panic!("kuna: unstructured goto to label_105094038");
                    }
                  }
                  else if *((v66 as i64 + v65 as i64) as *mut u8) <= 0xbf {
                    /* kuna: unstructured goto to label_105094038 */ panic!("kuna: unstructured goto to label_105094038");
                  }
                }
                if ((v52 < v65 || (v55 < v52)) || ((v65 != v55 && (((v65 != core::ptr::null_mut__ && (*((v66 as i64 + v65 as i64) as *mut u8) <= 0xbf)) || ((v55 != v52 && (*((v66 as i64 + v52 as i64) as *mut u8) <= 0xbf)))))))) {
                  /* kuna: unstructured goto to label_105094004 */ panic!("kuna: unstructured goto to label_105094004");
                }
                if ((v52 == core::ptr::null_mut__ || (v55 <= v52)) || (0xc0 <= *((v66 as i64 + v52 as i64) as *mut u8))) {
                  v22 = __RNvNtCsd3o7nXBhynO_6thread7comment24append_comment_selection(&mut v18,v66,v65,(v66 as i64 + v65 as i64) as *mut *const (),v52 as i64 - v65 as i64,(v66 as i64 + v52 as i64) as *mut *const (),v55 as i64 - v52 as i64) as *mut ();
                  v44 = (v52 as i64 - v65 as i64) as *mut *mut *mut *mut *mut *mut u64;
                  if v65 <= v52 {
                    /* kuna: unstructured goto to label_105093550 */ panic!("kuna: unstructured goto to label_105093550");
                  }
                  /* kuna: unstructured goto to label_105093fe8 */ panic!("kuna: unstructured goto to label_105093fe8");
                }
                /* kuna: unstructured goto to label_105094054 */ panic!("kuna: unstructured goto to label_105094054");
              }
              v36 = v52 as *mut *const (); // branch-flip
              if 0 <= (v55 as i64) {
                if v55 != core::ptr::null_mut__ { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v22,v59);
                  v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v55,1) as *mut *const ();
                  if v59 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105094080 */ panic!("kuna: unstructured goto to label_105094080");
                  }
                }
                else {
                  v59 = 0x1 as *mut *const ();
                }
                v61 = core::ptr::null_mut__;
                v43 = core::ptr::null_mut__;
                v82 = core::ptr::null_mut__;
                v14 = v55;
                v81 = v59;
                v46 = v59;
                v31 = v43;
                loop {
                  loop {
                    if 0x10 <= ((v55 as i64 - v43 as i64) as u64) { // branch-flip
                      v4._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x26,(v66 as i64 + v43 as i64) as *mut *const (),v55 as i64 - v43 as i64);
                      v24 = SUB168(v4._0_16_,8);
                      v22 = SUB168(v4._0_16_,0);
                      if v22 != 0x1 as *mut () {
                        /* kuna: unstructured goto to label_105093804 */ panic!("kuna: unstructured goto to label_105093804");
                      }
                    }
                    else {
                      v24 = 0;
                      if v55 == v43 {
                        v22 = core::ptr::null_mut__;
                        /* kuna: unstructured goto to label_105093804 */ panic!("kuna: unstructured goto to label_105093804");
                      }
                      while ((v66 as i64 + v43 as i64) as *mut *const ())[v24] != 0x26 {
                        v24 += 1;
                        if v55 as i64 - v43 as i64 == v24 {
                          v22 = core::ptr::null_mut__;
                          /* kuna: unstructured goto to label_105093804 */ panic!("kuna: unstructured goto to label_105093804");
                        }
                      }
                      v22 = 0x1 as *mut ();
                    }
                    v42 = (v43 as i64 + v24) as *mut *mut *mut *mut *mut *mut u64;
                    v43 = (v42 as i64 + 1) as *mut *mut *mut *mut *mut *mut u64;
                    if (v55 <= v42 || (*((v66 as i64 + v42 as i64) as *mut u8) != b'&')) {
                      break;
                    }
                    v24 = v42 as i64 - v31 as i64;
                    if ((v14 as i64 - v61 as i64) as u64) < v24 {
                      v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v61,v42 as i64 - v31 as i64,1,1) as *mut ();
                      v61 = v82;
                    }
                    if v42 != v31 {
                      v22 = memcpy(&mut v81[v61 as i64],(v66 as i64 + v31 as i64) as *mut *const (),v24);
                    }
                    v82 = (v61 as i64 + v24) as *mut *const ();
                    if ((v14 as i64 - v82 as i64) as u64) < 5 {
                      v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v82,5,1,1) as *mut ();
                    }
                    *(&mut v81[v82 as i64] as *mut u32) = 0x706d6126;
                    (&mut v81[v82 as i64])[4] = 0x3b;
                    v61 = (v82 as i64 + 5) as *mut *mut *mut *mut *mut *mut *mut u64;
                    v46 = v81;
                    v82 = v61;
                    v31 = v43;
                    if v55 < v43 {
                      /* kuna: unstructured goto to label_105093808 */ panic!("kuna: unstructured goto to label_105093808");
                    }
                  }
                  if !(v43 <= v55) {
                    break;
                  }
                }
// label_105093804:
                v43 = v31;
// label_105093808:
                v48 = v61;
                if ((v14 as i64 - v61 as i64) as u64) < ((v55 as i64 - v43 as i64) as u64) {
                  v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v61,v55 as i64 - v43 as i64,1,1) as *mut ();
                  v46 = v81;
                  v61 = v82;
                  v48 = v82;
                }
                v7 = v48;
                v31 = v14;
                if v55 != v43 {
                  v22 = memcpy((v46 as i64 + v48 as i64) as *mut *const (),(v66 as i64 + v43 as i64) as *mut *const (),v55 as i64 - v43 as i64);
                  v7 = v61;
                  v31 = v14;
                }
                v36 = (v48 as i64 + (v55 as i64 - v43 as i64)) as *mut *mut *mut *mut *mut *mut u64;
                v48 = v66;
                v14 = v31;
                if (v36 as i64) <= -1 {
                  /* kuna: unstructured goto to label_105093f00 */ panic!("kuna: unstructured goto to label_105093f00");
                }
                if v36 as *mut *mut *mut *mut *mut *mut u64 != core::ptr::null_mut__ { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v22);
                  v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v36,1) as *mut *const ();
                  if v57 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_10509408c */ panic!("kuna: unstructured goto to label_10509408c");
                  }
                }
                else {
                  v57 = 0x1 as *mut *const ();
                }
                v48 = core::ptr::null_mut__;
                v42 = core::ptr::null_mut__;
                v82 = core::ptr::null_mut__;
                v14 = v36 as *mut *mut *mut *mut *mut *mut u64;
                v81 = v57;
                v23 = v57;
                v26 = v42;
                loop {
                  loop {
                    if 0x10 <= ((v36 as i64 - v42 as i64) as u64) { // branch-flip
                      v4._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x3c,(v46 as i64 + v42 as i64) as *mut *const (),v36 as i64 - v42 as i64);
                      v24 = SUB168(v4._0_16_,8);
                      v22 = SUB168(v4._0_16_,0);
                      if v22 != 0x1 as *mut () {
                        /* kuna: unstructured goto to label_105093b1c */ panic!("kuna: unstructured goto to label_105093b1c");
                      }
                    }
                    else {
                      v24 = 0;
                      if v36 as *mut *mut *mut *mut *mut *mut u64 == v42 {
                        v22 = core::ptr::null_mut__;
                        /* kuna: unstructured goto to label_105093b1c */ panic!("kuna: unstructured goto to label_105093b1c");
                      }
                      while ((v46 as i64 + v42 as i64) as *mut *const ())[v24] != 0x3c {
                        v24 += 1;
                        if v36 as i64 - v42 as i64 == v24 {
                          v22 = core::ptr::null_mut__;
                          /* kuna: unstructured goto to label_105093b1c */ panic!("kuna: unstructured goto to label_105093b1c");
                        }
                      }
                      v22 = 0x1 as *mut ();
                    }
                    v49 = (v42 as i64 + v24) as *mut *mut *mut *mut *mut *mut u64;
                    v42 = (v49 as i64 + 1) as *mut *mut *mut *mut *mut *mut u64;
                    if (v36 <= v49 || (*((v46 as i64 + v49 as i64) as *mut u8) != b'<')) {
                      break;
                    }
                    v24 = v49 as i64 - v26 as i64;
                    if ((v14 as i64 - v48 as i64) as u64) < v24 {
                      v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v48,v49 as i64 - v26 as i64,1,1) as *mut ();
                      v48 = v82;
                    }
                    if v49 != v26 {
                      v22 = memcpy(&mut v81[v48 as i64],(v46 as i64 + v26 as i64) as *mut *const (),v24);
                    }
                    v82 = (v48 as i64 + v24) as *mut *const ();
                    if ((v14 as i64 - v82 as i64) as u64) < 4 {
                      v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v82,4,1,1) as *mut ();
                    }
                    *(&mut v81[v82 as i64] as *mut u32) = 0x3b746c26;
                    v48 = (v82 as i64 + 4) as *mut *mut *mut *mut *mut *mut *mut u64;
                    v23 = v81;
                    v82 = v48;
                    v26 = v42;
                    if v36 < v42 {
                      /* kuna: unstructured goto to label_105093b24 */ panic!("kuna: unstructured goto to label_105093b24");
                    }
                  }
                  if !(v42 <= v36) {
                    break;
                  }
                }
// label_105093b1c:
                v42 = v26;
// label_105093b24:
                v24 = v36 as i64 - v42 as i64;
                v8 = v23;
                if ((v14 as i64 - v48 as i64) as u64) < v24 {
                  v22 = __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v48,v36 as i64 - v42 as i64,1,1) as *mut ();
                  v23 = v81;
                  v8 = v81;
                  v48 = v82;
                }
                v26 = v14;
                if v36 as *mut *mut *mut *mut *mut *mut u64 != v42 {
                  v22 = memcpy((v23 as i64 + v48 as i64) as *mut *const (),(v46 as i64 + v42 as i64) as *mut *const (),v24);
                  v8 = v23;
                  v26 = v14;
                }
                v36 = (v48 as i64 + v24) as *mut *mut *mut *mut *mut *mut u64;
                v14 = v26;
                if 0 <= (v36 as i64) {
                  if v36 as *mut *mut *mut *mut *mut *mut u64 != core::ptr::null_mut__ { // branch-flip
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v22);
                    v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v36,1) as *mut *const ();
                    if v56 == core::ptr::null_mut__ {
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v36);
                    }
                  }
                  else {
                    v56 = 0x1 as *mut *const ();
                  }
                  v58 = core::ptr::null_mut__;
                  v49 = core::ptr::null_mut__;
                  v82 = core::ptr::null_mut__;
                  v14 = v36 as *mut *mut *mut *mut *mut *mut u64;
                  v81 = v56;
                  v61 = v56 as *mut *mut *mut *mut *mut *mut *mut u64;
                  v50 = v49;
// label_105093c10:
                  loop {
                    if 0x10 <= ((v36 as i64 - v49 as i64) as u64) { // branch-flip
                      v4._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x3e,&mut v8[v49 as i64],v36 as i64 - v49 as i64);
                      v23 = SUB168(v4._0_16_,8);
                      if SUB168(v4._0_16_,0) != 1 {
// label_105093d80:
                        v49 = v50;
                        break;
                      }
                    }
                    else {
                      v23 = core::ptr::null_mut__;
                      if v36 as *mut *mut *mut *mut *mut *mut u64 == v49 {
                        /* kuna: unstructured goto to label_105093d80 */ panic!("kuna: unstructured goto to label_105093d80");
                      }
                      while (&mut v8[v49 as i64])[v23 as i64] != 0x3e {
                        v23 = &mut v23[1];
                        if &mut (&mut ((v55 as i64 + v48 as i64) as *mut *const ())[v7 as i64])[(-(v43 as i64) - v42 as i64) - v49 as i64] == v23 {
                          /* kuna: unstructured goto to label_105093d80 */ panic!("kuna: unstructured goto to label_105093d80");
                        }
                      }
                    }
                    v2 = (v49 as i64 + v23 as i64) as *mut *mut *mut *mut *mut *mut u64;
                    v49 = (v2 as i64 + 1) as *mut *mut *mut *mut *mut *mut u64;
                    if (v2 >= v36 || (v8[v2 as i64] != 0x3e)) {
                      if v49 > v36 {
                        v49 = v50;
                        break;
                      }
                      /* kuna: unstructured goto to label_105093c10 */ panic!("kuna: unstructured goto to label_105093c10");
                    }
                    v24 = v2 as i64 - v50 as i64;
                    if ((v14 as i64 - v58 as i64) as u64) < v24 {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v58,v2 as i64 - v50 as i64,1,1);
                      v58 = v82;
                    }
                    if v2 != v50 {
                      memcpy(&mut v81[v58 as i64],&mut v8[v50 as i64],v24);
                    }
                    v82 = (v58 as i64 + v24) as *mut *const ();
                    if ((v14 as i64 - v82 as i64) as u64) < 4 {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v82,4,1,1);
                    }
                    v61 = v81 as *mut *mut *mut *mut *mut *mut *mut u64;
                    *(&mut v81[v82 as i64] as *mut u32) = 0x3b746726;
                    v58 = (v82 as i64 + 4) as *mut *mut *mut *mut *mut *mut *mut u64;
                    v82 = v58;
                    v50 = v49;
                    if !(v36 >= v49) {
                      break;
                    }
                  }
                  v24 = v36 as i64 - v49 as i64;
                  v7 = v61;
                  v48 = v58;
                  if ((v14 as i64 - v58 as i64) as u64) < v24 {
                    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v58,v36 as i64 - v49 as i64,1,1);
                    v58 = v82;
                    v61 = v81 as *mut *mut *mut *mut *mut *mut *mut u64;
                    v7 = v81 as *mut *mut *mut *mut *mut *mut *mut u64;
                    v48 = v82;
                  }
                  v43 = v14;
                  if v36 as *mut *mut *mut *mut *mut *mut u64 != v49 {
                    memcpy((v61 as i64 + v58 as i64) as *mut *const (),&mut v8[v49 as i64],v24);
                    v48 = v58;
                    v7 = v61;
                    v43 = v14;
                  }
                  v14 = v43;
                  if v26 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v26,1);
                  }
                  if v31 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v31,1);
                  }
                  v36 = (v48 as i64 + v24) as *mut *const ();
                  if v36 <= ((v18 - v44 as i64) as *mut *const ()) { // branch-flip
                    if v36 != core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105093e10 */ panic!("kuna: unstructured goto to label_105093e10");
                    }
                  }
                  else {
                    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v18,v44,v36,1,1);
                    v44 = v75._0_8_;
// label_105093e10:
                    memcpy((v44 as i64 + v74) as *mut *const (),v7,v36 as u64);
                  }
                  v75._0_8_ = (v44 as i64 + v36 as i64) as [u8; 8];
                  if v43 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v43,1);
                  }
                  /* kuna: unstructured goto to label_105093640 */ panic!("kuna: unstructured goto to label_105093640");
                }
              }
              else {
// label_105093ef8:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0);
                v48 = v47;
// label_105093f00:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v57);
              }
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v56);
              v21 = v48;
              v51 = v67;
              /* kuna: unstructured goto to label_105093f18 */ panic!("kuna: unstructured goto to label_105093f18");
            }
// label_105093048:
            v69 += 1;
            v30 = (v30 as i64 + v25 + 1) as *mut *mut *mut *mut *mut *mut u64;
            v68 -= 1;
            v44 = v34 as [u8; 8];
            if !(v68 != 0) {
              break;
            }
          }
          v54 = v45[7] as *mut *mut *mut *mut *mut *mut u64;
        }
        v45 = &mut v45[9];
        v41 = &mut ((v41 as i64 + v54 as i64) as *mut *const ())[1] as *mut *mut *mut *mut *mut *mut u64;
        if !(v45 != v28) {
          break;
        }
      }
    }
// label_105092f9c:
    v67 = &mut v67[2];
    v37 += 1;
    v36 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    if v67 == &mut v21[v51 as i64 * 2] {
// label_105093f18:
      if &mut v21[v51 as i64 * 2] != 0x10 as *mut *mut *mut *mut *mut *mut *mut u64 { // branch-flip
        v41 = (&mut v21[v51 as i64 * 2])[-1];
      }
      else {
        v41 = core::ptr::null_mut__;
      }
      if v41 <= v1 && v1 as i64 - v41 as i64 != 0 {
        v11._0_8_ = v1 as i64 - v41 as i64;
        v12 = v11 as *mut *mut *mut *mut *mut *mut *mut u64;
        v86 = v36;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v14,0x1094056a0,&mut v12);
        v36 = v81;
        __RNvMNtCsd3o7nXBhynO_6thread7commentNtB2_18FileCommentContext11push_marker(&mut v15,a2 == 0,v81,v82);
        if v14 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v14,1);
        }
      }
      *(a0[2] as *mut i64) = v74;
      *(&mut a0[2][8] as *mut [u8; 8]) = v75._0_8_;
      *(a0[3] as *mut *mut *mut *mut *mut *mut *mut u64) = v19;
      *(&mut a0[3][8] as *mut *mut ()) = v76;
      *(a0[4] as *mut *mut *mut *mut *mut *mut *mut u64) = v77;
      v4._8_8_ = v72;
      v4._0_8_ = v15;
      v5._8_8_ = v18;
      v5._0_8_ = v73;
      *a0 = v4._0_16_;
      a0[1] = v5._0_16_;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v32,8);
      return;
    }
  }
}
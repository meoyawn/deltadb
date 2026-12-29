// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10227bbf0; symbol: __RNvMs1_NtCs9gzNNEMJy83_12delta_runner13system_promptNtB5_12SystemPrompt3new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs9gzNNEMJy83_12delta_runner13system_promptNtB5_12SystemPrompt3new(mut a0: *mut [u8; 16], mut a1: *mut *const ()) // ternary
{
  let mut v1: *mut u8; // x8
  let mut v2: u8; // w8
  let mut v3: u8; // w10
  let mut v4: u8; // w12 | w9
  let mut v5: [u8; 16]; // q0 | ram 0x107e04a36 | ram 0x107e04a43
  let mut v6: [u8; 16]; // q0 | ram 0x107e04a74 | ram 0x107e04a7b
  let mut v7: [u8; 16]; // q0 | stack - 0x88 | stack - 0x89 | stack - 0x90 | stack - 0x91
  let mut v8: [u8; 16]; // q0 | stack - 0x88 | stack - 0x89 | stack - 0x90 | stack - 0x91 | x1:x0
  let mut v9: *mut [u8; 16]; // stack - 0x168 | x8
  let mut v10: *mut *const (); // stack - 0xb8 | x0 | x1 | x10 | x19 | x8 | x9
  let mut v11: [u8; 16]; // q0 | stack - 0x138 | stack - 0x99
  let mut v12: [u8; 7]; // stack - 0xa0
  let mut v13: *mut [u8; 16]; // stack - 0xc8 | x19 | x20 | x8
  let mut v14: i64; // stack - 0xd0 | x25
  let mut v15: *mut [u8; 16]; // d0 | stack - 0xb0 | stack - 0xf0 | x0 | x19 | x20 | x8 | x9
  let mut v16: [u8; 17]; // stack - 0x71
  let mut v17: [u8; 16]; // q0 | stack - 0x150 | stack - 0x99
  let mut v18: bool; // tmpzr | zr
  let mut v19: *mut [u8; 16]; // stack - 0x158 | stack - 0x180 | stack - 0x190 | stack - 0xa0 | stack - 0xa8 | stack - 0xc8 | stack - 0xe8 | stack - 0xf0 | x0 | x19 | x20 | x22 | x23 | x27 | x8 | x9
  let mut v20: u64; // x0
  let mut v21: *mut [u8; 16]; // stack - 0x158 | stack - 0x180 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | stack - 0xf0 | x0 | x1 | x10 | x13 | x19 | x20 | x21 | x22 | x24 | x25 | x8 | x9
  let mut v22: *mut [u8; 16]; // d4 | q4 | stack - 0x158 | stack - 0xa8 | stack - 0xf0 | x0 | x1 | x10 | x13 | x19 | x22 | x28 | x8 | x9
  let mut v23: *mut [u8; 16]; // x1
  let mut v24: u32; // w10 | w12 | w8
  let mut v25: i64; // stack - 0xa0 | x1 | x26 | x27 | x8
  let mut v26: *mut *const (); // stack - 0x170 | stack - 0xc0 | x11 | x2 | x21 | x25 | x8 | x9
  let mut v27: u64; // stack - 0x190 | x12 | x19 | x21 | x8 | x9
  let mut v28: *mut [u8; 16]; // stack - 0xb0 | x13 | x19 | x23 | x8 | x9
  let mut v29: *mut [u8; 16]; // x11
  let mut v30: *mut [u8; 16]; // x11
  let mut v31: u64; // x0 | x11 | x21 | x23 | x9
  let mut v32: *mut [u8; 16]; // stack - 0x158 | stack - 0x180 | stack - 0xa0 | stack - 0xa8 | stack - 0xc8 | stack - 0xf0 | x0 | x1 | x10 | x13 | x19 | x20 | x21 | x22 | x24 | x25 | x8 | x9
  let mut v33: *mut (); // x19 | x28
  let mut v34: i64; // x19 | x27
  let mut v35: *mut [u8; 16]; // stack - 0x178 | stack - 0x1a8 | x0 | x21 | x25 | x9
  let mut v36: *mut *const (); // stack - 0xb8 | stack - 0xe0 | x19 | x20 | x21 | x23 | x8 | x9
  let mut v37: u64; // x22 | x23
  let mut v38: i64; // stack - 0x198 | x24
  let mut v39: *mut [u8; 16]; // stack - 0x170 | x21 | x25 | x9
  let mut v40: *mut [u8; 16]; // stack - 0xb0 | x0 | x26
  let mut v41: *mut [u8; 16]; // stack - 0x190 | stack - 0x1a0 | stack - 0xa8 | x0 | x27 | x9
  let mut v42: *mut [u8; 16]; // stack - 0x190 | stack - 0x1a0 | stack - 0xa8 | x0 | x22 | x24 | x27 | x9
  let mut v43: *mut [u8; 16]; // stack - 0x1a8 | x21
  let mut v44: *mut [u8; 16]; // stack - 0x1a0 | x0 | x27
  let mut v45: u32; // stack - 0x188 | w8
  let mut v46: *mut [u8; 16]; // stack - 0x180 | x19 | x20 | x8
  let mut v47: *mut [u8; 16]; // stack - 0x178 | x21 | x9
  let mut v48: *mut [u8; 16]; // stack - 0x170 | x21 | x25 | x9
  let mut v49: *mut u8; // stack - 0x160 | x8
  let mut v50: *mut [u8; 16]; // stack - 0x158 | stack - 0x90 | x19 | x20 | x22 | x8
  let mut v51: u64; // stack - 0x140 | stack - 0x89 | x8
  let mut v52: u64; // stack - 0x128 | stack - 0x89 | x8
  let mut v53: [u8; 16]; // d0 | q0 | stack - 0x100
  let mut v54: *mut [u8; 16]; // q0 | stack - 0xa8 | stack - 0xe8 | x0 | x1 | x19 | x23 | x8
  let mut v55: *mut *const (); // stack - 0xe0 | x1 | x20 | x23 | x8
  let mut v56: *mut [u8; 16]; // stack - 0x170 | stack - 0xc0 | x21 | x25 | x9
  let mut v57: *mut [u8; 16]; // stack - 0xb0 | x0 | x1 | x22 | x23 | x26 | x8 | x9
  let mut v58: *mut [u8; 16]; // stack - 0x89 | stack - 0xa8 | x1 | x10 | x19 | x20 | x27 | x8 | x9
  let mut v59: u8; // stack - 0x99
  let mut v60: [u8; 7]; // stack - 0x98
  let mut v61: u8; // stack - 0x91
  let mut v62: [u8; 7]; // stack - 0x90
  let mut v63: u8; // stack - 0x89
  let mut v64: [u8; 7]; // stack - 0x88
  let mut v65: u8; // stack - 0x81
  
  v9 = core::ptr::null_mut__;
  v49 = 0x8 as *mut u8;
  v50 = core::ptr::null_mut__;
  v32 = *(&mut (*((a1 as i64 + 0xd0) as *mut [u8; 16]))[8] as *mut *mut [u8; 16]);
  if 0xfffffffffffffffe <= v32 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x246b,1) as *mut [u8; 16];
    v21 = a0;
    if v19 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227d3f8 */ panic!("kuna: unstructured goto to label_10227d3f8");
    }
    v39 = 0x246b as *mut [u8; 16];
    memcpy(v19,0x107e04b1d as *mut (),0x246b);
    v21 = v35;
    if v32 != 0xfffffffffffffffe as *mut [u8; 16] {
      /* kuna: unstructured goto to label_10227bcb4 */ panic!("kuna: unstructured goto to label_10227bcb4");
    }
  }
  else {
    v39 = *(&mut (*((a1 as i64 + 0xe0) as *mut [u8; 16]))[8] as *mut *mut [u8; 16]);
    if 0 <= (v39 as i64) {
      /* kuna: unstructured goto to label_10227bc84 */ panic!("kuna: unstructured goto to label_10227bc84");
    }
    v35 = core::ptr::null_mut__;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v35,v39);
// label_10227bc84:
      if v39 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10227bd60 */ panic!("kuna: unstructured goto to label_10227bd60");
      }
      v33 = *(*((a1 as i64 + 0xe0) as *mut [u8; 16]) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = 0x1 as *mut [u8; 16];
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,1) as *mut [u8; 16];
      if !(v19 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v19,v33,v39 as u64);
// label_10227bcb4:
    v25 = *(*((a1 as i64 + 0xf0) as *mut [u8; 16]) as *mut i64);
    v21 = v35;
    loop {
      v35 = v39;
      v39 = v35;
      if v25 == -1 {
        break;
      }
      v31 = *(&mut (*((a1 as i64 + 0xf0) as *mut [u8; 16]))[8] as *mut u64);
      v38 = *(*((a1 as i64 + 0x100) as *mut [u8; 16]) as *mut i64);
      v40 = 0x1 as *mut [u8; 16];
      v32 = v35;
      loop {
        v39 = v32;
        if v39 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10227d478 */ panic!("kuna: unstructured goto to label_10227d478");
        }
        v26 = &mut v39[-1][&mut (*v19)[0xf] as i64] as *mut *const ();
        v2 = *v26 as u8;
        v24 = v2 as u32;
        if v2 <= -1 {
          v26 = &mut v39[-1][&mut (*v19)[0xe] as i64] as *mut *const ();
          v3 = *v26 as u8;
          if -0x40 <= v3 as u8 { // branch-flip
            v24 = (v3 as u8) as i32 & 0x1f;
          }
          else {
            v26 = &mut v39[-1][&mut (*v19)[0xd] as i64] as *mut *const ();
            v4 = *v26 as u8;
            if 0xc0 <= (v4 as u8) { // branch-flip
              v24 = (v4 as u8) as i32 & 0xf;
            }
            else {
              v26 = &mut v39[-1][&mut (*v19)[0xc] as i64] as *mut *const ();
              v24 = v4 & 0x3f | (*v26 as u8 & 7) << 6;
            }
            v24 = v3 & 0x3f | v24 << 6;
          }
          v24 = v2 as i32 & 0x3f | v24 << 6;
        }
        v32 = &mut v26[-(v19 as i64)] as *mut [u8; 16];
        if !(v24 == 10) {
          break;
        }
      }
      if 0 <= (v39 as i64) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,1) as *mut [u8; 16];
        v20 = 1;
        if v40 != core::ptr::null_mut__ {
          memcpy(v40,v19,v39 as u64);
// label_10227d478:
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
          *v49 = 0;
          *(&mut v49[8] as *mut *mut [u8; 16]) = v39;
          *(&mut v49[0x10] as *mut *mut [u8; 16]) = v40;
          *(&mut v49[0x18] as *mut *mut [u8; 16]) = v39;
          v50 = 0x1 as *mut [u8; 16];
          v8._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchescECs9gzNNEMJy83_12delta_runner(v31,v38,10);
          v57 = SUB168(v8._0_16_,8);
          v10 = SUB168(v8._0_16_,0);
          v59 = ((&mut v10 as u64) >> 0x38) as u8;
          v12 = SUB87(&mut v10,0);
          v61 = 0;
          v60 = 0x1022c3850;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v17,0x1093902a8,&mut v12);
          v32 = v50;
          v62 = SUB167(v17._0_16_,9);
          v61 = SUB161(v17._0_16_,8);
          v60 = SUB167(v17._0_16_,1);
          v59 = SUB161(v17._0_16_,0);
          v64 = ((v51 as u64) >> 8) as [u8; 7];
          v63 = v51 as u8;
          if v50 == v9 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
          }
          v45 = 0;
          v1 = &mut v49[v32 as i64 * 0x20];
          *v1 = 2;
          *(&mut v1[1] as *mut u64) = CONCAT17(v59,v12);
          *(&mut v1[9] as *mut u64) = CONCAT17(v61,v60);
          v8._1_7_ = v62;
          v8[0] = v61;
          v8[8] = v63;
          v8._9_7_ = v64;
          *(&mut v1[0x10] as *mut [u8; 16]) = v8._0_16_;
          v50 = &mut (*v32)[1] as *mut [u8; 16];
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x87d,1) as *mut [u8; 16];
          v39 = v35;
          v41 = v19;
          /* kuna: unstructured goto to label_10227d538 */ panic!("kuna: unstructured goto to label_10227d538");
        }
      }
      else {
        v20 = 0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v20,v39);
// label_10227bd60:
      v19 = 0x1 as *mut [u8; 16];
      v25 = *(*((a1 as i64 + 0xf0) as *mut [u8; 16]) as *mut i64);
      v21 = v35;
    }
  }
  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
  *v49 = 0;
  *(&mut v49[8] as *mut *mut [u8; 16]) = v39;
  *(&mut v49[0x10] as *mut *mut [u8; 16]) = v19;
  *(&mut v49[0x18] as *mut *mut [u8; 16]) = v39;
  v45 = 1;
  v50 = 0x1 as *mut [u8; 16];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x87d,1) as *mut [u8; 16];
  v35 = v21;
  v41 = v19;
// label_10227d538:
  if v32 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x87d); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  memcpy(v32,0x107e02ff2 as *mut (),0x87d);
  v19 = v50;
  if v50 == v9 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
  }
  v1 = &mut v49[v19 as i64 * 0x20];
  *v1 = 3;
  *(&mut v1[8] as *mut u64) = 0x87d;
  *(&mut v1[0x10] as *mut *mut [u8; 16]) = v32;
  *(&mut v1[0x18] as *mut u64) = 0x87d;
  v50 = &mut (*v19)[1] as *mut [u8; 16];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa58,1) as *mut [u8; 16];
  v42 = v41;
  v46 = a0;
  if v21 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227d3b0 */ panic!("kuna: unstructured goto to label_10227d3b0");
  }
  memcpy(v21,0x107e0386f as *mut (),0xa58);
  v19 = v50;
  if v50 == v9 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
  }
  v1 = &mut v49[v19 as i64 * 0x20];
  *v1 = 4;
  *(&mut v1[8] as *mut u64) = 0xa58;
  *(&mut v1[0x10] as *mut *mut [u8; 16]) = v21;
  *(&mut v1[0x18] as *mut u64) = 0xa58;
  v50 = &mut (*v19)[1] as *mut [u8; 16];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x23c,1) as *mut [u8; 16];
  if v32 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227d3bc */ panic!("kuna: unstructured goto to label_10227d3bc");
  }
  memcpy(v32,0x107e06f88 as *mut (),0x23c);
  v19 = v50;
  if v50 == v9 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
  }
  v1 = &mut v49[v19 as i64 * 0x20];
  *v1 = 5;
  *(&mut v1[8] as *mut u64) = 0x23c;
  *(&mut v1[0x10] as *mut *mut [u8; 16]) = v32;
  *(&mut v1[0x18] as *mut u64) = 0x23c;
  v50 = &mut (*v19)[1] as *mut [u8; 16];
  v22 = v32;
  if (*((a1 as i64 + 0x100) as *mut [u8; 16]))[8] & 1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e9,1) as *mut [u8; 16];
    if v22 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227d410 */ panic!("kuna: unstructured goto to label_10227d410");
    }
    memcpy(v22,0x107e071c4 as *mut (),0x1e9);
    v19 = v50;
    if v50 == v9 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
    }
    v1 = &mut v49[v19 as i64 * 0x20];
    *v1 = 6;
    *(&mut v1[8] as *mut u64) = 0x1e9;
    *(&mut v1[0x10] as *mut *mut [u8; 16]) = v22;
    *(&mut v1[0x18] as *mut u64) = 0x1e9;
    v50 = &mut (*v19)[1] as *mut [u8; 16];
  }
  v21 = v22;
  if (*((a1 as i64 + 0x100) as *mut [u8; 16]))[9] & 1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x158,1) as *mut [u8; 16];
    if v21 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227d41c */ panic!("kuna: unstructured goto to label_10227d41c");
    }
    memcpy(v21,0x107e073ad as *mut (),0x158);
    v19 = v50;
    if v50 == v9 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
    }
    v1 = &mut v49[v19 as i64 * 0x20];
    *v1 = 7;
    *(&mut v1[8] as *mut u64) = 0x158;
    *(&mut v1[0x10] as *mut *mut [u8; 16]) = v21;
    *(&mut v1[0x18] as *mut u64) = 0x158;
    v50 = &mut (*v19)[1] as *mut [u8; 16];
  }
  if (*((a1 as i64 + 0x100) as *mut [u8; 16]))[10] & 1 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22b,1) as *mut [u8; 16];
    if v32 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227d428 */ panic!("kuna: unstructured goto to label_10227d428");
    }
    memcpy(v32,0x107e07736 as *mut (),0x22b);
    v19 = v50;
    if v50 == v9 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
    }
    v1 = &mut v49[v19 as i64 * 0x20];
    *v1 = 8;
    *(&mut v1[8] as *mut u64) = 0x22b;
    *(&mut v1[0x10] as *mut *mut [u8; 16]) = v32;
    *(&mut v1[0x18] as *mut u64) = 0x22b;
    v21 = v19;
  }
  else {
    if (*((a1 as i64 + 0x100) as *mut [u8; 16]))[0xb] & 1 == 0 {
      /* kuna: unstructured goto to label_10227c0bc */ panic!("kuna: unstructured goto to label_10227c0bc");
    }
    v18 = (*((a1 as i64 + 0x100) as *mut [u8; 16]))[0xc] == b'\0';
    v10 = 0x107e07617 as *mut *const ();
    if v18 {
      v10 = 0x107e07505 as *mut *const ();
    }
    v57 = 0x88 as *mut [u8; 16];
    if v18 {
      v57 = 0x112 as *mut [u8; 16];
    }
    v59 = ((&mut v10 as u64) >> 0x38) as u8;
    v12 = SUB87(&mut v10,0);
    v61 = 0;
    v60 = 0x1022c3850;
    v63 = 0;
    v62 = 0x109617048;
    v65 = 0;
    v64 = 0x1022c3850;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x1093902af,&mut v12);
    v32 = v50;
    v62 = SUB167(v11._0_16_,9);
    v61 = SUB161(v11._0_16_,8);
    v60 = SUB167(v11._0_16_,1);
    v59 = SUB161(v11._0_16_,0);
    v64 = ((v52 as u64) >> 8) as [u8; 7];
    v63 = v52 as u8;
    if v50 == v9 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
    }
    v1 = &mut v49[v32 as i64 * 0x20];
    *v1 = 9;
    *(&mut v1[1] as *mut u64) = CONCAT17(v59,v12);
    *(&mut v1[9] as *mut u64) = CONCAT17(v61,v60);
    *(&mut v1[0x10] as *mut u64) = CONCAT71(v62,v61);
    *(&mut v1[0x18] as *mut u64) = CONCAT71(v64,v63);
    v21 = v32;
  }
  v50 = &mut (*v21)[1] as *mut [u8; 16];
  v21 = v32;
// label_10227c0bc:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
  if v32 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227d3c8 */ panic!("kuna: unstructured goto to label_10227d3c8");
  }
  v5._13_3_ = dat_107e04a43;
  v5._0_13_ = dat_107e04a36;
  *v32 = v5._0_16_;
  *(&mut (*v32)[0xd] as *mut u64) = CONCAT53(dat_107e04a46,dat_107e04a43);
  v19 = 0x15 as *mut [u8; 16];
  v10 = 0x15 as *mut *const ();
  v57 = v32;
  v58 = 0x15 as *mut [u8; 16];
  __RNvMsB_Csd3o7nXBhynO_6threadNtB5_12WorktreeList22initial_prompt_message(&mut v12,&mut (*((a1 as i64 + 0x40) as *mut [u8; 16]))[8]);
  v32 = CONCAT17(v61,v60) as *mut [u8; 16];
  v27 = CONCAT17(v63,v62);
  if v27 != 0 { // branch-flip
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,0x15,v27,1,1);
    v19 = v58;
    memcpy(&mut (*v58)[*v57 as i64],v32,v27);
    v58 = &mut (*v19)[v27] as *mut [u8; 16];
    v25 = CONCAT17(v59,v12);
    v35 = v32;
  }
  else {
    v58 = 0x15 as *mut [u8; 16];
    v25 = CONCAT17(v59,v12);
  }
  if v25 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,v25,1);
  }
  v21 = v50;
  v62 = ((v57 as u64) >> 8) as [u8; 7];
  v61 = SUB81(v57,0);
  v60 = SUB87((v10 as u64) >> 8,0);
  v59 = SUB81(v10,0);
  v64 = ((v58 as u64) >> 8) as [u8; 7];
  v63 = SUB81(v58,0);
  if v50 == v9 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
  }
  v1 = &mut v49[v21 as i64 * 0x20];
  *v1 = 10;
  *(&mut v1[1] as *mut u64) = CONCAT17(v59,v12);
  *(&mut v1[9] as *mut u64) = CONCAT17(v61,v60);
  v7._1_7_ = v62;
  v7[0] = v61;
  v7[8] = v63;
  v7._9_7_ = v64;
  *(&mut v1[0x10] as *mut [u8; 16]) = v7._0_16_;
  v50 = &mut (*v21)[1] as *mut [u8; 16];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x757,1) as *mut [u8; 16];
  if v32 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227d3d4 */ panic!("kuna: unstructured goto to label_10227d3d4");
  }
  memcpy(v32,0x107e07961 as *mut (),0x757);
  v21 = v50;
  if v50 == v9 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
  }
  v1 = &mut v49[v21 as i64 * 0x20];
  *v1 = 0xb;
  *(&mut v1[8] as *mut u64) = 0x757;
  *(&mut v1[0x10] as *mut *mut [u8; 16]) = v32;
  *(&mut v1[0x18] as *mut u64) = 0x757;
  v50 = &mut (*v21)[1] as *mut [u8; 16];
  v38 = *(&mut (*((a1 as i64 + 0x20) as *mut [u8; 16]))[8] as *mut i64);
  v26 = v39 as *mut *const ();
  v44 = v41;
  v48 = v39;
  if v38 != 0 {
    v35 = *(*((a1 as i64 + 0x20) as *mut [u8; 16]) as *mut *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x187,1) as *mut [u8; 16];
    if v19 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227d3ec */ panic!("kuna: unstructured goto to label_10227d3ec");
    }
    memcpy(v19,__n___Agent_Skills_n_nYou_have_access_to_the_following_Skills___modular_capabilities_that_provide_specialized_instructions_for_specific_tasks__When_a_user_s_request_matches_a_Skill_s_description__use_the__skill__tool_to_retrieve_the_full_instructions__Only_invoke_skills_listed_here__prior_skill_invocations_or_references_in_other_instructions_do_not_establish_availability__n_n_available_skills__n___skill__nbuiltinglobalproject____skill__n__available_skills__n_nTo_use_a_Skill__n1__Identify_when_a_user_s_request_matches_a_Skill_s_description_n2__Use_the__skill__tool_with_the_Skill_s___name___to_get_detailed_instructions__Always_include___worktree___when_the_catalog_entry_has_a___worktree___field__n________3__Follow_the_instructions_in_the_Skill_n________4__If_the_Skill_references_additional_files_scripts__paths_resolve_relative_to_the_Skill_s_directory__the_parent_of___source_path_____For_skills_with_source_project__use__read_file__for_reading_files_and_use__terminal__for_running_scripts__For_skills_with_source_global__always_use_the_terminal_to_interact_with_additional_files__nWebSearchSchemaThreadSchema_,0x187);
    v15 = 0x187 as *mut [u8; 16];
    v54 = v19;
    v55 = 0x187 as *mut *const ();
    v10 = core::ptr::null_mut__;
    v57 = 0x1 as *mut [u8; 16];
    v58 = core::ptr::null_mut__;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,0,10,1,1);
    v42 = s_107e0838c._697_8_ as *mut [u8; 16];
    *(&mut (*v57)[v58 as i64] as *mut u64) = s_107e0838c._697_8_;
    *(&mut (&mut (*v57)[v58 as i64])[8] as *mut u16) = 0xa3e;
    v58 = (v58 as i64 + 10) as *mut [u8; 16];
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(&mut (*v35)[8] as *mut u64),*(v35[1] as *mut u64));
    v26 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v56 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v13 = &mut v12 as *mut [u8; 16];
    __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x1093902c2,&mut v13);
    if CONCAT17(v59,v12) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
    }
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(v35[2] as *mut u64),*(&mut v35[2][8] as *mut u64));
    v56 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v13 = &mut v12 as *mut [u8; 16];
    __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x1093902d8,&mut v13);
    if CONCAT17(v59,v12) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
    }
    v37 = *(v35[3] as *mut u64);
    v27 = v37 ^ 0x8000000000000000;
    if 0 <= (v37 as i64) {
      v27 = 2;
    }
    v13 = *((v27 * 8 + 0x109617438) as *mut *mut [u8; 16]);
    v56 = *((v27 * 8 + 0x107e08c78) as *mut *mut *const ());
    v59 = ((&mut v13 as u64) >> 0x38) as u8;
    v12 = SUB87(&mut v13,0);
    v61 = 0;
    v60 = 0x1022c3850;
    v21 = &mut v12 as *mut [u8; 16];
    __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x1093902fc,&mut v12);
    if 0 <= (v37 as i64) {
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(&mut v35[3][8] as *mut u64),*(v35[4] as *mut u64));
      v56 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v13 = v21;
      __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x109390316,&mut v13);
      if CONCAT17(v59,v12) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
      }
    }
    if v27 != 0 {
      v25 = if v27 != 2 { 0x38 } else { 0x48 }; // branch-flip
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(&mut (*v35)[v25 + 8] as *mut u64),*(&mut v35[1][v25] as *mut u64));
      v56 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v13 = &mut v12 as *mut [u8; 16];
      __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x109390334,&mut v13);
      if CONCAT17(v59,v12) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
      }
    }
    v32 = v58;
    v22 = a1 as *mut [u8; 16];
    if ((v10 as i64 - v58 as i64) as u64) < 0xb {
      /* kuna: unstructured goto to label_10227d274 */ panic!("kuna: unstructured goto to label_10227d274");
    }
    /* kuna: unstructured goto to label_10227cdc8 */ panic!("kuna: unstructured goto to label_10227cdc8");
  }
// label_10227c1e4:
  v38 = *(*((a1 as i64 + 0x40) as *mut [u8; 16]) as *mut i64);
  v39 = v26 as *mut [u8; 16];
  v41 = v42;
  v47 = a1 as *mut [u8; 16];
  if v38 != 0 {
    v32 = *(&mut (*((a1 as i64 + 0x30) as *mut [u8; 16]))[8] as *mut *mut [u8; 16]);
    v35 = (v38 << 3) as *mut [u8; 16];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v35,8) as *mut [u8; 16];
    if v19 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227d404 */ panic!("kuna: unstructured goto to label_10227d404");
    }
    v27 = v38 * 0x18 - 0x18;
    if 0xa8 <= v27 { // branch-flip
      v21 = (v27 / 0x18 + 1) as *mut [u8; 16];
      v39 = (v21 as u64 & 0x1ffffffffffffff8) as *mut [u8; 16];
      v28 = (v32 as i64 + v39 as i64 * 0x18) as *mut [u8; 16];
      v27 = v21 as u64 & 0x1ffffffffffffff8;
      v29 = &mut v19[2];
      v22 = v32;
      loop {
        *(v29[-2] as *mut *mut u8) = &mut (*v22)[SUB168(dat_107e028d0,0)];
        *(&mut v29[-2][8] as *mut *mut u8) = &mut (*v22)[SUB168(dat_107e028d0,8)];
        *(v29[-1] as *mut *mut u8) = &mut (*v22)[dat_107e028e0];
        *(&mut v29[-1][8] as *mut *mut u8) = &mut (*v22)[dat_107e028e8];
        v30 = &mut v29[4];
        *(*v29 as *mut *mut u8) = &mut (*v22)[dat_107e028f0];
        *(&mut (*v29)[8] as *mut *mut u8) = &mut (*v22)[dat_107e028f8];
        *(v29[1] as *mut *mut u8) = &mut (*v22)[dat_107e02900];
        *(&mut v29[1][8] as *mut *mut u8) = &mut (*v22)[dat_107e02908];
        v22 = &mut v22[0xc];
        v27 -= 8;
        v29 = v30;
        if !(v27 != 0) {
          break;
        }
      }
      if v21 == v39 {
        /* kuna: unstructured goto to label_10227c31c */ panic!("kuna: unstructured goto to label_10227c31c");
      }
    }
    else {
      v39 = core::ptr::null_mut__;
      v28 = v32;
    }
    loop {
      *(&mut (*v19)[v39 as i64 * 8] as *mut *mut [u8; 16]) = v28;
      v28 = &mut v28[1][8] as *mut [u8; 16];
      v39 = &mut (*v39)[1] as *mut [u8; 16];
      if !(v28 != (v32 as i64 + v38 * 0x18) as *mut [u8; 16]) {
        break;
      }
    }
// label_10227c31c:
    v21 = &mut v39[-1][0xf] as *mut [u8; 16];
    v43 = v35;
    if v21 != core::ptr::null_mut__ {
      v59 = ((v19 as u64) >> 0x38) as u8;
      v12 = SUB87(v19,0);
      v61 = ((&mut (*v19)[v39 as i64 * 8] as u64) >> 0x38) as u8;
      v60 = SUB87(&mut (*v19)[v39 as i64 * 8],0);
      v63 = 0;
      v62 = 0;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTTNtNtB6_6string6StringBW_EjEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1Q_9enumerate9EnumerateIB1M_INtNtNtB1U_5slice4iter4IterRBW_ENCNvNtCs9gzNNEMJy83_12delta_runner13system_prompt19mcp_servers_section0EENCINvMNtB6_5sliceSB3y_18sort_by_cached_keyBV_B3D_Es_0EE9from_iterB3J_(&mut v10,&mut v12);
      v42 = v58;
      v40 = v57;
      if v58 <= (0x1 as *mut [u8; 16]) {
        /* kuna: unstructured goto to label_10227c348 */ panic!("kuna: unstructured goto to label_10227c348");
      }
      if (0x15 as *mut [u8; 16]) <= v58 {
        /* kuna: unstructured goto to label_10227d434 */ panic!("kuna: unstructured goto to label_10227d434");
      }
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTTNtNtCshxvaOLs88l5_5alloc6string6StringB1o_EjENvYB1m_NtNtBa_3cmp10PartialOrd2ltECs9gzNNEMJy83_12delta_runner(v57,v58,1,v16);
      /* kuna: unstructured goto to label_10227c348 */ panic!("kuna: unstructured goto to label_10227c348");
    }
    v39 = 0x1 as *mut [u8; 16];
    loop {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x39,1) as *mut [u8; 16];
      v32 = v21;
      v21 = v19;
      v41 = v42;
      if v22 != core::ptr::null_mut__ {
        break;
      }
// label_10227d3e0:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x39);
// label_10227d3ec:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x187);
// label_10227d3f8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x246b);
// label_10227d404:
      v19 = v21;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v35);
// label_10227d410:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1e9);
      v22 = v32;
// label_10227d41c:
      v21 = v22;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x158);
// label_10227d428:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x22b);
      v42 = v41;
// label_10227d434:
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortTTNtNtCshxvaOLs88l5_5alloc6string6StringBV_EjENvYBT_NtNtB8_3cmp10PartialOrd2ltECs9gzNNEMJy83_12delta_runner(v40,v42,v16);
// label_10227c348:
      v32 = core::ptr::null_mut__;
      loop {
        if v32 == v42 {
          /* kuna: unstructured goto to label_10227d38c */ panic!("kuna: unstructured goto to label_10227d38c");
        }
        v22 = v32;
        loop {
          v22 = *((v40 as i64 + v22 as i64 * 0x38 + 0x30) as *mut *mut [u8; 16]);
          if !(v22 < v32) {
            break;
          }
        }
        *((v40 as i64 + v32 as i64 * 0x38 + 0x30) as *mut *mut [u8; 16]) = v22;
        if v21 < v22 {
          /* kuna: unstructured goto to label_10227d3a0 */ panic!("kuna: unstructured goto to label_10227d3a0");
        }
        v31 = *(&mut (*v19)[v32 as i64 * 8] as *mut u64);
        *(&mut (*v19)[v32 as i64 * 8] as *mut u64) = *(&mut (*v19)[v22 as i64 * 8] as *mut u64);
        *(&mut (*v19)[v22 as i64 * 8] as *mut u64) = v31;
        v18 = v32 == v21;
        v32 = &mut (*v32)[1] as *mut [u8; 16];
        if !(!v18) {
          break;
        }
      }
      v21 = &mut v40[2];
      loop {
        if *(v21[-2] as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v21[-2][8] as *mut u64),*(v21[-2] as *mut i64),1);
        }
        if *(&mut v21[-1][8] as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*v21 as *mut u64),*(&mut v21[-1][8] as *mut i64),1);
        }
        v21 = &mut v21[3][8] as *mut [u8; 16];
        v42 = &mut v42[-1][0xf] as *mut [u8; 16];
        if !(v42 != core::ptr::null_mut__) {
          break;
        }
      }
      if v10 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v10 as i64 * 0x38,8);
      }
    }
    v27 = 0;
    *(*v22 as *mut u64) = dat_107e04a84;
    *(&mut (*v22)[8] as *mut u64) = dat_107e04a8c;
    *(v22[1] as *mut u64) = dat_107e04a94;
    *(&mut v22[1][8] as *mut u64) = dat_107e04a9c;
    *(v22[2] as *mut u64) = dat_107e04aa4;
    *(&mut v22[2][8] as *mut u64) = CONCAT71(dat_107e04aad,dat_107e04aac);
    *(&mut v22[2][9] as *mut u64) = CONCAT17(dat_107e04ab4,dat_107e04aad);
    *(&mut v22[3][1] as *mut u64) = dat_107e04ab5;
    v15 = 0x39 as *mut [u8; 16];
    v54 = v22;
    v55 = 0x39 as *mut *const ();
    v32 = v19;
// label_10227c454:
    if v27 != 10 {
      v21 = v32;
      loop {
        v42 = &mut (*v21)[8] as *mut [u8; 16];
        __RNvNtCs9gzNNEMJy83_12delta_runner13system_prompt13markdown_text(&mut v10,*((*(*v21 as *mut i64) + 8) as *mut u64),*((*(*v21 as *mut i64) + 0x10) as *mut u64));
        if v58 != core::ptr::null_mut__ {
          v13 = &mut v10 as *mut [u8; 16];
          v56 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x1093902a1,&mut v13);
          v25 = CONCAT17(v59,v12);
          v33 = CONCAT17(v61,v60) as *mut ();
          v37 = CONCAT17(v63,v62);
          v13 = &mut v14 as *mut [u8; 16];
          v56 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v14 = v38 + !v27;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x10939027f,&mut v13);
          v34 = CONCAT17(v59,v12);
          v31 = CONCAT17(v61,v60);
          if (0xfffffffffffffbff as *mut *const ()) <= &mut v55[v37 + CONCAT17(v63,v62) + -0x3a1] {
            /* kuna: unstructured goto to label_10227c54c */ panic!("kuna: unstructured goto to label_10227c54c");
          }
          if v34 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v34,1);
          }
          if v25 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v25,1);
          }
        }
        if v10 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v10,1);
        }
        v32 = v42;
        v21 = v42;
        if v42 == &mut (*v19)[v39 as i64 * 8] as *mut [u8; 16] {
          break;
        }
      }
    }
    /* kuna: unstructured goto to label_10227c610 */ panic!("kuna: unstructured goto to label_10227c610");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x39,1) as *mut [u8; 16];
  if v19 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227d3e0 */ panic!("kuna: unstructured goto to label_10227d3e0");
  }
  *(*v19 as *mut u64) = dat_107e04a4b;
  *(&mut (*v19)[8] as *mut u64) = dat_107e04a53;
  v19[1] = dat_107e04a5b;
  *(v19[2] as *mut u64) = dat_107e04a6b;
  *(&mut v19[2][8] as *mut u64) = CONCAT71(dat_107e04a74,dat_107e04a73);
  v6._7_9_ = dat_107e04a7b;
  v6._0_7_ = dat_107e04a74;
  *(&mut v19[2][9] as *mut [u8; 16]) = v6._0_16_;
  v21 = 0x39 as *mut [u8; 16];
  v36 = 0x39 as *mut *const ();
  v32 = v50;
  if v50 == v9 {
    /* kuna: unstructured goto to label_10227c6ac */ panic!("kuna: unstructured goto to label_10227c6ac");
  }
  /* kuna: unstructured goto to label_10227c6b4 */ panic!("kuna: unstructured goto to label_10227c6b4");
// label_10227c54c:
  if v37 <= ((v15 as i64 - v55 as i64) as u64) { // branch-flip
    if v37 == 0 {
      /* kuna: unstructured goto to label_10227c580 */ panic!("kuna: unstructured goto to label_10227c580");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v15,v55,v37,1,1);
  }
  memcpy(&mut (*v54)[v55 as i64],v33,v37);
// label_10227c580:
  v55 = &mut v55[v37];
  if v34 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v34,1);
  }
  if v25 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v25,1);
  }
  if v10 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v10,1);
  }
  v32 = &mut (*v32)[8] as *mut [u8; 16];
  v27 += 1;
  if v32 == &mut (*v19)[v39 as i64 * 8] as *mut [u8; 16] {
    /* kuna: unstructured goto to label_10227c610 */ panic!("kuna: unstructured goto to label_10227c610");
  }
  /* kuna: unstructured goto to label_10227c454 */ panic!("kuna: unstructured goto to label_10227c454");
// label_10227c610:
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v43,8);
  v10 = (v38 - v27) as *mut *const ();
  if v10 != core::ptr::null_mut__ {
    v59 = ((&mut v10 as u64) >> 0x38) as u8;
    v12 = SUB87(&mut v10,0);
    v61 = 0;
    v60 = 0x106d3c274;
    __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v15,0x109616660,0x10939027f,&mut v12);
  }
  if ((v15 as i64 - v55 as i64) as u64) < 0x60 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v15,v55,0x60,1,1);
  }
  v32 = &mut (*v54)[v55 as i64] as *mut [u8; 16];
  *(v32[2] as *mut u64) = dat_107e04add;
  *(&mut v32[2][8] as *mut u64) = dat_107e04ae5;
  *(v32[3] as *mut u64) = dat_107e04aed;
  *(&mut v32[3][8] as *mut u64) = dat_107e04af5;
  *(v32[4] as *mut u64) = dat_107e04afd;
  *(&mut v32[4][8] as *mut u64) = dat_107e04b05;
  *(v32[5] as *mut u64) = dat_107e04b0d;
  *(&mut v32[5][8] as *mut u64) = dat_107e04b15;
  *v32 = dat_107e04abd;
  v32[1] = dat_107e04acd;
  v36 = &mut v55[0x60];
  v19 = v54;
  v21 = v15;
  v32 = v50;
  v26 = v48 as *mut *const ();
  if v50 == v9 {
// label_10227c6ac:
    v32 = v50;
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
  }
// label_10227c6b4:
  v1 = &mut v49[v32 as i64 * 0x20];
  *v1 = 0xd;
  *(&mut v1[8] as *mut *mut [u8; 16]) = v21;
  *(&mut v1[0x10] as *mut *mut [u8; 16]) = v19;
  *(&mut v1[0x18] as *mut *mut *const ()) = v36;
  v50 = &mut (*v32)[1] as *mut [u8; 16];
  v34 = *(v47[9] as *mut i64);
  v25 = *(&mut (*v47)[8] as *mut i64);
  v42 = *(v47[1] as *mut *mut [u8; 16]);
  if (v34 == -1 && (v42 == core::ptr::null_mut__)) {
    /* kuna: unstructured goto to label_10227c6ec */ panic!("kuna: unstructured goto to label_10227c6ec");
  }
  v10 = core::ptr::null_mut__;
  v57 = 0x1 as *mut [u8; 16];
  v58 = core::ptr::null_mut__;
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,0,0xc3,1,1);
  v36 = &mut (*v57)[v58 as i64] as *mut *const ();
  *(&mut v36[0xbf] as *mut u32) = 0xa0a2e65;
  *(&mut v36[0x80] as *mut u64) = s_107e0487d._304_8_;
  *(&mut v36[0x88] as *mut u64) = s_107e0487d._312_8_;
  *(&mut v36[0x90] as *mut u64) = s_107e0487d._320_8_;
  *(&mut v36[0x98] as *mut u64) = s_107e0487d._328_8_;
  *(&mut v36[0xa0] as *mut u64) = s_107e0487d._336_8_;
  *(&mut v36[0xa8] as *mut u64) = s_107e0487d._344_8_;
  *(&mut v36[0xb0] as *mut u64) = s_107e0487d._352_8_;
  *(&mut v36[0xb8] as *mut u64) = s_107e0487d._360_8_;
  *(&mut v36[0x40] as *mut u64) = s_107e0487d._240_8_;
  *(&mut v36[0x48] as *mut u64) = s_107e0487d._248_8_;
  *(&mut v36[0x50] as *mut u64) = s_107e0487d._256_8_;
  *(&mut v36[0x58] as *mut u64) = s_107e0487d._264_8_;
  *(&mut v36[0x60] as *mut u64) = s_107e0487d._272_8_;
  *(&mut v36[0x68] as *mut u64) = s_107e0487d._280_8_;
  *(&mut v36[0x70] as *mut u64) = s_107e0487d._288_8_;
  *(&mut v36[0x78] as *mut u64) = s_107e0487d._296_8_;
  *(v36 as *mut u64) = s_107e0487d._176_8_;
  *(&mut v36[8] as *mut u64) = s_107e0487d._184_8_;
  *(&mut v36[0x10] as *mut u64) = s_107e0487d._192_8_;
  *(&mut v36[0x18] as *mut u64) = s_107e0487d._200_8_;
  *(&mut v36[0x20] as *mut [u8; 16]) = s_107e0487d._208_16_;
  *(&mut v36[0x30] as *mut [u8; 16]) = s_107e0487d._224_16_;
  v22 = (v58 as i64 + 0xc3) as *mut [u8; 16];
  v58 = v22;
  if v34 == -1 {
    if v42 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227cb2c */ panic!("kuna: unstructured goto to label_10227cb2c");
    }
    /* kuna: unstructured goto to label_10227cd08 */ panic!("kuna: unstructured goto to label_10227cd08");
  }
  v19 = *(&mut v47[9][8] as *mut *mut [u8; 16]);
  v38 = *(v47[10] as *mut i64);
  v8._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name(v19,v38);
  v35 = v47;
  a1 = v32 as *mut *const ();
  if SUB168(v8._0_16_,0) == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227d25c */ panic!("kuna: unstructured goto to label_10227d25c");
  }
  a1 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs9gzNNEMJy83_12delta_runner;
  v59 = ((&mut v15 as u64) >> 0x38) as u8;
  v12 = SUB87(&mut v15,0);
  v61 = 0;
  v60 = 0x1022c3850;
  v15 = SUB168(v8._0_16_,0);
  v54 = SUB168(v8._0_16_,8);
  __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x109390161,&mut v12);
  if ((v10 as i64 - v58 as i64) as u64) < 7 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v58,7,1,1);
  }
  *(&mut (&mut (*v58)[*v57 as i64])[3] as *mut u32) = 0xa606060;
  *(&mut (*v58)[*v57 as i64] as *mut u32) = 0x60606060;
  v32 = &mut (*v58)[7] as *mut *const ();
  v33 = *(v47[0xb] as *mut *mut ());
  v35 = *(&mut v47[0xb][8] as *mut *mut [u8; 16]);
  v58 = v32; // branch-flip
  if v35 <= (&mut v10[-(v32 as i64)] as *mut [u8; 16]) {
    if v35 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10227ca68 */ panic!("kuna: unstructured goto to label_10227ca68");
    }
// label_10227ca9c:
    if v10 as *mut [u8; 16] == v32 {
      v58 = v32;
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v10,1,1,1);
    }
    *((v32 as i64 + *v57 as i64) as *mut u8) = 10;
    v32 = (v32 as i64 + 1) as *mut *const ();
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v32,v35,1,1);
    v32 = v58;
// label_10227ca68:
    memcpy((v32 as i64 + *v57 as i64) as *mut *const (),v33,v35 as u64);
    v32 = (v58 as i64 + v35 as i64) as *mut *const ();
    if ((v33 as i64 + v35 as i64) as *mut *const ())[-1] != 10 {
      /* kuna: unstructured goto to label_10227ca9c */ panic!("kuna: unstructured goto to label_10227ca9c");
    }
  }
  v58 = v32;
  if ((v10 as i64 - v32 as i64) as u64) < 8 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v32,8,1,1);
    v32 = v58;
  }
  *((v32 as i64 + *v57 as i64) as *mut u64) = 0xa0a606060606060;
  v58 = (v58 as i64 + 8) as *mut [u8; 16];
  if v42 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227cd08 */ panic!("kuna: unstructured goto to label_10227cd08");
  }
  v8._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name(v19,v38);
  if SUB168(v8._0_16_,0) != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10227caf8 */ panic!("kuna: unstructured goto to label_10227caf8");
  }
// label_10227d25c:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107e02e7d,0x38,0x109616a30);
  v32 = v23;
  v22 = &mut v12 as *mut [u8; 16];
// label_10227d274:
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v32,0xb,1,1);
// label_10227cdc8:
  v28 = v57;
  v40 = s_107e0838c._727_8_ as *mut [u8; 16];
  *(&mut (*v58)[*v57 as i64] as *mut u64) = s_107e0838c._727_8_;
  *(&mut (&mut (*v58)[*v57 as i64])[7] as *mut u32) = 0xa3e6c6c;
  v32 = &mut (*v58)[0xb] as *mut [u8; 16];
  if 0xc801 <= &mut v58[0x41][6] { // branch-flip
    v58 = v32;
    if v10 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v10,1);
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,0x187,1);
    v26 = v48 as *mut *const ();
  }
  else {
    if v32 != core::ptr::null_mut__ { // branch-flip
      v58 = v32;
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v15,0x187,v32,1,1);
      v36 = v55;
      memcpy(&mut (*v54)[v55 as i64],v28,v32 as u64);
      v36 = &mut (*v32)[v36 as i64] as *mut *const ();
    }
    else {
      v36 = &mut v58[0x19][2] as *mut *const ();
      v58 = v32;
    }
    v55 = v36;
    if v10 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v10,1);
    }
    v19 = v42;
    if v38 != 1 {
      v19 = (v38 * 0x60 + -0x60) as *mut [u8; 16];
      loop {
        v10 = core::ptr::null_mut__;
        v57 = 0x1 as *mut [u8; 16];
        v58 = core::ptr::null_mut__;
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,0,10,1,1);
        *(&mut (*v57)[v58 as i64] as *mut *mut [u8; 16]) = v42;
        *(&mut (&mut (*v57)[v58 as i64])[8] as *mut u16) = 0xa3e;
        v58 = (v58 as i64 + 10) as i64;
        __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(&mut v35[6][8] as *mut u64),*(v35[7] as *mut u64));
        v13 = &mut v12 as *mut [u8; 16];
        v56 = v26;
        __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x1093902c2,&mut v13);
        if CONCAT17(v59,v12) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
        }
        __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(v35[8] as *mut u64),*(&mut v35[8][8] as *mut u64));
        v13 = &mut v12 as *mut [u8; 16];
        v56 = v26;
        __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x1093902d8,&mut v13);
        if CONCAT17(v59,v12) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
        }
        v37 = *(v35[9] as *mut u64);
        v27 = v37 ^ 0x8000000000000000;
        if 0 <= (v37 as i64) {
          v27 = 2;
        }
        v13 = *((v27 * 8 + 0x109617438) as *mut *mut [u8; 16]);
        v56 = *((v27 * 8 + 0x107e08c78) as *mut *mut *const ());
        v59 = ((&mut v13 as u64) >> 0x38) as u8;
        v12 = SUB87(&mut v13,0);
        v61 = 0;
        v60 = 0x1022c3850;
        __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x1093902fc,&mut v12);
        if 0 <= (v37 as i64) {
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(&mut v35[9][8] as *mut u64),*(v35[10] as *mut u64));
          v13 = &mut v12 as *mut [u8; 16];
          v56 = v26;
          __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x109390316,&mut v13);
          if CONCAT17(v59,v12) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
          }
        }
        if v27 != 2 { // branch-flip
          if v27 == 1 {
            v25 = 0x38;
            /* kuna: unstructured goto to label_10227d08c */ panic!("kuna: unstructured goto to label_10227d08c");
          }
        }
        else {
          v25 = 0x48;
// label_10227d08c:
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v12,*(&mut v35[6][v25 + 8] as *mut u64),*(&mut v35[7][v25] as *mut u64));
          v13 = &mut v12 as *mut [u8; 16];
          v56 = v26;
          __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x109390334,&mut v13);
          if CONCAT17(v59,v12) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v61,v60),CONCAT17(v59,v12),1);
          }
        }
        if ((v10 as i64 - v58 as i64) as u64) < 0xb {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v58,0xb,1,1);
        }
        v21 = v57;
        *(&mut (*v57)[v58 as i64] as *mut *mut [u8; 16]) = v40;
        *(&mut (&mut (*v57)[v58 as i64])[7] as *mut u32) = 0xa3e6c6c;
        v32 = (v58 as i64 + 0xb) as *mut [u8; 16];
        a1 = v22 as *mut *const ();
        if &mut v36[v58 as i64 + -0xc572] <= (0xffffffffffff37fe as *mut *const ()) {
          v58 = v32;
          if v10 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v10,1);
          }
          break;
        }
        v58 = v32;
        if ((v15 as i64 - v36 as i64) as *mut [u8; 16]) < v32 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v15,v36,v32,1,1);
          v36 = v55;
        }
        if v32 != core::ptr::null_mut__ {
          memcpy(&mut v36[*v54 as i64],v21,v32 as u64);
        }
        v36 = &mut v36[v32 as i64];
        v55 = v36;
        if v10 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v10,1);
        }
        v35 = &mut v35[6];
        v19 = &mut v19[-6];
        if !(v19 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    v21 = &mut v15 as *mut [u8; 16];
    if ((v15 as i64 - v36 as i64) as u64) < 0x284 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v15,v36,0x284,1,1);
      v36 = v55;
    }
    v32 = v15;
    memcpy(&mut v36[*v54 as i64],___available_skills__n_nTo_use_a_Skill__n1__Identify_when_a_user_s_request_matches_a_Skill_s_description_n2__Use_the__skill__tool_with_the_Skill_s___name___to_get_detailed_instructions__Always_include___worktree___when_the_catalog_entry_has_a___worktree___field__n________3__Follow_the_instructions_in_the_Skill_n________4__If_the_Skill_references_additional_files_scripts__paths_resolve_relative_to_the_Skill_s_directory__the_parent_of___source_path_____For_skills_with_source_project__use__read_file__for_reading_files_and_use__terminal__for_running_scripts__For_skills_with_source_global__always_use_the_terminal_to_interact_with_additional_files__nWebSearchSchemaThreadSchema_,0x284);
    v55 = &mut v36[0x284];
    v53._8_8_ = &mut v36[0x284] as u64;
    v53._0_8_ = v54 as u64;
    v26 = v48 as *mut *const ();
    v42 = v19;
    if v32 != 0xffffffffffffffff as *mut [u8; 16] {
      v21 = v50;
      if v50 == v9 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
      }
      v1 = &mut v49[v21 as i64 * 0x20];
      *v1 = 0xc;
      *(&mut v1[8] as *mut *mut [u8; 16]) = v32;
      *(&mut v1[0x10] as *mut u64) = v53._0_8_;
      *(&mut v1[0x18] as *mut u64) = v53._8_8_;
      v50 = &mut (*v21)[1] as *mut [u8; 16];
    }
  }
  /* kuna: unstructured goto to label_10227c1e4 */ panic!("kuna: unstructured goto to label_10227c1e4");
// label_10227caf8:
  v59 = ((&mut v15 as u64) >> 0x38) as u8;
  v12 = SUB87(&mut v15,0);
  v61 = 0;
  v60 = 0x1022c3850;
  v15 = SUB168(v8._0_16_,0);
  v54 = SUB168(v8._0_16_,8);
  __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x1093901e2,&mut v12);
  v22 = v58;
// label_10227cb2c:
  if ((v10 as i64 - v22 as i64) as u64) < 0x3f {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v22,0x3f,1,1);
    v22 = v58;
  }
  v26 = &mut (*v22)[*v57 as i64] as *mut *const ();
  *(v26 as *mut u64) = dat_107e049f7;
  *(&mut v26[8] as *mut u64) = dat_107e049ff;
  *(&mut v26[0x10] as *mut u64) = dat_107e04a07;
  *(&mut v26[0x18] as *mut u64) = dat_107e04a0f;
  *(&mut v26[0x20] as *mut u64) = dat_107e04a17;
  *(&mut v26[0x28] as *mut u64) = CONCAT17(dat_107e04a26,dat_107e04a1f);
  v58 = &mut v22[3][0xf] as *mut [u8; 16];
  *(&mut v26[0x2f] as *mut u64) = CONCAT71(dat_107e04a27,dat_107e04a26);
  *(&mut v26[0x37] as *mut u64) = dat_107e04a2e;
  v34 = v25 + v42 as i64 * 0x40;
  loop {
    v59 = ((v25 as u64) >> 0x38) as u8;
    v12 = SUB87(v25,0);
    v61 = 0;
    v60 = 0x102291db8;
    v63 = (((v25 + 0x30) as u64) >> 0x38) as u8;
    v62 = (v25 + 0x30) as [u8; 7];
    v65 = 0;
    v64 = 0x1022c3850;
    __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x109616660,0x109390274,&mut v12);
    if ((v10 as i64 - v58 as i64) as u64) < 7 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v58,7,1,1);
    }
    *(&mut (&mut (*v58)[*v57 as i64])[3] as *mut u32) = 0xa606060;
    *(&mut (*v58)[*v57 as i64] as *mut u32) = 0x60606060;
    v32 = &mut (*v58)[7] as *mut *const ();
    v33 = *((v25 + 0x20) as *mut *mut ());
    v27 = *((v25 + 0x28) as *mut u64);
    v58 = v32; // branch-flip
    if v27 <= ((v10 as i64 - v32 as i64) as u64) {
      if v27 != 0 {
        /* kuna: unstructured goto to label_10227cc04 */ panic!("kuna: unstructured goto to label_10227cc04");
      }
// label_10227cc38:
      if v10 as *mut [u8; 16] == v32 {
        v58 = v32;
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v10,1,1,1);
      }
      *((v32 as i64 + *v57 as i64) as *mut u8) = 10;
      v32 = (v32 as i64 + 1) as *mut *const ();
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v32,v27,1,1);
      v32 = v58;
// label_10227cc04:
      memcpy((v32 as i64 + *v57 as i64) as *mut *const (),v33,v27);
      v32 = (v58 as i64 + v27) as *mut *const ();
      if *((v33 as i64 + (v27 - 1)) as *mut u8) != b'\n' {
        /* kuna: unstructured goto to label_10227cc38 */ panic!("kuna: unstructured goto to label_10227cc38");
      }
    }
    v58 = v32;
    if ((v10 as i64 - v32 as i64) as u64) < 8 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v10,v32,8,1,1);
      v32 = v58;
    }
    *((v32 as i64 + *v57 as i64) as *mut u64) = 0xa0a606060606060;
    v58 = (v58 as i64 + 8) as *mut [u8; 16];
    v25 += 0x40;
    if v25 == v34 {
// label_10227cd08:
      v36 = v10;
      v32 = v50;
      v54 = v58;
      v15 = v57;
      v26 = v48 as *mut *const ();
      if v10 != 0xffffffffffffffff as *mut *const () {
        if v50 == v9 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs7DWQw3N4du2_8schemars8generate9SchemaUidE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v9);
        }
        v1 = &mut v49[v32 as i64 * 0x20];
        *v1 = 0xe;
        *(&mut v1[8] as *mut *mut *const ()) = v36;
        *(&mut v1[0x10] as *mut *mut [u8; 16]) = v15;
        *(&mut v1[0x18] as *mut *mut [u8; 16]) = v54;
        v50 = &mut (*v32)[1] as *mut [u8; 16];
      }
// label_10227c6ec:
      v61 = ((v49 as u64) >> 0x38) as u8;
      v60 = SUB87(v49,0);
      v59 = ((v9 as u64) >> 0x38) as u8;
      v12 = SUB87(v9,0);
      v63 = ((v50 as u64) >> 0x38) as u8;
      v62 = SUB87(v50,0);
      if v26 as *mut [u8; 16] == core::ptr::null_mut__ {
        v45 = 1;
      }
      if v45 & 1 == 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v26,1);
      }
      v31 = 0;
      if *(v47[0xc] as *mut i64) != -1 {
        v31 = *(&mut v47[0xc][8] as *mut u64);
      }
      v26 = core::ptr::null_mut__;
      if v47[0x10][0xd] != 0xff {
        v26 = &mut v47[0x10][0xd] as *mut *const ();
      }
      __RNvNtCs9gzNNEMJy83_12delta_runner13system_prompt22thread_request_context(&mut v46[1][8],v31,*(v47[0xd] as *mut u64),v26);
      *(*v46 as *mut u64) = CONCAT17(v59,v12);
      *(&mut (*v46)[8] as *mut u64) = CONCAT17(v61,v60);
      *(v46[1] as *mut u64) = CONCAT17(v63,v62);
      return;
    }
  }
// label_10227d38c:
  v22 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v42,v42,0x1096164d0) as *mut [u8; 16];
// label_10227d3a0:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v22,v39,0x1096164d0);
  v32 = v21;
// label_10227d3b0:
  v21 = v32;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xa58);
// label_10227d3bc:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x23c);
// label_10227d3c8:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
// label_10227d3d4:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x757);
  v32 = v21;
  v21 = v19;
  v41 = v42;
  /* kuna: unstructured goto to label_10227d3e0 */ panic!("kuna: unstructured goto to label_10227d3e0");
}
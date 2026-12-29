// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104ae5478; symbol: __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file15validate_length
// Demangled: agent_profiles::profile_file::validate_length
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file15validate_length(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64)
{
  let mut v1: *mut (); // x0 | x20
  let mut v2: *mut u64; // x8
  let mut v3: u64; // x22
  
  if a5 < a4 {
    if 0 <= (a2 as i64) { // branch-flip
      if a2 == 0 {
        v1 = 0x1 as *mut ();
// label_104ae5510:
        *a0 = a2;
        a0[1] = v1 as u64;
        a0[2] = a2;
        a0[3] = a5;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = 1;
      v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
      if v1 != core::ptr::null_mut__ {
        memcpy(v1,a1,a2);
        /* kuna: unstructured goto to label_104ae5510 */ panic!("kuna: unstructured goto to label_104ae5510");
      }
    }
    else {
      v3 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
    a0 = v2;
  }
  *a0 = 0xffffffffffffffff;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104ae552c; symbol: __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file24resolve_profile_settings
// Demangled: agent_profiles::profile_file::resolve_profile_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file24resolve_profile_settings(mut a0: *mut [u8; 16], mut a1: *mut i64) // return-dupe
{
  let mut v1: u64; // x22
  let mut v2: u64; // x24
  let mut v3: u64; // stack - 0x200 | x1 | x8 | x9
  let mut v4: i64; // stack - 0x220 | x10 | x23
  let mut v5: u64; // stack - 0x210 | x27 | x9
  let mut v6: u8; // w8
  let mut v7: u8; // w9
  let mut v8: u32; // w10 | w11 | w13
  let mut v9: [u8; 16]; // q0 | ram 0x107ddb630 | ram 0x107ddb690 | ram 0x107de2bc0 | ram 0x1086b8510 | x1:x0
  let mut v10: [u8; 16]; // q1 | stack - 0x1e8 | x1:x0
  let mut v11: [u8; 16]; // d0 | q0 | q1 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x1e0 | stack - 0xbc | stack - 0xc0 | x10 | x8
  let mut v12: bool; // tmpzr | w23 | w26 | zr
  let mut v13: bool; // tmp
  let mut v14: *mut (); // stack - 0x128 | stack - 0x278 | stack - 0xb0 | x0 | x1 | x27 | x9
  let mut v15: u64; // stack - 0x248 | stack - 0x270 | stack - 0x280 | x1 | x2 | x27 | x8
  let mut v16: *mut u8; // stack - 0x130 | stack - 0x240 | stack - 0x250 | stack - 0xb8 | x0 | x10 | x12 | x16 | x8 | x9
  let mut v17: *mut u8; // stack - 0x1d8 | stack - 0x1f8 | stack - 0x260 | stack - 0xb8 | x27 | x9
  let mut v18: u32; // stack - 0xc0 | w8
  let mut v19: u64; // stack - 0x120 | x1
  let mut v20: u64; // stack - 0x178 | stack - 0x198 | x11
  let mut v21: [u8; 24]; // stack - 0xd8
  let mut v22: i64; // stack - 0x138 | stack - 0x250 | x13 | x15 | x8
  let mut v23: i64; // q0 | stack - 0x1b0
  let mut v24: bool; // tmpzr | w23 | w26 | zr
  let mut v25: *mut u32; // x0 | x22 | x25
  let mut v26: *mut u8; // x0 | x10 | x21
  let mut v27: *mut u8; // x0 | x24
  let mut v28: *mut u64; // x0 | x25
  let mut v29: *mut (); // stack - 0x250 | stack - 0x270 | stack - 0x290 | stack - 0x88 | stack - 0xb0 | x0 | x27 | x8 | x9
  let mut v30: u64; // x1 | x20
  let mut v31: u64; // stack - 0x1e8 | stack - 0x248 | stack - 0x258 | x1 | x27 | x8 | x9
  let mut v32: u64; // stack - 0x238 | stack - 0xc0 | x1 | x8
  let mut v33: i64; // stack - 0x240 | x1 | x8
  let mut v34: *mut u64; // x8
  let mut v35: u64; // x8
  let mut v36: i64; // stack - 0x248 | stack - 0x280 | stack - 0x90 | x1 | x2 | x27 | x8 | x9
  let mut v37: u32; // w11 | w13 | w9
  let mut v38: i64; // stack - 0x228 | x1 | x8 | x9
  let mut v39: u64; // stack - 0x248 | stack - 0x258 | stack - 0x268 | stack - 0x270 | stack - 0x280 | stack - 0x98 | stack - 0xa8 | x1 | x10 | x11 | x2 | x27 | x8 | x9
  let mut v40: *mut u8; // stack - 0x260 | stack - 0xb8 | x0 | x10 | x12 | x21 | x27 | x9
  let mut v41: i64; // x10
  let mut v42: *mut u8; // x10 | x16
  let mut v43: i64; // stack - 0x138 | stack - 0x250 | x13 | x15 | x8
  let mut v44: *mut u8; // stack - 0x130 | stack - 0x240 | x0 | x10 | x16
  let mut v45: u64; // stack - 0x208 | x11 | x24 | x8
  let mut v46: u64; // stack - 0x218 | x10 | x25 | x8
  let mut v47: u64; // x25
  let mut v48: u64; // stack - 0x1d0 | stack - 0x1e8 | stack - 0x230 | stack - 0x248 | stack - 0x258 | x0 | x1 | x27 | x8 | x9
  let mut v49: i64; // stack - 0x1d0 | stack - 0x1e8 | stack - 0x210 | stack - 0x230 | stack - 0x248 | stack - 0x258 | stack - 0x268 | stack - 0x270 | stack - 0x280 | stack - 0x98 | stack - 0xa8 | x0 | x1 | x2 | x27 | x8 | x9
  let mut v50: u64; // stack - 0x1d0 | stack - 0x1e8 | stack - 0x210 | stack - 0x230 | stack - 0x248 | stack - 0x258 | x0 | x1 | x27 | x8 | x9
  let mut v51: u64; // stack - 0x1c8 | stack - 0x1e8 | x28 | x9
  let mut v52: *mut (); // stack - 0x298 | x0 | x8
  let mut v53: *mut (); // stack - 0x270 | stack - 0x290 | stack - 0x88 | x0 | x27 | x8 | x9
  let mut v54: u64; // stack - 0x248 | stack - 0x280 | stack - 0x288 | x1 | x10 | x2 | x27 | x8 | x9
  let mut v55: u64; // stack - 0x248 | stack - 0x280 | stack - 0x288 | x1 | x10 | x2 | x27 | x8 | x9
  let mut v56: u64; // stack - 0x120 | stack - 0x238 | stack - 0x268 | stack - 0xc0 | x1 | x8
  let mut v57: *mut u8; // stack - 0x250 | stack - 0xb8 | x0 | x27 | x8 | x9
  let mut v58: *mut u8; // stack - 0x130 | stack - 0x240 | stack - 0x260 | x0 | x16 | x9
  let mut v59: *mut (); // stack - 0x1f0 | stack - 0x270 | stack - 0xb0 | x0 | x8
  let mut v60: u64; // stack - 0x1c8 | stack - 0x1e8 | stack - 0x248 | x1 | x27 | x8 | x9
  let mut v61: *mut u8; // stack - 0x1c0 | stack - 0x1e0 | stack - 0x250 | stack - 0xb8 | x10 | x8 | x9
  let mut v62: *mut u8; // d0 | stack - 0x1d8 | stack - 0x1f8 | stack - 0x278 | stack - 0xb0 | x0 | x9
  let mut v63: u64; // q0 | stack - 0x1d0 | stack - 0x258 | x1 | x27 | x8
  let mut v64: u64; // d1 | stack - 0x120 | stack - 0x1c8 | stack - 0x1e8 | stack - 0x238 | stack - 0x268 | stack - 0xc0 | x1 | x8 | x9
  let mut v65: u64; // d1 | stack - 0x1a8
  let mut v66: u64; // q1 | stack - 0x1a0
  let mut v67: u64; // stack - 0x190
  let mut v68: i64; // stack - 0x168 | stack - 0x188 | x9
  let mut v69: i64; // stack - 0x160 | stack - 0x180 | x10
  let mut v70: u64; // stack - 0x178 | stack - 0x198 | x11
  let mut v71: u64; // stack - 0x170
  let mut v72: i64; // stack - 0x168 | stack - 0x188 | x9
  let mut v73: i64; // stack - 0x160 | stack - 0x180 | x10
  let mut v74: i64; // stack - 0x158 | x8
  let mut v75: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x150
  let mut v76: *mut u8; // stack - 0x130 | stack - 0x240 | x0 | x16
  let mut v77: *mut (); // stack - 0x128 | x1 | x27 | x8
  let mut v78: u64; // d0 | stack - 0x118 | stack - 0xc0
  let mut v79: *mut u8; // q0 | stack - 0x110 | x8
  let mut v80: i64; // stack - 0x108 | x1
  let mut v81: u64; // stack - 0x100
  let mut v82: i64; // stack - 0xf0 | x1
  let mut v83: u64; // stack - 0xe8
  let mut v84: u32; // stack - 0xbc
  let mut v85: *mut u8; // q0 | stack - 0x110 | stack - 0x130 | stack - 0x250 | stack - 0x260 | stack - 0xb8 | x1 | x27 | x8 | x9
  let mut v86: *mut (); // stack - 0x128 | stack - 0x250 | stack - 0x270 | stack - 0x278 | stack - 0xb0 | x0 | x8 | x9
  let mut v87: u64; // stack - 0x258 | stack - 0x268 | stack - 0x98 | stack - 0xa8 | x1 | x27 | x8
  let mut v88: *mut (); // stack - 0x298 | stack - 0xa0 | x0 | x8
  let mut v89: u64; // stack - 0x268 | stack - 0x98 | stack - 0xa8 | x1 | x27
  let mut v90: u64; // stack - 0x248 | stack - 0x280 | stack - 0x90 | x1 | x2 | x27 | x8 | x9
  let mut v91: *mut (); // stack - 0x270 | stack - 0x290 | stack - 0x88 | x0 | x27 | x8 | x9
  let mut v92: u64; // stack - 0x248 | stack - 0x280 | stack - 0x288 | stack - 0x80 | x1 | x10 | x2 | x27 | x8 | x9
  
  v30 = *a1;
  v26 = a1[1] as *mut u8;
  v51 = a1[2];
  if (v30 != -1 && (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v26,v51),8) == 0)) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
    if v25 == core::ptr::null_mut__ {
// label_104ae6384:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
// label_104ae6390:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
      v50 = v48;
// label_104ae639c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
      v49 = v50;
// label_104ae63a8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v49); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v25 = 0x656d616e;
    if v30 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v30,1);
    }
    *(a0[1] as *mut u64) = 4;
    *(&mut a0[1][8] as *mut *mut u32) = v25;
    *(a0[2] as *mut u64) = 4;
    *a0 = dat_107e0f660;
    v30 = a1[3];
    if (v30 != -1 && (v30 != 0)) {
      v26 = a1[4] as *mut u8;
// label_104ae5714:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v30,1);
    }
// label_104ae571c:
    v30 = a1[6];
    if (v30 != -1 && (v30 != 0)) {
      v26 = a1[7] as *mut u8;
// label_104ae57bc:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v30,1);
    }
// label_104ae57c4:
    v30 = a1[9];
    if (v30 != -1 && (v30 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[10],v30,1);
      v12 = 1;
      v13 = 1;
    }
    else {
      v12 = 1;
      v13 = 1;
    }
  }
  else {
    v1 = a1[3];
    v4 = a1[4];
    v45 = a1[5];
    if (v1 != -1 && (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v4,v45),8) == 0)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
      if v27 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104ae6390 */ panic!("kuna: unstructured goto to label_104ae6390");
      }
      v27[7] = b't';
      v27[8] = b'i';
      v27[9] = b'o';
      v27[10] = b'n';
      *(v27 as *mut u64) = s_1086b8540._48_8_;
      if v1 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v1,1);
      }
      *(a0[1] as *mut u64) = 0xb;
      *(&mut a0[1][8] as *mut *mut u8) = v27;
      *(a0[2] as *mut u64) = 0xb;
      *a0 = dat_107e0f660;
      if ((v30 - 1) as u64) <= 0xfffffffffffffffd {
        /* kuna: unstructured goto to label_104ae5714 */ panic!("kuna: unstructured goto to label_104ae5714");
      }
      /* kuna: unstructured goto to label_104ae571c */ panic!("kuna: unstructured goto to label_104ae571c");
    }
    v2 = a1[6];
    v5 = a1[7];
    v46 = a1[8];
    if (v2 != -1 && (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v5,v46),8) == 0)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
      v50 = v5;
      if v25 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104ae639c */ panic!("kuna: unstructured goto to label_104ae639c");
      }
      *(&mut v25[1] as *mut u16) = 0x7470;
      *v25 = 0x6d6f7270;
      if v2 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
      }
      *(a0[1] as *mut u64) = 6;
      *(&mut a0[1][8] as *mut *mut u32) = v25;
      *(a0[2] as *mut u64) = 6;
      *a0 = dat_107e0f660;
      if ((v1 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v1,1);
      }
      if ((v30 - 1) as u64) <= 0xfffffffffffffffd {
        /* kuna: unstructured goto to label_104ae57bc */ panic!("kuna: unstructured goto to label_104ae57bc");
      }
      /* kuna: unstructured goto to label_104ae57c4 */ panic!("kuna: unstructured goto to label_104ae57c4");
    }
    v3 = a1[9];
    v50 = a1[10];
    v47 = a1[0xb];
    v49 = v50;
    if (v3 != -1 && (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v50,v47),8) == 0)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut u64;
      if v28 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104ae63a8 */ panic!("kuna: unstructured goto to label_104ae63a8");
      }
      *v28 = CONCAT35(s_1086b8540._70_3_,s_1086b8540._65_5_);
      *((v28 as i64 + 5) as *mut u64) = CONCAT53(s_1086b8540._73_5_,s_1086b8540._70_3_);
      if v3 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v3,1);
      }
      *(a0[1] as *mut u64) = 0xd;
      *(&mut a0[1][8] as *mut *mut u64) = v28;
      *(a0[2] as *mut u64) = 0xd;
      *a0 = dat_107e0f660;
      if ((v2 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
      }
      if ((v1 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v1,1);
      }
      if ((v30 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v30,1);
      }
      v12 = 1;
      v13 = 1;
    }
    else {
      v48 = v50;
      if v30 != -1 { // branch-flip
        if 0x41 <= v51 {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
          if v25 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104ae6384 */ panic!("kuna: unstructured goto to label_104ae6384");
          }
          *v25 = 0x656d616e;
          *(a0[1] as *mut *mut u32) = v25;
          *(&mut a0[1][8] as *mut u64) = dat_1086b84e0;
          *(a0[2] as *mut u64) = dat_1086b84e8;
          v9._0_16_ = dat_107de2bc0;
          /* kuna: unstructured goto to label_104ae5afc */ panic!("kuna: unstructured goto to label_104ae5afc");
        }
        v40 = v26;
        loop {
          if v40 == &mut v26[v51] {
            /* kuna: unstructured goto to label_104ae58fc */ panic!("kuna: unstructured goto to label_104ae58fc");
          }
          v37 = *v40 as u32;
          v16 = &mut v40[1];
          if (*v40 as u8) <= 0xff {
            if 0xe0 <= v37 { // branch-flip
              v8 = v40[2] & 0x3f | (v40[1] & 0x3f) << 6;
              if 0xf0 <= v37 { // branch-flip
                v37 = v40[3] & 0x3f | v8 << 6 | (v37 & 7) << 0x12;
                v16 = &mut v40[4];
              }
              else {
                v37 = v8 | (v37 & 0x1f) << 0xc;
                v16 = &mut v40[3];
              }
            }
            else {
              v37 = v40[1] & 0x3f | (v37 & 0x1f) << 6;
              v16 = &mut v40[2];
            }
          }
          v40 = v16;
          if !(((v37 & 0x1ffffe != 0x2028 && (0x20 <= v37)) && (0x21 <= v37 - 0x7f))) {
            break;
          }
        }
        *a0 = dat_107e252a0;
        v24 = 1;
        v13 = 1;
        v12 = 1;
      }
      else {
// label_104ae58fc:
        if (v1 != -1 && (0x3e9 <= v45)) {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
          if v27 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104ae6390 */ panic!("kuna: unstructured goto to label_104ae6390");
          }
          v27[7] = b't';
          v27[8] = b'i';
          v27[9] = b'o';
          v27[10] = b'n';
          *(v27 as *mut u64) = s_1086b8540._48_8_;
          *(a0[1] as *mut *mut u8) = v27;
          *(&mut a0[1][8] as *mut u64) = dat_1086b8530;
          *(a0[2] as *mut u64) = dat_1086b8538;
          v9._0_16_ = dat_107ddb690;
// label_104ae5afc:
          *a0 = v9._0_16_;
        }
        else {
          if (v2 != -1 && (0x10001 <= v46)) {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
            if v25 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_104ae639c */ panic!("kuna: unstructured goto to label_104ae639c");
            }
            *(&mut v25[1] as *mut u16) = 0x7470;
            *v25 = 0x6d6f7270;
            *(a0[1] as *mut *mut u32) = v25;
            *(&mut a0[1][8] as *mut u64) = dat_1086b8520;
            *(a0[2] as *mut u64) = dat_1086b8528;
            v9._0_16_ = dat_107ddb630;
            /* kuna: unstructured goto to label_104ae5afc */ panic!("kuna: unstructured goto to label_104ae5afc");
          }
          if (v3 != -1 && (0x10001 <= v47)) {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut u64;
            if v28 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_104ae63a8 */ panic!("kuna: unstructured goto to label_104ae63a8");
            }
            *v28 = CONCAT35(s_1086b8540._70_3_,s_1086b8540._65_5_);
            *((v28 as i64 + 5) as *mut u64) = CONCAT53(s_1086b8540._73_5_,s_1086b8540._70_3_);
            *(a0[1] as *mut *mut u64) = v28;
            *(&mut a0[1][8] as *mut u64) = dat_1086b8500;
            *(a0[2] as *mut u64) = dat_1086b8508;
            v9._0_16_ = dat_1086b8510;
            /* kuna: unstructured goto to label_104ae5afc */ panic!("kuna: unstructured goto to label_104ae5afc");
          }
          v32 = a1[0xf];
          v38 = a1[0xc];
          v24 = v38 == -1;
          if (v32 == 0xffffffffffffffff || (v38 != -1)) {
            v17 = 0xffffffffffffffff as *mut u8;
            v23 = 0;
            v66 = 0;
            if v38 == -1 {
// label_104ae5e94:
              v69 = a1[0x13];
              v74 = a1[0x14];
              v68 = a1[0x12];
              if v68 == 0 {
                v74 = 0;
              }
              v20 = (v68 != 0) as u64;
              v67 = 0;
              v71 = 0;
              v70 = v20;
              v72 = v68;
              v73 = v69;
              __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsE10dying_nextB1w_(&mut v18,&mut v20);
              v33 = CONCAT44(v84,v18);
              if v33 != 0 {
                loop {
                  v41 = v33 + v86 as i64 * 0x18;
                  v43 = *((v41 + 0x218) as *mut i64);
                  v75._0_16_ = *((v41 + 0x220) as *mut [u8; 16]);
                  if v43 == -1 {
                    break;
                  }
                  v34 = (v33 + v86 as i64 * 0x30) as *mut u64;
                  v31 = *v34;
                  v40 = v34[1] as *mut u8;
                  v39 = v34[3];
                  v58 = v34[4] as *mut u8;
                  v36 = v34[5];
                  v77 = SUB168(v75._0_16_,8);
                  v76 = SUB168(v75._0_16_,0);
                  v22 = v43;
                  v9._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v40,v34[2]);
                  v49 = SUB168(v9._0_16_,8);
                  if v49 == 0 {
// label_104ae6324:
                    *(a0[1] as *mut i64) = v43;
                    *(&mut a0[1][8] as *mut u64) = v75._0_8_;
                    *(a0[2] as *mut u64) = v75._8_8_;
                    *a0 = dat_1086b84f0;
                    if v31 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v31,1);
                    }
                    if v39 - 1 <= 0xfffffffffffffffd {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v39,1); // crossjump-dupe
                    }
// label_104ae62d8:
                    __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1w_(&mut v20);
                    v13 = 0;
                    v12 = v24;
                    /* kuna: unstructured goto to label_104ae62e8 */ panic!("kuna: unstructured goto to label_104ae62e8");
                  }
                  if v39 != 0xffffffffffffffff {
                    v10._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v58,v36);
                    v36 = SUB168(v10._0_16_,8);
                    if 0 <= v36 {
                      if v36 != 0 { // branch-flip
                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v36,1) as *mut ();
                        v35 = 1;
                        v15 = v36;
                        if v29 == core::ptr::null_mut__ {
                          /* kuna: unstructured goto to label_104ae630c */ panic!("kuna: unstructured goto to label_104ae630c");
                        }
                        memcpy(v29,SUB168(v10._0_16_,0),v36);
                      }
                      else {
                        v29 = 0x1 as *mut ();
                      }
                      if v39 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v39,1);
                      }
                      v55 = v36;
                      if v36 == 0 {
                        /* kuna: unstructured goto to label_104ae5fb0 */ panic!("kuna: unstructured goto to label_104ae5fb0");
                      }
                      /* kuna: unstructured goto to label_104ae5fbc */ panic!("kuna: unstructured goto to label_104ae5fbc");
                    }
                    v35 = 0;
                    v15 = v39;
// label_104ae630c:
                    v49 = v15;
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v35,v36);
// label_104ae6318:
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v52);
                    v39 = v49;
                    /* kuna: unstructured goto to label_104ae6324 */ panic!("kuna: unstructured goto to label_104ae6324");
                  }
// label_104ae5fb0:
                  v36 = 0xffffffffffffffff;
                  v55 = v54;
                  v29 = v53;
// label_104ae5fbc:
                  v14 = v77;
                  v16 = v76;
                  v58 = v76;
                  if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v76,v77),8) == 0 {
// label_104ae6290:
                    *(a0[1] as *mut i64) = v43;
                    *(&mut a0[1][8] as *mut u64) = v75._0_8_;
                    *(a0[2] as *mut u64) = v75._8_8_;
                    *a0 = dat_107e25290;
                    if v36 != 0xffffffffffffffff {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v36,1);
                    }
                    if v31 != 0 {
                      v58 = v40;
                      v39 = v31;
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v39,1);
                    }
                    /* kuna: unstructured goto to label_104ae62d8 */ panic!("kuna: unstructured goto to label_104ae62d8");
                  }
                  if v14 != core::ptr::null_mut__ {
                    v44 = v16;
                    loop {
                      v42 = &mut v44[1];
                      v37 = *v44 as u32;
                      v39 = v37 as u64;
                      if (*v44 as u8) < b'\0' {
                        if 0xe0 <= v37 { // branch-flip
                          v8 = v44[2] & 0x3f | (v44[1] & 0x3f) << 6;
                          if 0xf0 <= v37 { // branch-flip
                            v42 = &mut v44[4];
                            v39 = (v44[3] & 0x3f | v8 << 6 | (v37 & 7) << 0x12) as u64;
                          }
                          else {
                            v42 = &mut v44[3];
                            v39 = (v8 | (v37 & 0x1f) << 0xc) as u64;
                          }
                        }
                        else {
                          v42 = &mut v44[2];
                          v39 = (v44[1] & 0x3f | (v37 & 0x1f) << 6) as u64;
                        }
                      }
                      v37 = v39 as u32;
                      if v37 <= 0x20 && 1 << (v39 & 0x3f) & 0x100003e00 != 0 {
                        /* kuna: unstructured goto to label_104ae6290 */ panic!("kuna: unstructured goto to label_104ae6290");
                      }
                      if 0x85 <= v37 {
                        v8 = v37 >> 8;
                        if 0x20 <= v8 { // branch-flip
                          if v8 != 0x20 { // branch-flip
                            if (v8 == 0x30 && (v37 == 0x3000)) {
                              /* kuna: unstructured goto to label_104ae6290 */ panic!("kuna: unstructured goto to label_104ae6290");
                            }
                          }
                          else {
                            v7 = (WHITESPACE_MAP[v39 & 0xff] as u8) >> 1;
// label_104ae60f4:
                            if v7 & 1 != 0 {
                              /* kuna: unstructured goto to label_104ae6290 */ panic!("kuna: unstructured goto to label_104ae6290");
                            }
                          }
                        }
                        else {
                          if v8 == 0 {
                            v7 = WHITESPACE_MAP[v39 & 0xff] as u8;
                            /* kuna: unstructured goto to label_104ae60f4 */ panic!("kuna: unstructured goto to label_104ae60f4");
                          }
                          if (v8 == 0x16 && (v37 == 0x1680)) {
                            /* kuna: unstructured goto to label_104ae6290 */ panic!("kuna: unstructured goto to label_104ae6290");
                          }
                        }
                      }
                      v44 = v42;
                      if !(v42 != &mut v16[v14 as i64]) {
                        break;
                      }
                    }
                  }
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v21,&mut v22);
                  if v49 < 0 {
                    /* kuna: unstructured goto to label_104ae6318 */ panic!("kuna: unstructured goto to label_104ae6318");
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut ();
                  if v52 == core::ptr::null_mut__ {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v49);
                  }
                  memcpy(v52,SUB168(v9._0_16_,0),v49);
                  v92 = v55;
                  v85 = v76;
                  v84 = ((v22 as u64) >> 0x20) as u32;
                  v18 = v22 as u32;
                  v86 = v77;
                  v88 = v52;
                  v87 = v49;
                  v89 = v49;
                  v90 = v36;
                  v91 = v29;
                  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceE6insertB1u_(&mut v19,&mut v23,v21,&mut v18);
                  if v19 != 0xffffffffffffffff {
                    if v19 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v19,1);
                    }
                    if v80 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v80,1);
                    }
                    if (v82 != -1 && (v82 != 0)) {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v82,1);
                    }
                  }
                  if v31 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v31,1);
                  }
                  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsE10dying_nextB1w_(&mut v18,&mut v20);
                  v33 = CONCAT44(v84,v18);
                  v54 = v55;
                  v53 = v29;
                  if !(v33 != 0) {
                    break;
                  }
                }
              }
              __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1w_(&mut v20);
              v6 = *(&mut a1[0x15] as *mut u8);
              *(a0[8] as *mut *mut u8) = v62;
              *(&mut a0[8][8] as *mut u64) = v63;
              *(a0[9] as *mut u64) = v64;
              *(&mut a0[9][8] as *mut *mut u8) = v11._0_8_;
              *(a0[10] as *mut i64) = v11._8_8_;
              *(&mut a0[10][8] as *mut i64) = v23;
              *(a0[0xb] as *mut u64) = v65;
              *(&mut a0[0xb][8] as *mut u64) = v66;
              v9._8_8_ = v59 as u64;
              v9._0_8_ = v17 as u64;
              v10._8_8_ = v61 as u64;
              v10._0_8_ = v60;
              a0[6] = v9._0_16_;
              a0[7] = v10._0_16_;
              *(*a0 as *mut i64) = v30;
              *(&mut (*a0)[8] as *mut *mut u8) = v26;
              *(a0[1] as *mut u64) = v51;
              *(&mut a0[1][8] as *mut i64) = v1;
              *(a0[2] as *mut i64) = v4;
              *(&mut a0[2][8] as *mut u64) = v45;
              *(a0[3] as *mut i64) = v2;
              *(&mut a0[3][8] as *mut u64) = v5;
              *(a0[4] as *mut u64) = v46;
              *(&mut a0[4][8] as *mut i64) = v3;
              *(a0[5] as *mut u64) = v50;
              *(&mut a0[5][8] as *mut u64) = v47;
              a0[0xc][0] = v6;
              if v38 != -1 {
                return;
              }
              if (v32 as i64) > 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x10],v32,1);
                return;
              }
              return;
            }
            v33 = a1[0xd];
            __RINvMNtCs8Mbv00yxnRz_4core3stre10split_oncecECshTRkAf01xzq_14agent_profiles(&mut v18,v33,a1[0xe]);
            if CONCAT44(v84,v18) != 0 {
              v49 = v87;
              v29 = v86;
              v9._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(CONCAT44(v84,v18),v85);
              v31 = SUB168(v9._0_16_,8);
              v57 = SUB168(v9._0_16_,0);
              v9._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v29,v49);
              v48 = SUB168(v9._0_16_,8);
              if ((v57 != core::ptr::null_mut__ && (v31 != 0)) && (v48 != 0)) {
                v84 = 0x80000000;
                v18 = 6;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshTRkAf01xzq_14agent_profiles12profile_file16ProfileFileErrorEBF_(&mut v18);
                __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCshTRkAf01xzq_14agent_profiles(&mut v18,v31,0,1,1);
                v40 = v85;
                if v18 & 1 != 0 { // branch-flip
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v85,v86);
                  v48 = v31;
                }
                else {
                  v29 = v86;
                  memcpy(v86,v57,v31);
                  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCshTRkAf01xzq_14agent_profiles(&mut v18,v48,0,1,1);
                  v14 = v86;
                  v16 = v85;
                  v57 = v85;
                  if CONCAT44(v84,v18) != 1 {
                    memcpy(v86,SUB168(v9._0_16_,0),v48);
                    v56 = v32;
                    if v32 != 0xffffffffffffffff {
                      v86 = SUB168(*(&mut a1[0x10] as *mut [u8; 16]),8);
                      v85 = SUB168(*(&mut a1[0x10] as *mut [u8; 16]),0);
                      v84 = (v32 >> 0x20) as u32;
                      v18 = v32 as u32;
                      __RNCNvNtCshTRkAf01xzq_14agent_profiles12profile_file24resolve_profile_settingss2_0B5_(&mut v19,&mut v18);
                      if v19 != 0xffffffffffffffff { // branch-flip
                        if v79 != core::ptr::null_mut__ { // branch-flip
                          v84 = ((v78 as u64) >> 0x20) as u32;
                          v18 = v78 as u32;
                          v85 = v79;
                          v56 = v19;
                        }
                        else {
                          if v19 != 0 {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v19,1);
                          }
                          v56 = 0xffffffffffffffff;
                        }
                      }
                      else {
                        v56 = 0xffffffffffffffff;
                      }
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceEEBZ_(&mut v17);
                    v17 = v40;
                    v59 = v29;
                    v61 = v16;
                    v62 = v14;
                    v64 = v56;
                    v11._4_4_ = v84;
                    v11._0_4_ = v18;
                    v11._8_8_ = v85 as i64;
                    v60 = v31;
                    v63 = v48;
                    if v38 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v38,1);
                    }
                    /* kuna: unstructured goto to label_104ae5e94 */ panic!("kuna: unstructured goto to label_104ae5e94");
                  }
                }
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v57,v86);
                /* kuna: unstructured goto to label_104ae6384 */ panic!("kuna: unstructured goto to label_104ae6384");
              }
            }
            *(*a0 as *mut u64) = 0xfffffffffffffffe;
            *(&mut (*a0)[8] as *mut u64) = 0x8000000000000006;
            if v38 != 0 { // branch-flip
              v13 = 1;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v38,1);
              v12 = 1;
            }
            else {
              v13 = 1;
              v12 = 1;
            }
// label_104ae62e8:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles17ProfileModelRulesEBD_(&mut v17);
            /* kuna: unstructured goto to label_104ae58f4 */ panic!("kuna: unstructured goto to label_104ae58f4");
          }
          *a0 = dat_107e25270;
        }
        v13 = 1;
        v12 = 1;
        v24 = 1;
      }
// label_104ae58f4:
      if ((v3 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v3,1);
      }
      if ((v2 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
      }
      if ((v1 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v1,1);
      }
      if 0xfffffffffffffffe <= ((v30 - 1) as u64) { // branch-flip
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v30,1);
      }
      if !v24 {
        /* kuna: unstructured goto to label_104ae5bbc */ panic!("kuna: unstructured goto to label_104ae5bbc");
      }
    }
  }
  v30 = a1[0xc];
  if (v30 != -1 && (v30 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0xd],v30,1);
  }
// label_104ae5bbc:
  if ((v12 && (v30 = a1[0xf], v30 != -1)) && (v30 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x10],v30,1);
  }
  if v13 {
    v51 = a1[0x12];
    if v51 == 0 {
      v11._8_8_ = 0;
    }
    else {
      v61 = a1[0x13] as *mut u8;
      v11._8_8_ = a1[0x14];
      v59 = core::ptr::null_mut__;
      v63 = 0;
      v60 = v51;
      v64 = v51;
      v11._0_8_ = v61;
    }
    v17 = ((v51 != 0) as u64) as *mut u8;
    v62 = v17;
    __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1w_(&mut v17);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104ae63c4; symbol: __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file25profile_id_from_file_name
// Demangled: agent_profiles::profile_file::profile_id_from_file_name
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file25profile_id_from_file_name(mut a0: *mut u64, mut a1: i64, mut a2: u64)
{
  let mut v1: i64; // stack - 0x80 | x0
  let mut v2: i64; // stack - 0x70 | x8
  let mut v3: u8; // stack - 0x41 | stack - 0x68 | w8
  let mut v4: u64; // stack - 0x60 | x9
  let mut v5: *mut u8; // sp | stack - 0x40 | x8
  let mut v6: u64; // stack - 0x78 | x1
  let mut v7: u8; // stack - 0x68 | w8
  let mut v8: [u8; 7]; // stack - 0x67
  let mut v9: u64; // stack - 0x58 | x8
  let mut v10: u64; // stack - 0x50 | x10
  let mut v11: *mut *const (); // stack - 0x38
  let mut v12: *mut u8; // stack - 0x30 | x8
  let mut v13: *mut *const (); // stack - 0x28
  
  if ((4 <= a2 && (*((a1 + a2 + -4) as *mut i32) == 0x6c6d6f74 && a2 != 4)) && (*((a1 + a2 + -5) as *mut u8) == b'.')) {
    v1 = a1;
    v6 = a2;
    __RNvXs0_CshTRkAf01xzq_14agent_profilesNtB5_14AgentProfileIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v2,a1,a2 - 5);
    if v2 != 0 {
      *a0 = 0xffffffffffffffff;
      a0[1] = v2;
      a0[2] = CONCAT71(v8,v7);
      return;
    }
    v3 = v7;
    v11 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshTRkAf01xzq_14agent_profiles;
    v12 = &mut v3;
    v13 = __RNvXsm_CshTRkAf01xzq_14agent_profilesNtB5_16InvalidProfileIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v5 = &mut v1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4,0x1093eeffe,&mut v5);
    *a0 = v4;
    a0[1] = v9;
    a0[2] = v10;
    return;
  }
  *a0 = 0xfffffffffffffffe;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104af6368; symbol: __RNvNtCshTRkAf01xzq_14agent_profiles6legacy18parse_profile_file
// Demangled: agent_profiles::legacy::parse_profile_file
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshTRkAf01xzq_14agent_profiles6legacy18parse_profile_file(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x138 | stack - 0x140 | stack - 0x168 | stack - 0x170
  let mut v2: [u8; 16]; // d1 | q1 | stack - 0x128 | stack - 0x130 | stack - 0x158 | stack - 0x160
  let mut v3: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x80
  let mut v4: u8; // stack - 0x238 | w24
  let mut v5: u64; // stack - 0x128 | stack - 0x138 | stack - 0x2b8 | x25 | x8
  let mut v6: u64; // d0 | stack - 0x118 | stack - 0x130 | stack - 0x2b0 | x20 | x24
  let mut v7: u64; // q0 | stack - 0x110 | stack - 0x128 | stack - 0x2a8 | x22 | x24 | x25 | x28
  let mut v8: *mut (); // d1 | stack - 0x120 | stack - 0x2a0 | x26 | x9
  let mut v9: u64; // d0 | q1 | stack - 0x108 | stack - 0x118 | stack - 0x298 | stack - 0x2d0 | x1 | x20 | x24 | x8
  let mut v10: u64; // d0 | q0 | stack - 0x110 | stack - 0x290 | stack - 0xf0 | x24 | x27 | x28
  let mut v11: u64; // d0 | stack - 0x100 | stack - 0x280 | x21
  let mut v12: u64; // q0 | stack - 0x278 | stack - 0xf8 | x23
  let mut v13: u64; // d1 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  let mut v14: u64; // d0 | q1 | stack - 0x268 | stack - 0xe8 | x1 | x20
  let mut v15: u64; // d0 | q0 | stack - 0x260 | stack - 0xe0 | x0
  let mut v16: u64; // q0 | stack - 0x258 | stack - 0xd8 | x1 | x9
  let mut v17: u64; // stack - 0x128 | stack - 0x148 | x11 | x22 | x23 | x8 | x9
  let mut v18: u64; // d0 | stack - 0x250 | stack - 0xd0 | x10 | x9
  let mut v19: [u8; 24]; // stack - 0x190
  let mut v20: [u8; 8]; // stack - 0x220
  let mut v21: *mut u64; // x0 | x23
  let mut v22: *mut (); // x0 | x22
  let mut v23: u64; // q0 | stack - 0x100 | stack - 0x140 | stack - 0x2c0 | x21 | x25
  let mut v24: u64; // d0 | stack - 0x130 | stack - 0x148 | stack - 0x1a8 | stack - 0x220 | stack - 0x2c8 | stack - 0xf8 | x23
  let mut v25: u64; // x27
  let mut v26: u64; // q0 | stack - 0x248 | stack - 0xc8 | x10 | x9
  let mut v27: u64; // d0 | stack - 0x240 | stack - 0xc0 | x8
  let mut v28: u64; // q0 | stack - 0x238 | stack - 0xb8 | w24
  let mut v29: u64; // d0 | stack - 0x140 | stack - 0x230
  let mut v30: u64; // q0 | stack - 0x138 | stack - 0x228
  let mut v31: u64; // q0 | stack - 0x140 | stack - 0x218 | stack - 0x2c0 | x25
  let mut v32: u64; // stack - 0x138 | stack - 0x210 | stack - 0x2b8 | x8
  let mut v33: u64; // d0 | stack - 0x130 | stack - 0x208 | stack - 0x2b0 | x24
  let mut v34: i64; // q0 | stack - 0x128 | stack - 0x200 | stack - 0x2a8 | x22 | x25
  let mut v35: *mut (); // d1 | stack - 0x120 | stack - 0x1f8 | stack - 0x2a0 | x26 | x9
  let mut v36: u64; // d0 | q1 | stack - 0x118 | stack - 0x1f0 | stack - 0x298 | x1 | x20
  let mut v37: u64; // d0 | q0 | stack - 0x110 | stack - 0x1e8 | stack - 0x290 | x24 | x28
  let mut v38: i64; // q0 | stack - 0x108 | stack - 0x1e0 | stack - 0x288 | stack - 0x2d0 | x24 | x8 | x9
  let mut v39: u64; // d1 | stack - 0x1c8 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  let mut v40: u64; // stack - 0x148 | stack - 0x1c0 | x22
  let mut v41: u64; // d0 | stack - 0x1b8 | stack - 0x230
  let mut v42: u64; // q0 | stack - 0x1b0 | stack - 0x228
  let mut v43: u64; // stack - 0x130 | stack - 0x1a8 | x23
  let mut v44: u8; // stack - 0x178 | stack - 0x238 | w24
  let mut v45: u64; // d0 | stack - 0x140 | stack - 0x170
  let mut v46: u64; // q0 | stack - 0x138 | stack - 0x168
  let mut v47: u64; // d1 | stack - 0x130 | stack - 0x160
  let mut v48: u64; // q1 | stack - 0x128 | stack - 0x158
  let mut v49: u64; // d0 | q0 | stack - 0x140 | stack - 0x170 | stack - 0x2c0 | x25
  let mut v50: u64; // d0 | q0 | stack - 0x138 | stack - 0x168 | stack - 0x250 | stack - 0x2b8 | stack - 0xd0 | x10 | x8 | x9
  let mut v51: u64; // d0 | d1 | q0 | stack - 0x130 | stack - 0x160 | stack - 0x248 | stack - 0x2b0 | stack - 0xc8 | x10 | x23 | x24 | x9
  let mut v52: u64; // d0 | q0 | q1 | stack - 0x128 | stack - 0x148 | stack - 0x158 | stack - 0x2a8 | x11 | x22 | x25 | x9
  let mut v53: *mut (); // d0 | d1 | q0 | stack - 0x120 | stack - 0x2a0 | x26 | x9
  let mut v54: u64; // d0 | q0 | q1 | stack - 0x118 | stack - 0x250 | stack - 0x298 | stack - 0xd0 | x1 | x10 | x20 | x9
  let mut v55: u64; // d0 | q0 | stack - 0x110 | stack - 0x248 | stack - 0x290 | stack - 0xc8 | x10 | x24 | x28 | x9
  let mut v56: u64; // d0 | q0 | stack - 0x108 | stack - 0x240 | stack - 0x288 | stack - 0x2d0 | stack - 0xc0 | x24 | x8 | x9
  let mut v57: u64; // d0 | stack - 0x100 | stack - 0x280 | x21
  let mut v58: u64; // q0 | stack - 0x278 | stack - 0xf8 | x23
  let mut v59: u64; // d0 | d1 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  let mut v60: u64; // d0 | q0 | q1 | stack - 0x268 | stack - 0xe8 | x1 | x20
  let mut v61: u64; // d0 | q0 | stack - 0x260 | stack - 0xe0 | x0
  let mut v62: u64; // q0 | stack - 0x258 | stack - 0xd8 | x1 | x9
  let mut v63: u64; // d0 | stack - 0x250 | stack - 0xd0
  let mut v64: u64; // q0 | stack - 0x248 | stack - 0xc8
  let mut v65: u64; // d0 | stack - 0x240 | stack - 0xc0
  let mut v66: u64; // q0 | stack - 0x238 | stack - 0xb8
  let mut v67: u64; // d0 | stack - 0xb0
  let mut v68: u64; // q0 | stack - 0xa8
  let mut v69: u64; // d0 | stack - 0xa0
  let mut v70: u64; // q0 | stack - 0x98
  let mut v71: u64; // d0 | stack - 0x90
  let mut v72: u64; // q0 | stack - 0x88
  let mut v73: i64; // d0 | stack - 0x128 | stack - 0x80
  let mut v74: *mut (); // q0 | stack - 0x120 | stack - 0x78
  
  if a2 <= 0x100000 {
    __RINvXs4_NtCsaxfp2fnB50Q_4toml2deNtB6_12DeserializerNtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_structNtNvXNvNtCshTRkAf01xzq_14agent_profiles6legacy1__NtB1Z_21LegacyProfileSettingsNtBP_11Deserialize11deserialize9___VisitorEB21_(&mut v17,a1,a2,0x1086b8db7,0x15,0x10987a9a8,7);
    v24 = v17;
    if v17 == 0xfffffffffffffffe {
      v10 = v59;
      v24 = v58;
      v23 = v57;
      v9 = v56;
      v7 = v55;
      v6 = v54;
      v8 = v53;
      v5 = v52;
      if 0 <= (v54 as i64) { // branch-flip
        if v54 == 0 {
          v22 = 0x1 as *mut ();
// label_104af66c0:
          if v5 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v5,1);
          }
          if v24 - 1 <= 0xfffffffffffffffd {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v24,1);
          }
          if v23 != 0 {
            v21 = (v9 + 8) as *mut u64;
            loop {
              if v21[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v21,v21[-1],1);
              }
              v21 = &mut v21[3];
              v23 -= 1;
              if !(v23 != 0) {
                break;
              }
            }
          }
          if v7 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v7 * 0x18,8);
          }
          a0[2] = v6;
          a0[3] = v22 as u64;
          a0[4] = v6;
          *a0 = dat_107e252d0;
          a0[1] = dat_107e252d8;
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v25 = 1;
        v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1) as *mut ();
        if v22 != core::ptr::null_mut__ {
          memcpy(v22,v8,v6);
          /* kuna: unstructured goto to label_104af66c0 */ panic!("kuna: unstructured goto to label_104af66c0");
        }
      }
      else {
        v25 = 0;
        v24 = v17;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v25,v6);
    }
    v16 = v62;
    v15 = v61;
    v14 = v60;
    v13 = v59;
    v12 = v58;
    v11 = v57;
    v10 = v55;
    v9 = v54;
    v8 = v53;
    v7 = v52;
    v6 = v51;
    v5 = v50;
    v23 = v49;
    v18 = v63;
    v26 = v64;
    v27 = v65;
    v28 = v66;
    if (v57 != 0xffffffffffffffff && (v60 != 0xffffffffffffffff)) {
      a0[1] = 0x8000000000000001;
      *a0 = 0xfffffffffffffffe;
    }
    else {
      if (v60 == 0xffffffffffffffff || (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v61,v62),8) != 0)) {
        __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringNtNtCshTRkAf01xzq_14agent_profiles6legacy19LegacyModelSettingsE6removeeEB1x_(&mut v17,&mut v18,0x1086b8eb7,3);
        v40 = v17;
        if v17 != 0xffffffffffffffff { // branch-flip
          v29 = v49;
          v30 = v50;
          v73 = v52;
          v74 = v53;
          v24 = v51;
        }
        else {
          v24 = 0xffffffffffffffff;
        }
        v31 = v23;
        v33 = v6;
        v34 = v7;
        v32 = v5;
        v35 = v8;
        v4 = v28 as u8;
        v36 = v9;
        v37 = v10;
        v38 = v56;
        v39 = v13;
        v56 = v27;
        if v18 == 0 {
          v56 = 0;
        }
        v17 = (v18 != 0) as u64;
        v49 = 0;
        v50 = v18;
        v51 = v26;
        v53 = core::ptr::null_mut__;
        v54 = v18;
        v55 = v26;
        v52 = v17;
        __RINvXs1o_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB7_8BTreeMapNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB19_B1u_EE9from_iterINtNtNtB2K_8adapters3map3MapINtB7_8IntoIterB19_NtNtB1y_6legacy19LegacyModelSettingsENCNvB4L_18parse_profile_files0_0EEB1y_(v19,&mut v17);
        v44 = v4;
        v41 = v29;
        v42 = v30;
        v3._8_8_ = v74 as u64;
        v3._0_8_ = v73;
        v43 = v24;
        __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file24resolve_profile_settings(&mut v17,v20);
        v45 = v49;
        v46 = v50;
        v47 = v51;
        v48 = v52;
        if v17 != 0xfffffffffffffffe {
          a0[0x11] = v65;
          a0[0x12] = v66;
          a0[0x13] = v67;
          a0[0x14] = v68;
          a0[0x15] = v69;
          a0[0x16] = v70;
          a0[0x17] = v71;
          a0[0x18] = v72;
          a0[9] = v57;
          a0[10] = v58;
          a0[0xb] = v59;
          a0[0xc] = v60;
          a0[0xd] = v61;
          a0[0xe] = v62;
          a0[0xf] = v63;
          a0[0x10] = v64;
          a0[5] = v53 as u64;
          a0[6] = v54;
          a0[7] = v55;
          a0[8] = v56;
          a0[1] = v49;
          a0[2] = v50;
          a0[3] = v51;
          a0[4] = v52;
          a0[0x19] = v14;
          a0[0x1a] = v15;
          a0[0x1b] = v16;
          *a0 = v17;
          return;
        }
        v1._8_8_ = v50;
        v1._0_8_ = v49;
        v2._8_8_ = v52;
        v2._0_8_ = v51;
        *(&mut a0[1] as *mut [u8; 16]) = v1._0_16_;
        *(&mut a0[3] as *mut [u8; 16]) = v2._0_16_;
        *a0 = 0xfffffffffffffffe;
        if v14 == 0xffffffffffffffff {
          return;
        }
        if v14 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v14,1);
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u64;
      if v21 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(&mut v21[2] as *mut u16) = 0x656c;
      *v21 = dat_1086b8df6;
      v21[1] = dat_1086b8dfe;
      *(&mut a0[1] as *mut [u8; 16]) = dat_1086b8d40;
      a0[3] = v21 as u64;
      a0[4] = 0x12;
      *a0 = 0xfffffffffffffffe;
    }
    if v24 - 1 < 0xfffffffffffffffe {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v24,1);
    }
    if v6 - 1 < 0xfffffffffffffffe {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
    }
    if (v9 != 0xffffffffffffffff && (v9 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v9,1);
    }
    if (v11 != 0xffffffffffffffff && (v11 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v11,1);
    }
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v14,1);
    }
    if v18 == 0 {
      v56 = 0;
    }
    else {
      v49 = 0;
      v50 = v18;
      v51 = v26;
      v53 = core::ptr::null_mut__;
      v54 = v18;
      v55 = v26;
      v56 = v27;
    }
    v17 = (v18 != 0) as u64;
    v52 = v17;
    __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1w_(&mut v17);
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u64;
  if v21 != core::ptr::null_mut__ {
    *(&mut v21[1] as *mut u32) = 0x656c6966;
    *v21 = dat_1086b8eab;
    a0[2] = v21 as u64;
    a0[3] = dat_1086b8d50;
    a0[4] = dat_1086b8d58;
    *a0 = dat_107ddb6e0;
    a0[1] = dat_107ddb6e8;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afb9d8; symbol: __RNvCshTRkAf01xzq_14agent_profiles25validate_profile_settings
// Demangled: agent_profiles::validate_profile_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCshTRkAf01xzq_14agent_profiles25validate_profile_settings(mut a0: *mut u64)
{
  let mut v1: i64; // x1
  let mut v2: i64; // stack - 0x78 | x21 | x8
  let mut v3: i64; // x8
  let mut v4: u64; // d0 | stack - 0x70 | x20
  let mut v5: u64; // q0 | stack - 0x68
  let mut v6: i64; // d1 | stack - 0x60 | x9
  let mut v7: i64; // q1 | stack - 0x58 | x9
  let mut v8: u64; // d0 | stack - 0x50
  let mut v9: u64; // q0 | stack - 0x48
  let mut v10: u64; // stack - 0x40 | x8
  
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v2);
  if v2 != -1 {
    v3 = v7 * 8 + 8;
    v1 = v7 + v3 + 9;
    if v7 != 0 && v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6 - v3,v1,8);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1e_(&mut v2);
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v2 * 0xf0,8);
    }
    *a0 = 0xffffffffffffffff;
    return;
  }
  *a0 = v4;
  a0[1] = v5;
  a0[2] = v6;
  a0[3] = v7;
  a0[4] = v8;
  a0[5] = v9;
  a0[6] = v10;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afbaa4; symbol: __RNvMCshTRkAf01xzq_14agent_profilesNtB2_14AgentProfileId6worker
// Demangled: <agent_profiles::AgentProfileId>::worker
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCshTRkAf01xzq_14agent_profilesNtB2_14AgentProfileId6worker()
{
  let mut v1: *mut u64; // x0 | x20
  let mut v2: *mut u64; // x0 | x20
  let mut v3: i64; // x1 | x19
  let mut v4: [u8; 16]; // x1:x0
  
  v4 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,6);
  v3 = SUB168(v4,8);
  v2 = SUB168(v4,0);
  v1 = v2;
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v3,v2) as *mut u64;
  }
  if v1 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v2,v3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v1 = 1;
  v1[1] = 1;
  *(&mut v1[2] as *mut u32) = 0x6b726f77;
  *((v1 as i64 + 0x14) as *mut u16) = 0x7265;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afbb20; symbol: __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7from_id
// Demangled: <agent_profiles::BuiltInProfile>::from_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7from_id(mut a0: *mut u64, mut a1: i64) -> u64 // return-dupe x3
{
  let mut v1: u64; // tmp
  let mut v2: u32; // w8
  let mut v3: u64; // x8
  
  if a1 == 5 {
    v3 = (*(a0 as *mut [u8; 5]) as u64 & 0xff00ff00ff00ff00) >> 8 | (*(a0 as *mut [u8; 5]) as u64 & 0xff00ff00ff00ff) << 8;
    v1 = v3 & 0xffff0000ffff;
    v3 = v1 >> 0x10 | ((v3 & 0xffff0000ffff0000) >> 0x10 | v1 << 0x10) << 0x20;
    v2 = (v3 < 0x73636f7574000000) as u32;
    if 0x73636f7574000001 <= v3 {
      v2 = 0xffffffff;
    }
    if v2 != 0 {
      return 0xff;
    }
    return 1;
  }
  if a1 != 8 {
    if a1 != 6 {
      return 0xff;
    }
    v3 = (*(a0 as *mut [u8; 6]) as u64 & 0xff00ff00ff00ff00) >> 8 | (*(a0 as *mut [u8; 6]) as u64 & 0xff00ff00ff00ff) << 8;
    v1 = v3 & 0xffff0000ffff;
    v3 = v1 >> 0x10 | ((v3 & 0xffff0000ffff0000) >> 0x10 | v1 << 0x10) << 0x20;
    v2 = (v3 < 0x776f726b65720000) as u32;
    if 0x776f726b65720001 <= v3 {
      v2 = 0xffffffff;
    }
    if v2 != 0 {
      return 0xff;
    }
    return 0;
  }
  v3 = (*a0 & 0xff00ff00ff00ff00) >> 8 | (*a0 & 0xff00ff00ff00ff) << 8;
  v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
  v3 = v3 >> 0x20 | v3 << 0x20;
  v2 = (v3 < 0x7265766965776572) as u32;
  if 0x7265766965776573 <= v3 {
    v2 = 0xffffffff;
  }
  if v2 != 0 {
    return 0xff;
  }
  return 2;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afbbd8; symbol: __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7profile
// Demangled: <agent_profiles::BuiltInProfile>::profile
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7profile(mut a0: *mut u64, mut a1: u8)
{
  let mut v1: *mut (); // x0 | x23
  let mut v2: *mut (); // x0 | x25
  let mut v3: *mut u64; // x0 | x21 | x23
  let mut v4: u64; // x1 | x22
  let mut v5: *mut u64; // x0 | x23
  let mut v6: *mut u8; // x24
  let mut v7: *mut (); // x26
  let mut v8: [u8; 16]; // x1:x0
  
  if a1 != 2 { // branch-flip
    if a1 != 1 {
      v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,6);
      v4 = SUB168(v8,8);
      v5 = SUB168(v8,0);
      v3 = v5;
      if v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5) as *mut u64;
      }
      if v3 != core::ptr::null_mut__ {
        *v3 = 1;
        v3[1] = 1;
        *(&mut v3[2] as *mut u32) = 0x6b726f77;
        *((v3 as i64 + 0x14) as *mut u16) = 0x7265;
        v6 = _WorkerScoutReviewerImplements_the_changes_the_parent_specifies__with_full_tool_access_Finds_information_in_the_worktrees_or_on_the_web_and_reports_back__has_terminal_and_web_access_but_no_file_editing_tools_Verifies_work_already_present_in_the_worktrees__regardless_of_who_did_it__and_reports_problems__has_terminal_and_web_access_but_no_file_editing_tools__;
        v4 = 6;
        /* kuna: unstructured goto to label_104afbd44 */ panic!("kuna: unstructured goto to label_104afbd44");
      }
      /* kuna: unstructured goto to label_104afbe10 */ panic!("kuna: unstructured goto to label_104afbe10");
    }
    v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,5);
    v4 = SUB168(v8,8);
    v5 = SUB168(v8,0);
    v3 = v5;
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5) as *mut u64;
    }
    if v3 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104afbe10 */ panic!("kuna: unstructured goto to label_104afbe10");
    }
    *v3 = 1;
    v3[1] = 1;
    *(&mut v3[2] as *mut u32) = 0x756f6373;
    *((v3 as i64 + 0x14) as *mut u8) = 0x74;
    v6 = _ScoutReviewerImplements_the_changes_the_parent_specifies__with_full_tool_access_Finds_information_in_the_worktrees_or_on_the_web_and_reports_back__has_terminal_and_web_access_but_no_file_editing_tools_Verifies_work_already_present_in_the_worktrees__regardless_of_who_did_it__and_reports_problems__has_terminal_and_web_access_but_no_file_editing_tools__;
    v4 = 5;
// label_104afbd44:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,1) as *mut ();
    if v1 != core::ptr::null_mut__ {
      memcpy(v1,v6,v4);
      v6 = *((a1 as u64 * 8 + 0x1086b9378) as *mut *mut u8);
      v7 = *((a1 as u64 * 8 + 0x10987adc0) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1) as *mut ();
      if v2 != core::ptr::null_mut__ {
        memcpy(v2,v7,v6 as u64);
        a0[0x19] = v4;
        *a0 = v4;
        a0[1] = v1 as u64;
        a0[2] = v4;
        a0[3] = v6 as u64;
        a0[4] = v2 as u64;
        a0[5] = v6 as u64;
        a0[6] = 0xffffffffffffffff;
        a0[9] = 0xffffffffffffffff;
        *((a0 as i64 + 0xd4) as *mut bool) = a1 != 1;
        *(&mut a0[0x1a] as *mut bool) = a1 == 0;
        *((a0 as i64 + 0xd1) as *mut u16) = 0x101;
        *((a0 as i64 + 0xd3) as *mut bool) = a1 == 0;
        *((a0 as i64 + 0xd5) as *mut u8) = a1;
        a0[0xc] = 0xffffffffffffffff;
        a0[0x15] = 0;
        a0[0x17] = 0;
        a0[0x18] = v3 as u64;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v6); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,8);
    v4 = SUB168(v8,8);
    v5 = SUB168(v8,0);
    v3 = v5;
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5) as *mut u64;
    }
    if v3 != core::ptr::null_mut__ {
      *v3 = 1;
      v3[1] = 1;
      v3[2] = 0x7265776569766572;
      v6 = _ReviewerImplements_the_changes_the_parent_specifies__with_full_tool_access_Finds_information_in_the_worktrees_or_on_the_web_and_reports_back__has_terminal_and_web_access_but_no_file_editing_tools_Verifies_work_already_present_in_the_worktrees__regardless_of_who_did_it__and_reports_problems__has_terminal_and_web_access_but_no_file_editing_tools__;
      v4 = 8;
      /* kuna: unstructured goto to label_104afbd44 */ panic!("kuna: unstructured goto to label_104afbd44");
    }
// label_104afbe10:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v5,v4);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v4);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v6);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afbe34; symbol: __RNvMs4_CshTRkAf01xzq_14agent_profilesNtB5_17ProfileModelRules26choice_for_parent_provider
// Demangled: <agent_profiles::ProfileModelRules>::choice_for_parent_provider
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CshTRkAf01xzq_14agent_profilesNtB5_17ProfileModelRules26choice_for_parent_provider(mut a0: *mut i64, mut a1: *mut (), mut a2: u64) -> *mut i64
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x28 | x8
  let mut v3: u64; // x2 | x20 | x8
  let mut v4: *mut i64; // stack - 0x68 | x0 | x24 | x8
  let mut v5: u64; // x8
  let mut v6: u16; // tmp
  let mut v7: i32; // w0
  let mut v8: i64; // x19 | x28 | x8
  let mut v9: i64; // x22
  let mut v10: i64; // x23
  let mut v11: *mut i64; // x24
  let mut v12: u64; // x25 | x26
  let mut v13: i64; // x27
  
  v9 = a0[9];
  if v9 != 0 {
    v10 = a0[10];
    loop {
      v6 = *((v9 + 0x42a) as *mut u16);
      v11 = (v9 + 200) as *mut i64;
      v13 = v6 as u64 * 0x18;
      v12 = 0xffffffffffffffff;
      v8 = v9 + 8;
      loop {
        if v13 == 0 {
          v12 = v6 as u64;
          /* kuna: unstructured goto to label_104afbee0 */ panic!("kuna: unstructured goto to label_104afbee0");
        }
        v2 = v8 + 0x18;
        v5 = *((v8 + 0x10) as *mut u64);
        v3 = a2;
        if v5 <= a2 {
          v3 = v5;
        }
        v7 = memcmp(a1,*((v8 + 8) as *mut *mut ()),v3);
        v8 = a2 - v5;
        if v7 != 0 {
          v8 = v7 as i64;
        }
        v1 = 0 < v8;
        if v8 <= -1 {
          v1 = 0xff;
        }
        v11 = &mut v11[9];
        v12 += 1;
        v13 -= 0x18;
        v8 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        /* kuna: unstructured goto to label_104afbf04 */ panic!("kuna: unstructured goto to label_104afbf04");
      }
// label_104afbee0:
      if v10 == 0 {
        /* kuna: unstructured goto to label_104afbefc */ panic!("kuna: unstructured goto to label_104afbefc");
      }
      v9 = *((v9 + v12 * 8 + 0x430) as *mut i64);
      v10 -= 1;
    }
  }
  v11 = core::ptr::null_mut__;
// label_104afbf04:
  v4 = core::ptr::null_mut__;
  if *a0 != -1 {
    v4 = a0;
  }
  if v11 != core::ptr::null_mut__ {
    v4 = v11;
  }
  return v4;
// label_104afbefc:
  v11 = core::ptr::null_mut__;
  /* kuna: unstructured goto to label_104afbf04 */ panic!("kuna: unstructured goto to label_104afbf04");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afbf38; symbol: __RNvMs6_CshTRkAf01xzq_14agent_profilesNtB5_12AgentProfile17layered_with_file
// Demangled: <agent_profiles::AgentProfile>::layered_with_file
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_CshTRkAf01xzq_14agent_profilesNtB5_12AgentProfile17layered_with_file(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: *mut [u8; 16])
{
  let mut v1: [u64; 3]; // stack - 0x58 | stack - 0x68 | stack - 0x78 | stack - 0x88 | x9
  let mut v2: i64; // stack - 0x58 | stack - 0x78 | x1 | x9
  let mut v3: u64; // d0 | q0
  let mut v4: u64; // d1 | q0
  let mut v5: u64; // d1 | q1
  let mut v6: u64; // q1
  let mut v7: u64; // d2 | q2
  let mut v8: u64; // d3 | q2
  let mut v9: u64; // q3
  let mut v10: u64; // stack - 0x50 | stack - 0x70 | x10
  let mut v11: u64; // stack - 0x68 | stack - 0x88 | x9
  let mut v12: u64; // stack - 0x60
  let mut v13: i64; // stack - 0x58 | stack - 0x78 | x9
  let mut v14: u64; // stack - 0x50 | stack - 0x70 | x10
  let mut v15: u64; // stack - 0x48 | x8
  
  if *(*a2 as *mut i64) != -1 {
    if *(*a1 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a1 as i64 + 8) as *mut u64),*(*a1 as *mut i64),1);
    }
    *a1 = *a2;
    *(a1[1] as *mut u64) = *(a2[1] as *mut u64);
  }
  if *(*(&mut a2[1][8] as *mut [u8; 16]) as *mut i64) != -1 {
    v2 = *(*(&mut a1[1][8] as *mut [u8; 16]) as *mut i64);
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[2] as *mut u64),v2,1);
    }
    *(&mut a1[1][8] as *mut [u8; 16]) = *(&mut a2[1][8] as *mut [u8; 16]);
    *(&mut a1[2][8] as *mut u64) = *(&mut a2[2][8] as *mut u64);
  }
  if *(*(&mut a2[4][8] as *mut [u8; 16]) as *mut i64) != -1 {
    v2 = *(a1[3] as *mut i64);
    if v2 != -1 && v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[3][8] as *mut u64),v2,1);
    }
    a1[3] = *(&mut a2[4][8] as *mut [u8; 16]);
    *(a1[4] as *mut u64) = *(&mut a2[5][8] as *mut u64);
  }
  if *(a2[3] as *mut i64) != -1 {
    v2 = *(*(&mut a1[4][8] as *mut [u8; 16]) as *mut i64);
    if (v2 != -1 && (v2 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[5] as *mut u64),v2,1);
    }
    *(&mut a1[4][8] as *mut [u8; 16]) = a2[3];
    *(&mut a1[5][8] as *mut u64) = *(a2[4] as *mut u64);
  }
  if a2[0xc][0] != 0x2 {
    a1[0xd][4] = a2[0xc][0];
  }
  v2 = *(a1[6] as *mut i64);
  if v2 != -1 {
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[6][8] as *mut u64),v2,1);
    }
    if *(&mut a1[7][8] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[8] as *mut u64),*(&mut a1[7][8] as *mut i64),1);
    }
    v2 = *(a1[9] as *mut i64);
    if (v2 != -1 && (v2 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[9][8] as *mut u64),v2,1);
    }
  }
  v2 = *(&mut a1[10][8] as *mut i64);
  if v2 == 0 {
    v15 = 0;
  }
  else {
    v10 = *(a1[0xb] as *mut u64);
    v15 = *(&mut a1[0xb][8] as *mut u64);
    v1[1] = 0;
    v12 = 0;
    v1[2] = v2;
    v13 = v2;
    v14 = v10;
  }
  v1[0] = (v2 != 0) as u64;
  v11 = v1[0];
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1u_(v1);
  v5 = *(&mut a2[6][8] as *mut u64);
  v3 = *(a2[7] as *mut u64);
  v4 = *(&mut a2[7][8] as *mut u64);
  *(a1[6] as *mut u64) = *(a2[6] as *mut u64);
  *(&mut a1[6][8] as *mut u64) = v5;
  *(a1[7] as *mut u64) = v3;
  *(&mut a1[7][8] as *mut u64) = v4;
  v5 = *(&mut a2[8][8] as *mut u64);
  v3 = *(a2[9] as *mut u64);
  v4 = *(&mut a2[9][8] as *mut u64);
  *(a1[8] as *mut u64) = *(a2[8] as *mut u64);
  *(&mut a1[8][8] as *mut u64) = v5;
  *(a1[9] as *mut u64) = v3;
  *(&mut a1[9][8] as *mut u64) = v4;
  v3 = *(&mut a2[10][8] as *mut u64);
  v4 = *(a2[0xb] as *mut u64);
  v5 = *(&mut a2[0xb][8] as *mut u64);
  *(a1[10] as *mut u64) = *(a2[10] as *mut u64);
  *(&mut a1[10][8] as *mut u64) = v3;
  *(a1[0xb] as *mut u64) = v4;
  *(&mut a1[0xb][8] as *mut u64) = v5;
  v3 = *((*a1 as i64 + 8) as *mut u64);
  v4 = *(a1[1] as *mut u64);
  v5 = *(&mut a1[1][8] as *mut u64);
  *a0 = *(*a1 as *mut u64);
  a0[1] = v3;
  a0[2] = v4;
  a0[3] = v5;
  v3 = *(a1[2] as *mut u64);
  v4 = *(&mut a1[2][8] as *mut u64);
  v5 = *(a1[3] as *mut u64);
  v6 = *(&mut a1[3][8] as *mut u64);
  v7 = *(&mut a1[4][8] as *mut u64);
  v8 = *(a1[5] as *mut u64);
  v9 = *(&mut a1[5][8] as *mut u64);
  a0[8] = *(a1[4] as *mut u64);
  a0[9] = v7;
  a0[10] = v8;
  a0[0xb] = v9;
  a0[4] = v3;
  a0[5] = v4;
  a0[6] = v5;
  a0[7] = v6;
  v3 = *(a1[6] as *mut u64);
  v4 = *(&mut a1[6][8] as *mut u64);
  v5 = *(a1[7] as *mut u64);
  v6 = *(&mut a1[7][8] as *mut u64);
  v7 = *(&mut a1[8][8] as *mut u64);
  v8 = *(a1[9] as *mut u64);
  v9 = *(&mut a1[9][8] as *mut u64);
  a0[0x10] = *(a1[8] as *mut u64);
  a0[0x11] = v7;
  a0[0x12] = v8;
  a0[0x13] = v9;
  a0[0xc] = v3;
  a0[0xd] = v4;
  a0[0xe] = v5;
  a0[0xf] = v6;
  v3 = *(a1[10] as *mut u64);
  v4 = *(&mut a1[10][8] as *mut u64);
  v5 = *(a1[0xb] as *mut u64);
  v6 = *(&mut a1[0xb][8] as *mut u64);
  v7 = *(a1[0xc] as *mut u64);
  v8 = *(&mut a1[0xc][8] as *mut u64);
  a0[0x1a] = *(a1[0xd] as *mut u64);
  a0[0x16] = v5;
  a0[0x17] = v6;
  a0[0x18] = v7;
  a0[0x19] = v8;
  a0[0x14] = v3;
  a0[0x15] = v4;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afc150; symbol: __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings
// Demangled: <agent_profiles::AgentProfileSet>::from_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(mut a0: *mut [u8; 16], mut a1: *mut i64) // return-dupe x2
{
  let mut v1: *mut u16; // tmp
  let mut v2: u32; // stack - 0x120 | stack - 0x52c | w10 | w9
  let mut v3: u8; // stack - 0x11b | stack - 0x530 | w8 | w9
  let mut v4: [u8; 16]; // q0 | stack - 0x1dd | stack - 0x1de | stack - 0x1e0 | stack - 0x3b0
  let mut v5: [u8; 16]; // q0 | ram 0x106fe71c0 | stack - 0x550
  let mut v6: i64; // d1 | stack - 0x510 | x8
  let mut v7: *mut i64; // d0 | stack - 0x1d0 | stack - 0x1f0 | x21 | x8 | x9
  let mut v8: *mut i64; // d0 | d1 | stack - 0x2d0 | stack - 0x3b0 | stack - 0x3f0 | stack - 0x518 | stack - 0x90 | stack - 0x98 | x8 | x9
  let mut v9: *mut i64; // stack - 0x1f0 | stack - 0x3b0 | stack - 0x4b8 | x21 | x8
  let mut v10: u64; // q1 | stack - 0x4d8
  let mut v11: *mut i64; // d0 | d1 | stack - 0x1e8 | stack - 0x2d0 | stack - 0x3b0 | stack - 0x3f0 | stack - 0x4b8 | stack - 0x4c8 | x10 | x21 | x26 | x28 | x8
  let mut v12: *mut i64; // stack - 0x98 | x22 | x23 | x26 | x27 | x28 | x8
  let mut v13: [u64; 2]; // stack - 0x240
  let mut v14: *mut i64; // stack - 0x2d0 | stack - 0x4c8 | x21 | x8
  let mut v15: [u8; 32]; // d0 | q0 | stack - 0x100 | stack - 0x1e0 | x8
  let mut v16: [u8; 16]; // d0 | q0 | stack - 0xe0
  let mut v17: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x3f0 | stack - 0x4b0
  let mut v18: *mut i64; // d0 | q0 | stack - 0x148
  let mut v19: i64; // x0 | x19 | x21 | x23 | x8
  let mut v20: i64; // stack - 0x2c0 | tmp_ldxn | x1 | x19 | x24 | x8
  let mut v21: u64; // x8
  let mut v22: i64; // stack - 0x528 | x10 | x8
  let mut v23: *mut i64; // stack - 0x160 | stack - 0x3b0 | x10 | x23
  let mut v24: i64; // x19 | x21 | x8
  let mut v25: u64; // x20 | x22
  let mut v26: *mut i64; // stack - 0x130 | stack - 0x1f0 | stack - 0x2c8 | x0 | x21 | x23 | x24 | x9
  let mut v27: u64; // x20 | x22
  let mut v28: u8; // stack - 0x11c | stack - 0x228 | stack - 0x2c8 | stack - 0x520 | w19 | w26 | w8 | w9
  let mut v29: *mut i64; // stack - 0x1a8 | stack - 0x3b0 | stack - 0x518 | x26 | x8
  let mut v30: *mut i64; // stack - 0x190 | stack - 0x98 | x26
  let mut v31: *mut i64; // stack - 0x2a0 | stack - 0x4c8 | stack - 0x518 | stack - 0x98 | x21 | x27 | x8
  let mut v32: *mut i64; // stack - 0x128 | stack - 0x270 | stack - 0x4a0 | stack - 0x98 | x22 | x26 | x27
  let mut v33: *mut i64; // stack - 0x1e0 | stack - 0x288 | stack - 0x4c0 | stack - 0x98 | x22 | x28
  let mut v34: *mut i64; // stack - 0x1c0 | stack - 0x258 | stack - 0x3b0 | stack - 0x98 | x23 | x28
  let mut v35: *mut i64; // stack - 0x2b8 | stack - 0x520 | stack - 0x98 | x8
  let mut v36: *mut i64; // stack - 0x518 | stack - 0x98 | x8 | x9
  let mut v37: u64; // q1 | stack - 0x508
  let mut v38: u64; // d0 | stack - 0x500
  let mut v39: i64; // q0 | stack - 0x4f8 | x9
  let mut v40: i64; // d0 | stack - 0x4f0 | x9
  let mut v41: u64; // q0 | stack - 0x4e8
  let mut v42: u64; // d1 | stack - 0x4e0 | x8
  let mut v43: u64; // stack - 0x4d0 | x8
  let mut v44: *mut i64; // stack - 0x1e0 | stack - 0x2c8 | stack - 0x4c0 | x22 | x9
  let mut v45: *mut i64; // d0 | stack - 0x1e8 | stack - 0x3b0 | stack - 0x4b0
  let mut v46: *mut i64; // q0 | stack - 0x3a8 | stack - 0x4a8
  let mut v47: *mut i64; // d1 | stack - 0x1d8 | stack - 0x3a0 | stack - 0x4a0 | x22
  let mut v48: *mut i64; // d0 | q1 | stack - 0x1d0 | stack - 0x398 | stack - 0x498
  let mut v49: *mut i64; // q0 | stack - 0x490
  let mut v50: *mut i64; // stack - 0x488 | x1
  let mut v51: *mut i64; // stack - 0x1b8 | stack - 0x380 | stack - 0x480 | x8
  let mut v52: *mut i64; // d1 | stack - 0x1b0 | stack - 0x478
  let mut v53: *mut i64; // q1 | stack - 0x1a8 | stack - 0x470 | x1
  let mut v54: *mut i64; // d0 | d1 | stack - 0x1a0 | stack - 0x468
  let mut v55: *mut i64; // q0 | q1 | stack - 0x198 | stack - 0x460
  let mut v56: *mut i64; // d0 | d2 | stack - 0x190 | stack - 0x458 | x1
  let mut v57: *mut i64; // q0 | q2 | stack - 0x188 | stack - 0x450
  let mut v58: *mut i64; // d1 | d3 | stack - 0x180 | stack - 0x448
  let mut v59: *mut i64; // q1 | q3 | stack - 0x178 | stack - 0x440 | x1
  let mut v60: *mut i64; // d1 | stack - 0x170 | stack - 0x438
  let mut v61: u64; // q1 | stack - 0x168 | stack - 0x430
  let mut v62: *mut i64; // d0 | stack - 0x160 | stack - 0x428 | x1
  let mut v63: u64; // q0 | stack - 0x158 | stack - 0x420
  let mut v64: *mut i64; // d1 | stack - 0x418
  let mut v65: *mut i64; // q0 | q1 | stack - 0x148 | stack - 0x1c0 | stack - 0x1e0 | stack - 0x410 | x9
  let mut v66: *mut i64; // d1 | d2 | stack - 0x140 | stack - 0x408 | x10
  let mut v67: *mut i64; // q1 | q2 | stack - 0x138 | stack - 0x400 | x8
  let mut v68: *mut i64; // stack - 0x130 | stack - 0x3f8 | x8
  let mut v69: [u8; 16]; // d1 | d2 | q1 | stack - 0x2b0 | stack - 0x2c0 | stack - 0x3e0 | stack - 0x4a0 | x8
  let mut v70: [u8; 16]; // q0 | q2 | stack - 0x1c8 | stack - 0x3d0 | stack - 0x490
  let mut v71: *mut i64; // q0 | stack - 0x1b8 | stack - 0x1d0 | stack - 0x2a0 | stack - 0x380 | stack - 0x3c0 | x8
  let mut v72: *mut i64; // d0 | q0 | q1 | stack - 0x1e0 | stack - 0x2c8 | stack - 0x3a8 | stack - 0x3e8 | stack - 0x4a8 | stack - 0x4b0 | stack - 0x4c0 | stack - 0x80 | x22
  let mut v73: *mut i64; // d1 | q0 | stack - 0x1d8 | stack - 0x3a0 | stack - 0x4a8 | stack - 0x78
  let mut v74: *mut i64; // q1 | stack - 0x1d0 | stack - 0x398 | stack - 0x4a0 | x22
  let mut v75: *mut i64; // d0 | q0 | stack - 0x2b0 | stack - 0x390 | stack - 0x3d0 | stack - 0x498
  let mut v76: *mut i64; // d0 | q0 | stack - 0x1d8 | stack - 0x2a8 | stack - 0x388 | stack - 0x3c8 | stack - 0x490
  let mut v77: [u8; 16]; // q2 | stack - 0x380
  let mut v78: [u8; 16]; // q3 | stack - 0x370
  let mut v79: *mut i64; // d1 | stack - 0x198 | stack - 0x360 | stack - 0x468
  let mut v80: *mut i64; // q1 | stack - 0x190 | stack - 0x358 | stack - 0x460
  let mut v81: *mut i64; // d0 | d2 | stack - 0x188 | stack - 0x350 | stack - 0x458
  let mut v82: *mut i64; // q0 | q2 | stack - 0x180 | stack - 0x348 | stack - 0x450
  let mut v83: *mut i64; // d1 | d3 | stack - 0x178 | stack - 0x340 | stack - 0x448
  let mut v84: *mut i64; // q1 | q3 | stack - 0x170 | stack - 0x338 | stack - 0x440
  let mut v85: [u8; 16]; // d0 | q4 | stack - 0x168 | stack - 0x330 | stack - 0x430
  let mut v86: *mut i64; // d0 | stack - 0x320 | stack - 0x428
  let mut v87: u64; // q0 | q1 | stack - 0x150 | stack - 0x318 | stack - 0x420
  let mut v88: *mut i64; // d0 | d1 | stack - 0x148 | stack - 0x310 | stack - 0x418
  let mut v89: *mut i64; // q0 | q1 | stack - 0x140 | stack - 0x308 | stack - 0x410
  let mut v90: *mut i64; // d1 | d2 | stack - 0x138 | stack - 0x300 | stack - 0x408
  let mut v91: *mut i64; // q1 | q2 | stack - 0x130 | stack - 0x2f8 | stack - 0x400
  let mut v92: *mut i64; // d0 | stack - 0x128 | stack - 0x2f0 | stack - 0x3f8 | x8
  let mut v93: u64; // q0 | stack - 0x2e8
  let mut v94: u64; // stack - 0x118 | stack - 0x2e0 | x8
  let mut v95: *mut i64; // q0 | q1 | stack - 0x2c8 | stack - 0x3a8 | stack - 0x3e8 | stack - 0x88 | w19 | x23 | x9
  let mut v96: [u8; 16]; // d0 | d1 | d2 | q0 | stack - 0x108 | stack - 0x2c0 | stack - 0x3e0 | stack - 0x3f0 | x24
  let mut v97: [u8; 16]; // q0 | q1 | stack - 0x2b0 | stack - 0x3e0 | stack - 0xc0 | x8
  let mut v98: *mut i64; // q0 | stack - 0x1d0 | stack - 0x2a0 | stack - 0x380 | stack - 0x3c0 | stack - 0x98 | x27 | x8
  let mut v99: u64; // d0 | stack - 0x298 | stack - 0xb0
  let mut v100: u64; // q0 | stack - 0x290 | stack - 0xa8
  let mut v101: *mut i64; // stack - 0x288 | stack - 0x98 | x28
  let mut v102: u64; // d0 | stack - 0x280 | stack - 0x80
  let mut v103: u64; // q0 | stack - 0x278 | stack - 0x78
  let mut v104: *mut i64; // stack - 0x270 | stack - 0x98 | x22
  let mut v105: u64; // d0 | stack - 0x100 | stack - 0x268
  let mut v106: u64; // q0 | stack - 0x260 | stack - 0xf8
  let mut v107: *mut i64; // stack - 0x258 | stack - 0x98 | x23
  let mut v108: [u8; 16]; // q0 | stack - 0x250 | stack - 0xe0
  let mut v109: u64; // stack - 0x230
  let mut v110: u8; // stack - 0x228 | w26
  let mut v111: *mut i64; // d0 | q0 | q1 | q2 | stack - 0x1d8 | stack - 0x1e8 | stack - 0x2b8 | stack - 0x3b0 | stack - 0x3d8 | x8
  let mut v112: u16; // stack - 0x1e0
  let mut v113: u8; // stack - 0x1de
  let mut v114: [u8; 5]; // stack - 0x1dd
  let mut v115: *mut i64; // d0 | d1 | d2 | q0 | stack - 0x1d8 | stack - 0x1e8 | stack - 0x2a8 | stack - 0x388 | stack - 0x3a0 | stack - 0x3c8 | stack - 0x408 | x10 | x8
  let mut v116: *mut i64; // q0 | q1 | stack - 0x1d0 | stack - 0x1f0 | stack - 0x2a0 | stack - 0x380 | stack - 0x398 | stack - 0x3c0 | x8 | x9
  let mut v117: [u8; 16]; // d0 | q0 | ram 0x106fe71c0 | stack - 0x1c8 | stack - 0x388 | stack - 0x390 | stack - 0x550 | stack - 0xd0 | x8
  let mut v118: *mut i64; // d1 | d2 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x380 | stack - 0x408 | stack - 0x4c0 | x10 | x22 | x8
  let mut v119: *mut i64; // d1 | q1 | q2 | stack - 0x1b0 | stack - 0x378 | stack - 0x400 | x8
  let mut v120: *mut i64; // d0 | q1 | stack - 0x1a8 | stack - 0x370 | stack - 0x3b0 | stack - 0x518 | x26 | x8
  let mut v121: *mut i64; // d0 | q0 | stack - 0x1a0 | stack - 0x368
  let mut v122: *mut i64; // d1 | q0 | stack - 0x198
  let mut v123: *mut i64; // d0 | q1 | stack - 0x190 | stack - 0x98 | x26
  let mut v124: *mut i64; // d0 | d1 | q0 | stack - 0x188 | stack - 0x2d0 | stack - 0x90
  let mut v125: *mut i64; // d1 | q0 | q1 | stack - 0x180 | stack - 0x2c8 | stack - 0x88
  let mut v126: *mut i64; // d1 | q1 | stack - 0x178
  let mut v127: *mut i64; // d1 | q1 | stack - 0x170
  let mut v128: u64; // d0 | q1 | stack - 0x168 | stack - 0x2b0 | stack - 0x330 | x8
  let mut v129: *mut i64; // d0 | q0 | stack - 0x160 | stack - 0x328 | stack - 0x3b0 | x10 | x23
  let mut v130: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x158 | stack - 0x80
  let mut v131: *mut i64; // d1 | q0 | stack - 0x140
  let mut v132: *mut i64; // d1 | q1 | stack - 0x138
  let mut v133: *mut i64; // q1 | stack - 0x130 | stack - 0x4c8 | x21 | x24 | x8
  let mut v134: *mut i64; // d0 | stack - 0x128 | stack - 0x1e0 | stack - 0x4c0 | x22 | x27
  let mut v135: u32; // stack - 0x120 | stack - 0x52c | w10 | w9
  let mut v136: u8; // stack - 0x11c | stack - 0x520 | w8 | w9
  let mut v137: u8; // stack - 0x11b | stack - 0x530 | w8 | w9
  let mut v138: u16; // stack - 0x11a
  let mut v139: u64; // stack - 0x118 | x8
  let mut v140: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0x2c0
  let mut v141: u64; // stack - 0x1c8 | stack - 0xd0 | x8
  let mut v142: [u8; 16]; // d1 | q0 | q1 | stack - 0xc0
  let mut v143: *mut i64; // d0 | stack - 0x2d0 | stack - 0x90
  let mut v144: *mut i64; // q0 | stack - 0x2c8 | stack - 0x88
  let mut v145: [u8; 24]; // d0 | q0 | stack - 0xb0
  let mut v146: [u8; 32]; // d0 | q0 | stack - 0x80
  
  v111 = SUB168(dat_106fe7110,8);
  v7 = SUB168(dat_106fe7110,0);
  v112 = 0x100;
  v113 = 2;
  __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtBQ_12AgentProfileEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1A_EE9from_iterINtNtNtB21_8adapters3map3MapINtNtNtB23_5array4iter8IntoIterNtBQ_14BuiltInProfileKj3_ENCNvMs7_BQ_NtBQ_15AgentProfileSet8built_in0EEBQ_(&mut v6,&mut v7);
  v5._0_16_ = dat_106fe71c0;
  v20 = *a1;
  if (v20 != 0 && (v22 = a1[2], v22 != 0)) {
    v24 = 0;
    v25 = a1[1];
    loop {
      if v24 != 0 { // branch-flip
        if *((v24 + 0x8a2) as *mut u16) <= v25 {
          /* kuna: unstructured goto to label_104afc348 */ panic!("kuna: unstructured goto to label_104afc348");
        }
// label_104afc314:
        v19 = v24;
        v27 = v25;
      }
      else {
        while  {
          v24 = v20;
          v25 != 0
        } {
          v25 -= 1;
          v20 = *((v24 + 0x8a8) as *mut i64);
        }
        v20 = 0;
        v25 = 0;
        if *((v24 + 0x8a2) as *mut i16) != 0 {
          /* kuna: unstructured goto to label_104afc314 */ panic!("kuna: unstructured goto to label_104afc314");
        }
// label_104afc348:
        loop {
          v19 = *((v24 + 0x790) as *mut i64);
          if v19 == 0 {
            /* kuna: unstructured goto to label_104afcbf0 */ panic!("kuna: unstructured goto to label_104afcbf0");
          }
          v20 += 1;
          v1 = (v24 + 0x8a0) as *mut u16;
          v27 = *v1 as u64;
          v24 = v19;
          if !(*((v19 + 0x8a2) as *mut u16) <= *v1) {
            break;
          }
        }
      }
      if v20 != 0 { // branch-flip
        v26 = (v19 + v27 * 8 + 0x8b0) as *mut i64;
        loop {
          v24 = *v26;
          v26 = (v24 + 0x8a8) as *mut i64;
          v20 -= 1;
          if !(v20 != 0) {
            break;
          }
        }
        v25 = 0;
      }
      else {
        v25 = v27 + 1;
        v24 = v19;
      }
      v20 = v19 + v27 * 0x18;
      __RNvXs0_CshTRkAf01xzq_14agent_profilesNtB5_14AgentProfileIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v8,*((v20 + 0x7a0) as *mut u64),*((v20 + 0x7a8) as *mut u64));
      if v8 == core::ptr::null_mut__ {
        v28 = v95._0_1_;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,v20 + 0x798);
        *(a0[1] as *mut *mut i64) = v7;
        *(&mut a0[1][8] as *mut *mut i64) = v111;
        *(a0[2] as *mut u64) = CONCAT53(v114,CONCAT12(v113,v112));
        a0[2][8] = v28;
        *a0 = dat_107e61230;
        /* kuna: unstructured goto to label_104afca28 */ panic!("kuna: unstructured goto to label_104afca28");
      }
      v26 = (v19 + v27 * 0xb0) as *mut i64;
      v14 = v8;
      v44 = v95;
      if *v26 != -1 {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v26);
        v36 = v12;
        v140._8_8_ = v144 as u64;
        v140._0_8_ = v143 as u64;
        v35 = v26[3] as *mut i64;
        v31 = v36;
        if v35 == 0xffffffffffffffff as *mut i64 {
          /* kuna: unstructured goto to label_104afc4fc */ panic!("kuna: unstructured goto to label_104afc4fc");
        }
// label_104afc404:
        v36 = v31;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v26[3]);
        v35 = v12;
        v142._8_8_ = v144 as u64;
        v142._0_8_ = v143 as u64;
        v28 = *(&mut v26[0x15] as *mut u8);
        if v26[6] == -1 {
          /* kuna: unstructured goto to label_104afc514 */ panic!("kuna: unstructured goto to label_104afc514");
        }
// label_104afc434:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v26[6]);
        v145._8_8_ = v144 as u64;
        v145._0_8_ = v143 as u64;
        v31 = v12;
        if v26[9] == -1 {
          /* kuna: unstructured goto to label_104afc528 */ panic!("kuna: unstructured goto to label_104afc528");
        }
// label_104afc45c:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v26[9]);
        v146._8_8_ = v144 as u64;
        v146._0_8_ = v143 as u64;
        v33 = v12;
        if v26[0xc] == -1 {
          /* kuna: unstructured goto to label_104afc53c */ panic!("kuna: unstructured goto to label_104afc53c");
        }
// label_104afc484:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v26[0xc]);
        v15._8_8_ = v144 as u64;
        v15._0_8_ = v143 as u64;
        v32 = v12;
        if v26[0xf] == -1 {
          /* kuna: unstructured goto to label_104afc550 */ panic!("kuna: unstructured goto to label_104afc550");
        }
// label_104afc4ac:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v26[0xf]);
        v16._8_8_ = v144 as u64;
        v16._0_8_ = v143 as u64;
        v34 = v12;
        if v26[0x14] == 0 {
          /* kuna: unstructured goto to label_104afc55c */ panic!("kuna: unstructured goto to label_104afc55c");
        }
// label_104afc4cc:
        if v26[0x12] != 0 {
          __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsNtNtBe_5alloc6GlobalEB2x_(v13,v26[0x12],v26[0x13]);
          /* kuna: unstructured goto to label_104afc568 */ panic!("kuna: unstructured goto to label_104afc568");
        }
// label_104afcbe4:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10987a630);
// label_104afcbf0:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10987a5c8);
        (*(SoftwareBreakpoint(1,0x104afcc00) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v35 = v26[3] as *mut i64;
      v36 = 0xffffffffffffffff as *mut i64;
      v31 = 0xffffffffffffffff as *mut i64;
      if v35 != 0xffffffffffffffff as *mut i64 {
        /* kuna: unstructured goto to label_104afc404 */ panic!("kuna: unstructured goto to label_104afc404");
      }
// label_104afc4fc:
      v28 = *(&mut v26[0x15] as *mut u8);
      if v26[6] != -1 {
        /* kuna: unstructured goto to label_104afc434 */ panic!("kuna: unstructured goto to label_104afc434");
      }
// label_104afc514:
      v31 = 0xffffffffffffffff as *mut i64;
      if v26[9] != -1 {
        /* kuna: unstructured goto to label_104afc45c */ panic!("kuna: unstructured goto to label_104afc45c");
      }
// label_104afc528:
      v33 = 0xffffffffffffffff as *mut i64;
      if v26[0xc] != -1 {
        /* kuna: unstructured goto to label_104afc484 */ panic!("kuna: unstructured goto to label_104afc484");
      }
// label_104afc53c:
      v32 = 0xffffffffffffffff as *mut i64;
      if v26[0xf] != -1 {
        /* kuna: unstructured goto to label_104afc4ac */ panic!("kuna: unstructured goto to label_104afc4ac");
      }
// label_104afc550:
      v34 = 0xffffffffffffffff as *mut i64;
      if v26[0x14] != 0 {
        /* kuna: unstructured goto to label_104afc4cc */ panic!("kuna: unstructured goto to label_104afc4cc");
      }
// label_104afc55c:
      v13[0] = 0;
      v109 = 0;
// label_104afc568:
      v95 = v140._0_8_ as *mut i64;
      v8 = v36;
      v96._8_8_ = v35 as u64;
      v96._0_8_ = v140._8_8_;
      v97._0_16_ = v142._0_16_;
      v99 = v145._0_8_;
      v100 = v145._8_8_;
      v102 = v146._0_8_;
      v103 = v146._8_8_;
      v105 = v15._0_8_;
      v106 = v15._8_8_;
      v108._0_16_ = v16._0_16_;
      v98 = v31;
      v101 = v33;
      v104 = v32;
      v107 = v34;
      v110 = v28;
      __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file24resolve_profile_settings(&mut v7,&mut v8);
      v26 = v7;
      if v7 == 0xfffffffffffffffe as *mut i64 {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,v20 + 0x798);
        v75 = CONCAT53(v114,CONCAT12(v113,v112)) as *mut i64;
        v96._8_8_ = v111 as u64;
        v97._8_8_ = v115 as u64;
        v97._0_8_ = v75 as u64;
        v77._0_8_ = v116 as u64;
        v69._8_8_ = v111 as u64;
        v69._0_8_ = v96._0_8_;
        v70._8_8_ = v115 as u64;
        v70._0_8_ = v75 as u64;
        v17._8_8_ = v95 as u64;
        v17._0_8_ = v8 as u64;
        *(&mut (*a0)[8] as *mut *mut i64) = v8;
        *(a0[1] as *mut *mut i64) = v95;
        *(&mut a0[1][8] as *mut u64) = v96._0_8_;
        *(a0[2] as *mut *mut i64) = v111;
        *(&mut a0[2][8] as *mut [u8; 16]) = v70._0_16_;
        *(&mut a0[3][8] as *mut *mut i64) = v116;
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        v20 = *v14;
        *v14 = v20 + -1;
        LORelease();
        v98 = v116;
        v11 = v8;
        v72 = v95;
        v76 = v115;
        v71 = v116;
// label_104afca18:
        if v20 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCshTRkAf01xzq_14agent_profiles(&mut v14);
        }
// label_104afca28:
        if v40 != 0 {
          v22 = v40 * 8 + 8;
          v20 = v40 + v22 + 9;
          if v20 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39 - v22,v20,8);
          }
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1e_(&mut v6);
        if v6 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v6 * 0xf0,8);
          return;
        }
        return;
      }
      v46 = CONCAT53(v114,CONCAT12(v113,v112)) as *mut i64;
      v11 = v111;
      v73 = v115;
      v74 = v116;
      v75 = v117._0_8_ as *mut i64;
      v76 = v117._8_8_ as *mut i64;
      v77._0_8_ = v118 as u64;
      v64 = v130._8_8_ as *mut i64;
      v65 = v18;
      v66 = v131;
      v67 = v132;
      v68 = v133;
      v56 = v123;
      v57 = v124;
      v58 = v125;
      v59 = v126;
      v60 = v127;
      v61 = v128;
      v62 = v129;
      v63 = v130._0_8_;
      v52 = v119;
      v53 = v120;
      v54 = v121;
      v55 = v122;
      v17._8_8_ = v46 as u64;
      v17._0_8_ = v111 as u64;
      v69._8_8_ = v116 as u64;
      v69._0_8_ = v115 as u64;
      v70._0_16_ = v117._0_16_;
      v71 = v118;
      v45 = v111;
      v48 = v116;
      v47 = v115;
      v50 = v117._8_8_ as *mut i64;
      v49 = v117._0_8_ as *mut i64;
      v51 = v118;
      v9 = v7;
      v72 = v46;
      v19 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtBQ_12AgentProfileE3getBO_EBQ_(&mut v6,&mut v14);
      v33 = v44;
      v31 = v14;
      if v19 != 0 { // branch-flip
        v26 = *((v19 + 0xc0) as *mut *mut i64);
        v20 = *v26;
        *v26 = v20 + 1;
        if v20 < 0 {
          (*(SoftwareBreakpoint(1,0x104afcc00) as *mut *const ()))();
          return;
        }
        v32 = *((v19 + 200) as *mut *mut i64);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v15,v19);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v16,v19 + 0x18);
        if *((v19 + 0x30) as *mut i64) != -1 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,(v19 + 0x30) as *mut i64);
          v142._8_8_ = v73 as u64;
          v142._0_8_ = v72 as u64;
          v34 = v11;
          if *((v19 + 0x48) as *mut i64) == -1 {
            /* kuna: unstructured goto to label_104afc778 */ panic!("kuna: unstructured goto to label_104afc778");
          }
// label_104afc6bc:
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,v19 + 0x48);
          v145._8_8_ = v73 as u64;
          v145._0_8_ = v72 as u64;
          v29 = v11;
        }
        else {
          v34 = 0xffffffffffffffff as *mut i64;
          if *((v19 + 0x48) as *mut i64) != -1 {
            /* kuna: unstructured goto to label_104afc6bc */ panic!("kuna: unstructured goto to label_104afc6bc");
          }
// label_104afc778:
          v29 = 0xffffffffffffffff as *mut i64;
        }
        v28 = *((v19 + 0xd4) as *mut u8);
        v2 = *((v19 + 0xd0) as *mut u32);
        v23 = (v2 as u64) as *mut i64;
        v3 = *((v19 + 0xd5) as *mut u8);
        if *((v19 + 0x60) as *mut i64) != -1 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,(v19 + 0x60) as *mut i64);
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,v19 + 0x78);
          if *((v19 + 0x90) as *mut i64) != -1 { // branch-flip
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,(v19 + 0x90) as *mut i64);
            v146._8_8_ = v73 as u64;
            v146._0_8_ = v72 as u64;
            v23 = v11;
          }
          else {
            v23 = 0xffffffffffffffff as *mut i64;
          }
          v8 = v143;
          v95 = v144;
          v96._0_16_ = v17._0_16_;
          v97._0_8_ = v69._0_8_;
          v30 = v12;
          if *((v19 + 0xb8) as *mut i64) == 0 {
            /* kuna: unstructured goto to label_104afc1d0 */ panic!("kuna: unstructured goto to label_104afc1d0");
          }
// label_104afc824:
          if *((v19 + 0xa8) as *mut i64) == 0 {
            /* kuna: unstructured goto to label_104afcbe4 */ panic!("kuna: unstructured goto to label_104afcbe4");
          }
          __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceNtNtBe_5alloc6GlobalEB2v_(&mut v18,*((v19 + 0xa8) as *mut i64),*((v19 + 0xb0) as *mut u64));
        }
        else {
          v30 = 0xffffffffffffffff as *mut i64;
          if *((v19 + 0xb8) as *mut i64) != 0 {
            /* kuna: unstructured goto to label_104afc824 */ panic!("kuna: unstructured goto to label_104afc824");
          }
// label_104afc1d0:
          v18 = core::ptr::null_mut__;
          v132 = core::ptr::null_mut__;
        }
        v7 = v15._0_8_ as *mut i64;
        v111 = v15._8_8_ as *mut i64;
        v115 = v16._0_8_ as *mut i64;
        v116 = v16._8_8_ as *mut i64;
        v118 = v142._0_8_ as *mut i64;
        v119 = v142._8_8_ as *mut i64;
        v121 = v145._0_8_ as *mut i64;
        v122 = v145._8_8_ as *mut i64;
        v126 = v96._0_8_ as *mut i64;
        v127 = v96._8_8_ as *mut i64;
        v114 = SUB85(v15._16_8_,3);
        v113 = SUB81(v15._16_8_,2);
        v112 = v15._16_8_ as u16;
        v117._8_8_ = v34 as u64;
        v117._0_8_ = v141;
        v128 = v97._0_8_;
        v124 = v8;
        v125 = v95;
        v130._0_16_ = v146._0_16_;
        v120 = v29;
        v123 = v30;
        v129 = v23;
        v133 = v26;
        v134 = v32;
        v135 = v2;
        v136 = v28;
        v137 = v3;
      }
      else {
        v32 = v47;
        if v47 == 0xffffffffffffffff as *mut i64 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[1],v20 + 0x798);
          v21 = 0x8000000000000002;
// label_104afcac4:
          *(*a0 as *mut u64) = 0xffffffffffffffff;
          *(&mut (*a0)[8] as *mut u64) = v21;
          if (v26 != 0xffffffffffffffff as *mut i64 && (v26 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v26,1);
          }
          if (v32 != 0xffffffffffffffff as *mut i64 && (v32 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v32,1);
          }
          if (v50 != 0xffffffffffffffff as *mut i64 && (v50 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v50,1);
          }
          if (v53 != 0xffffffffffffffff as *mut i64 && (v53 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v53,1);
          }
          if v56 != 0xffffffffffffffff as *mut i64 {
            if v56 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v56,1);
            }
            if v59 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v59,1);
            }
            if (v62 != 0xffffffffffffffff as *mut i64 && (v62 != core::ptr::null_mut__)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v62,1);
            }
          }
          if v65 == core::ptr::null_mut__ {
            v119 = core::ptr::null_mut__;
          }
          else {
            v111 = core::ptr::null_mut__;
            v114 = ((v65 as u64) >> 0x18) as [u8; 5];
            v113 = ((v65 as u64) >> 0x10) as u8;
            v112 = SUB82(v65,0);
            v115 = v66;
            v5._8_8_ = 0;
            v5._0_8_ = v65 as u64;
            v117._0_16_ = v5._0_16_ << 0x40;
            v118 = v66;
            v119 = v67;
          }
          v7 = ((v65 != core::ptr::null_mut__) as u64) as *mut i64;
          v116 = v7;
          __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1u_(&mut v7);
          v20 = *v14;
          *v14 = v20 + -1;
          LORelease();
          /* kuna: unstructured goto to label_104afca18 */ panic!("kuna: unstructured goto to label_104afca18");
        }
        if 9 < v42 {
          v21 = 0x8000000000000003;
          /* kuna: unstructured goto to label_104afcac4 */ panic!("kuna: unstructured goto to label_104afcac4");
        }
        v20 = *v14;
        *v14 = v20 + 1;
        if v20 < 0 {
          (*(SoftwareBreakpoint(1,0x104afcc00) as *mut *const ()))();
          return;
        }
        v88 = v64;
        v89 = v65;
        v90 = v66;
        v91 = v67;
        v85._8_8_ = v61;
        v85._0_8_ = v60 as u64;
        v81 = v56;
        v82 = v57;
        v83 = v58;
        v84 = v59;
        v86 = v62;
        v87 = v63;
        v77._8_8_ = v51 as u64;
        v77._0_8_ = v50 as u64;
        v78._8_8_ = v53 as u64;
        v78._0_8_ = v52 as u64;
        v75 = v48;
        v76 = v49;
        v92 = v68;
        v79 = v54;
        v80 = v55;
        v72 = v45;
        v11 = v9;
        v74 = v47;
        v73 = v46;
        if v9 != 0xffffffffffffffff as *mut i64 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,&mut v11);
        }
        else {
          v111 = &mut v14[2];
          v116 = (v111 as i64 + v44 as i64) as i64;
          v7 = 0x5f0000002d as *mut i64;
          v114 = ((v44 as u64) >> 0x18) as [u8; 5];
          v113 = ((v44 as u64) >> 0x10) as u8;
          v112 = SUB82(v44,0);
          v117._0_16_ = ZEXT816(0);
          v118 = v44;
          v119 = CONCAT62(v119._2_6_,1) as *mut i64;
          v115 = v111;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1W_6filter6FilterINtNtNtB20_3str4iter5SplitAcj2_ENCNvCshTRkAf01xzq_14agent_profiles13title_case_id0ENCB3A_s_0EE9from_iterB3C_(&mut v8,&mut v7);
          v26 = v95;
          v20 = v96._0_8_;
          __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECshTRkAf01xzq_14agent_profiles(v17,v95,v96._0_8_,___,1);
          if v20 != 0 {
            v32 = &mut v26[1];
            loop {
              if v32[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v32,v32[-1],1);
              }
              v32 = &mut v32[3];
              v20 -= 1;
              if !(v20 != 0) {
                break;
              }
            }
          }
          if v8 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v8 as i64 * 0x18,8);
          }
        }
        v133 = v31;
        v134 = v33;
        v7 = v17._0_8_ as *mut i64;
        v111 = v17._8_8_ as *mut i64;
        v114 = SUB165(v69._0_16_,3);
        v113 = SUB161(v69._0_16_,2);
        v112 = SUB162(v69._0_16_,0);
        v115 = core::ptr::null_mut__;
        v116 = 0x1 as *mut i64;
        v117._0_16_ = v5._0_16_;
        v137 = 0;
        v136 = 1;
        v135 = 0x1010101;
        v120 = 0xffffffffffffffff as *mut i64;
        v123 = 0xffffffffffffffff as *mut i64;
        v18 = core::ptr::null_mut__;
        v132 = core::ptr::null_mut__;
      }
      __RNvMs6_CshTRkAf01xzq_14agent_profilesNtB5_12AgentProfile17layered_with_file(&mut v8,&mut v7,&mut v9);
      v11 = v31;
      v72 = v33;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtBM_12AgentProfileE11insert_fullBM_(&mut v7,&mut v6,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdEB1H_(&mut v10,&mut v11),v31,v33,&mut v8);
      v88 = v18;
      v89 = v131;
      v90 = v132;
      v91 = v133;
      v93 = CONCAT26(v138,CONCAT15(v137,CONCAT14(v136,v135)));
      v92 = v134;
      v94 = v139;
      v81 = v124;
      v82 = v125;
      v83 = v126;
      v84 = v127;
      v85._8_8_ = v129 as u64;
      v85._0_8_ = v128;
      v86 = v130._0_8_ as *mut i64;
      v87 = v130._8_8_;
      v75 = v117._0_8_ as *mut i64;
      v76 = v117._8_8_ as *mut i64;
      v77._8_8_ = v119 as u64;
      v77._0_8_ = v118 as u64;
      v78._8_8_ = v121 as u64;
      v78._0_8_ = v120 as u64;
      v79 = v122;
      v80 = v123;
      v4._8_2_ = v112;
      v4._0_8_ = v111 as u64;
      v4[10] = v113;
      v4._11_5_ = v114;
      v72 = SUB168(v4._0_16_,8);
      v11 = v111;
      v74 = v116;
      v73 = v115;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCshTRkAf01xzq_14agent_profiles12AgentProfileEEBZ_(&mut v11);
      v20 = 0;
      v22 -= 1;
      if !(v22 != 0) {
        break;
      }
    }
  }
  *(a0[2] as *mut i64) = v40;
  *(&mut a0[2][8] as *mut u64) = v41;
  *(a0[3] as *mut u64) = v42;
  *(&mut a0[3][8] as *mut u64) = v10;
  *(a0[4] as *mut u64) = v43;
  *(*a0 as *mut i64) = v6;
  *(&mut (*a0)[8] as *mut u64) = v37;
  *(a0[1] as *mut u64) = v38;
  *(&mut a0[1][8] as *mut i64) = v39;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afcc00; symbol: __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet3get
// Demangled: <agent_profiles::AgentProfileSet>::get
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet3get()
{
  __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtBQ_12AgentProfileE3getBO_EBQ_(); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104afcc04; symbol: __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in
// Demangled: <agent_profiles::AgentProfileSet>::built_in
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in()
{
  let mut v1: [u8; 16]; // q0 | ram 0x106fe7110 | stack - 0x30
  let mut v2: u16; // stack - 0x20
  let mut v3: u8; // stack - 0x1e
  
  v1._0_16_ = dat_106fe7110;
  v2 = 0x100;
  v3 = 2;
  __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtBQ_12AgentProfileEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1A_EE9from_iterINtNtNtB21_8adapters3map3MapINtNtNtB23_5array4iter8IntoIterNtBQ_14BuiltInProfileKj3_ENCNvMs7_BQ_NtBQ_15AgentProfileSet8built_in0EEBQ_(v1);
  return;
}


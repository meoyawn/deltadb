// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103a9d398
// Symbol: __RNvNtCs5yj3heXl1W2_12delta_common12sentry_event11error_event
// Demangled: delta_common::sentry_event::error_event

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common12sentry_event11error_event(mut a0: *mut u64, mut a1: *mut u32, mut a2: u32, mut a3: *mut u8, mut a4: *mut u32, mut a5: *mut (), mut a6: *mut u64)
{
  let mut v1: u8; // w8 | w9
  let mut v2: u64; // x2 | x8
  let mut v3: bool; // stack - 0x180 | stack - 0x1a0 | w11
  let mut v4: [u8; 16]; // q1 | stack - 0x197 | stack - 0x198 | stack - 0x19c | stack - 0x1a0
  let mut v5: [u8; 16]; // q0 | q1 | stack - 0x120 | stack - 0x187 | stack - 0x188 | stack - 0xc4 | stack - 0xc8 | x1
  let mut v6: [u8; 16]; // q0 | stack - 0x110 | stack - 0x170 | stack - 0x177 | stack - 0x178 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x120 | stack - 0x140 | stack - 0x1a0 | stack - 0xc4 | stack - 0xc8 | x21 | x8
  let mut v8: [u8; 16]; // stack - 0x108 | x1:x0
  let mut v9: bool; // tmp
  let mut v10: *mut u64; // stack - 0x218 | x1 | x19
  let mut v11: [u8; 16]; // q2 | stack - 0x158
  let mut v12: u64; // d0 | stack - 0x200
  let mut v13: u32; // stack - 0x190 | stack - 0x1a0 | w8
  let mut v14: *mut (); // d0 | stack - 0x1e8 | stack - 0x220 | x24 | x8
  let mut v15: *mut u32; // stack - 0xd0 | x0 | x1 | x20 | x23 | x8
  let mut v16: u8; // stack - 0x178 | stack - 0x188
  let mut v17: u64; // stack - 0x1c0 | x8
  let mut v18: u8; // stack - 0x198 | w8
  let mut v19: [u8; 16]; // q0 | stack - 0x1d0
  let mut v20: [*mut u8; 6]; // stack - 0x110 | stack - 0xc0 | x8
  let mut v21: [u8; 17]; // stack - 0x81
  let mut v22: i32; // w0 | w8
  let mut v23: *mut (); // q0 | stack - 0x138 | stack - 0x198 | stack - 0x1e8 | stack - 0x220 | x0 | x21 | x24 | x25 | x26 | x8
  let mut v24: *mut u8; // stack - 0x130 | stack - 0x138 | stack - 0x198 | stack - 0x1b8 | stack - 0xc8 | x0 | x20 | x21 | x24 | x8
  let mut v25: *mut u64; // stack - 0x118 | stack - 0xc8 | x0 | x19 | x26 | x8
  let mut v26: *mut u32; // stack - 0x138 | x0
  let mut v27: u64; // x0 | x1
  let mut v28: u64; // x1
  let mut v29: i64; // x1
  let mut v30: u32; // w8 | w9
  let mut v31: *mut u64; // stack - 0x190 | stack - 0x1a0 | stack - 0x218 | stack - 0x250 | stack - 0x268 | x19 | x20 | x8
  let mut v32: *mut u32; // x20 | x22 | x23 | x8
  let mut v33: *mut u8; // x9
  let mut v34: *mut u8; // stack - 0x168 | stack - 0x188 | x9
  let mut v35: *mut u8; // x9
  let mut v36: *mut u8; // x9
  let mut v37: *mut u8; // x9
  let mut v38: *mut u8; // x9
  let mut v39: i64; // stack - 0x120 | stack - 0x190 | stack - 0x1e0 | stack - 0xc8 | x0 | x1 | x20 | x27 | x8 | x9
  let mut v40: *mut u32; // x9
  let mut v41: *mut u64; // stack - 0x190 | stack - 0x1a0 | stack - 0x238 | stack - 0x248 | stack - 0x268 | x0 | x10 | x19 | x20 | x6 | x8
  let mut v42: *mut u32; // stack - 0xd0 | x20 | x23 | x8
  let mut v43: *mut u32; // stack - 0x228 | x1 | x20 | x22 | x23
  let mut v44: u64; // q0 | stack - 0x18f | x0 | x1 | x20 | x24
  let mut v45: *mut (); // stack - 0x1e8 | stack - 0x220 | x24
  let mut v46: u64; // x2 | x24 | x27 | x8
  let mut v47: *mut u32; // x24
  let mut v48: *mut (); // stack - 0x1e8 | stack - 0x220 | x0 | x24 | x25 | x26 | x8 | x9
  let mut v49: u64; // x24 | x25 | x27
  let mut v50: *mut (); // stack - 0x1e8 | stack - 0x220 | x0 | x24 | x25 | x26
  let mut v51: *mut i64; // stack - 0x190 | stack - 0x1a0 | x28
  let mut v52: *mut i64; // x28
  let mut v53: f64; // d0
  let mut v54: f64; // d1
  let mut v55: f64; // d0 | d1 | d8
  let mut v56: [u8; 12]; // w1:x0
  let mut v57: *mut (); // stack - 0x198 | stack - 0x270 | x0 | x1 | x19
  let mut v58: *mut u64; // stack - 0x190 | stack - 0x1a0 | stack - 0x208 | stack - 0x268 | x19 | x8
  let mut v59: *mut (); // stack - 0x210 | stack - 0x260 | x0 | x8 | x9
  let mut v60: *mut (); // stack - 0x1e8 | stack - 0x220 | x10 | x24 | x25 | x26 | x8 | x9
  let mut v61: *mut (); // stack - 0x210 | x8
  let mut v62: *mut u64; // stack - 0x208 | x8
  let mut v63: u64; // q0 | stack - 0x1f8
  let mut v64: u64; // stack - 0x1f0 | x8
  let mut v65: i64; // q0 | stack - 0x1e0 | x20
  let mut v66: u64; // stack - 0x1d8 | x8
  let mut v67: *mut u8; // stack - 0x1b8 | x0 | x9
  let mut v68: u64; // stack - 0x1b0
  let mut v69: i32; // stack - 0x18c | stack - 0x19c
  let mut v70: [u8; 7]; // stack - 0x197
  let mut v71: u32; // s1 | stack - 0x190 | stack - 0x1a0 | stack - 0xc8
  let mut v72: i32; // stack - 0x18c | stack - 0x19c | stack - 0xc4
  let mut v73: [u8; 7]; // stack - 0x177 | stack - 0x187
  let mut v74: *mut (); // stack - 0x180 | stack - 0x1a0 | x0 | x11 | x26
  let mut v75: u8; // stack - 0x178 | stack - 0x188
  let mut v76: [u8; 7]; // stack - 0x177 | stack - 0x187
  let mut v77: i64; // stack - 0x170 | stack - 0x190 | x8
  let mut v78: *mut u8; // d1 | stack - 0x168 | stack - 0x188 | x0 | x21 | x9
  let mut v79: u64; // q1 | stack - 0x160 | x10 | x8
  let mut v80: u64; // stack - 0x148 | x8
  let mut v81: *mut u8; // d0 | stack - 0x130 | stack - 0x140 | stack - 0x190 | stack - 0x1a0 | stack - 0xc0 | x20 | x21 | x8
  let mut v82: *mut u8; // d1 | stack - 0x100 | stack - 0x168
  let mut v83: u64; // q1 | stack - 0x160 | stack - 0xf8
  let mut v84: [u8; 16]; // q2 | stack - 0x158 | stack - 0xf0
  let mut v85: u64; // stack - 0x148 | stack - 0xe0 | x8
  let mut v86: u32; // stack - 0x190 | stack - 0xc8 | w1
  let mut v87: i32; // stack - 0x18c | stack - 0xc4
  let mut v88: u64; // stack - 0x160 | stack - 0x90 | x8
  
  v8._0_16_ = __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport16sanitized_origin(&mut v10,a1);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(SUB168(v8._0_16_,0),SUB168(v8._0_16_,8));
  v8._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1);
  v24 = SUB168(v8._0_16_,0);
  v41 = a0; // branch-flip
  v43 = a1;
  if v24 != core::ptr::null_mut__ {
    v24[8] = b'n';
    v24[9] = b'd';
    *(v24 as *mut u64) = s_10829b8e3._212_8_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v24,SUB168(v8._0_16_,8));
    v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1) as *mut ();
    if v23 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103a9e5e4 */ panic!("kuna: unstructured goto to label_103a9e5e4");
    }
    memcpy(v23,a3,a4 as u64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u8;
    if v24 != core::ptr::null_mut__ {
      v24[8] = b'i';
      v24[9] = b'g';
      v24[10] = b'i';
      v24[0xb] = b'n';
      *(v24 as *mut u64) = s_10829b8e3._222_8_;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,&mut v10);
      v69 = 0;
      v13 = 10;
      v70 = SUB167(v8._0_16_,1);
      v18 = SUB161(v8._0_16_,0);
      v72 = 0;
      v71 = 10;
      v73 = ((a4 as u64) >> 8) as [u8; 7];
      v16 = SUB81(a4,0);
      v74 = v23;
      v77 = 0xc;
      v78 = v24;
      v79 = 0xc;
      v75 = v16;
      v76 = v73;
      __RNvXs1z_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringB18_EINtNtCs8Mbv00yxnRz_4core7convert4FromATB18_B18_Ej2_E4fromCs5yj3heXl1W2_12delta_common(&mut v12,&mut v13);
      v60 = *(&mut a1[0x42] as *mut *mut ());
      v41 = *((v60 as i64 + 0x10) as *mut *mut u64);
      v34 = v33;
      a3 = v24;
      if v41 != core::ptr::null_mut__ {
        a3 = *((v60 as i64 + 0x18) as *mut *mut u8);
        a4 = 0xa as *mut u32;
        loop {
          v23 = (*((v41 as i64 + 0x3d2) as *mut u16) as u64) as *mut ();
          v43 = ((v23 as i64) << 4) as *mut u32;
          v50 = 0xffffffffffffffff as *mut ();
          v31 = v41;
          v51 = &mut v41[0x11];
          loop {
            v52 = v51;
            if v43 == core::ptr::null_mut__ {
              v43 = core::ptr::null_mut__;
              v51 = v52;
              /* kuna: unstructured goto to label_103a9d544 */ panic!("kuna: unstructured goto to label_103a9d544");
            }
            v25 = &mut v31[2];
            v46 = v31[1];
            v39 = 10 - v46;
            if 0xb <= v46 || v39 == 0 {
              v46 = 10;
            }
            v22 = memcmp(_issue_codefailure_kindfile_open_stagefile_open_surfacenavigation_originthread_id_,*v31 as *mut (),v46);
            if v22 != 0 {
              v39 = v22 as i64;
            }
            v30 = (0 < v39) as u32;
            if v39 <= -1 {
              v30 = 0xffffffff;
            }
            v51 = &mut v52[9];
            v50 = (v50 as i64 + 1) as *mut ();
            v43 = &mut v43[-4];
            v30 &= 0xff;
            v34 = (v30 as u64) as *mut u8;
            v31 = v25;
            if !(v30 == 1) {
              break;
            }
          }
          v23 = v50;
          if v30 == 0 {
            break;
          }
// label_103a9d544:
          if a3 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103a9d5b0 */ panic!("kuna: unstructured goto to label_103a9d5b0");
          }
          v41 = v41[v23 as i64 + 0x7b] as *mut u64;
          a3 = &mut a3[-1];
        }
        v34 = 0x8000000000000003 as *mut u8;
        if v52[6] == -0x7ffffffffffffffd {
          v23 = v52[8] as *mut ();
          v41 = *v51 as *mut u64;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v8._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1);
          v44 = SUB168(v8._0_16_,8);
          v24 = SUB168(v8._0_16_,0);
          if v24 != core::ptr::null_mut__ {
            v24[8] = b'd';
            v24[9] = b'e';
            *(v24 as *mut u64) = s_10829b8e3._234_8_;
            v15 = 0xa as *mut u32;
            v87 = SUB164(v8._0_16_,4);
            v86 = SUB164(v8._0_16_,0);
            v20[0] = 0xa as *mut u8;
            if 0 <= (v41 as i64) {
              /* kuna: unstructured goto to label_103a9d700 */ panic!("kuna: unstructured goto to label_103a9d700");
            }
            v44 = 0;
            /* kuna: unstructured goto to label_103a9d5a4 */ panic!("kuna: unstructured goto to label_103a9d5a4");
          }
          /* kuna: unstructured goto to label_103a9e5d8 */ panic!("kuna: unstructured goto to label_103a9e5d8");
        }
      }
// label_103a9d5b0:
      v59 = v61;
      v9 = 0;
      v58 = v62;
      v31 = v10;
// label_103a9d5c0:
      v77 = *((v60 as i64 + 0x10) as *mut i64);
      if v77 == 0 {
        v79 = 0;
      }
      else {
        v34 = *((v60 as i64 + 0x18) as *mut *mut u8);
        v79 = *((v60 as i64 + 0x20) as *mut u64);
      }
      v3 = v77 != 0;
      v74 = (v3 as u64) as *mut ();
      v69 = 0;
      v13 = v3 as u32;
      v70 = 0;
      v18 = b'\0';
      v72 = ((v77 as u64) >> 0x20) as i32;
      v71 = v77 as u32;
      v73 = ((v34 as u64) >> 8) as [u8; 7];
      v16 = SUB81(v34,0);
      v76 = 0;
      v75 = 0;
      v78 = v34;
      __RINvXs1o_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB7_8BTreeMapNtNtBd_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB19_B1u_EE9from_iterINtNtNtB2i_8adapters3map3MapINtB7_4IterReB1u_ENCNvNtCs5yj3heXl1W2_12delta_common12sentry_event11error_event0EEB4m_(&mut v14,&mut v13);
      v50 = v14;
      v48 = v23;
      if v14 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103a9dc74 */ panic!("kuna: unstructured goto to label_103a9dc74");
      }
      v60 = v14;
      v39 = v65;
      v45 = v14;
      loop {
        v48 = (*((v45 as i64 + 0x42a) as *mut u16) as u64) as *mut ();
        v43 = (v48 as i64 * 0x18) as *mut u32;
        v23 = 0xffffffffffffffff as *mut ();
        v25 = (v45 as i64 + 8) as *mut u64;
        v51 = (v45 as i64 + 0xe0) as *mut i64;
        loop {
          v52 = v51;
          if v43 == core::ptr::null_mut__ {
            v43 = core::ptr::null_mut__;
            v51 = v52;
            /* kuna: unstructured goto to label_103a9d694 */ panic!("kuna: unstructured goto to label_103a9d694");
          }
          v41 = &mut v25[3];
          v46 = v25[2];
          a3 = (0xc - v46) as *mut u8;
          if 0xd <= v46 || a3 == core::ptr::null_mut__ {
            v46 = 0xc;
          }
          v22 = memcmp(_failure_kindfile_open_stagefile_open_surfacenavigation_originthread_id_,v25[1] as *mut (),v46);
          v24 = a3;
          if v22 != 0 {
            v24 = (v22 as i64) as *mut u8;
          }
          v1 = 0 < (v24 as i64);
          if (v24 as i64) <= -1 {
            v1 = 0xff;
          }
          v51 = &mut v52[9];
          v23 = (v23 as i64 + 1) as *mut ();
          v43 = &mut v43[-6];
          v25 = v41;
          if !(v1 == 0x1) {
            break;
          }
        }
        v48 = v23;
        if v1 == b'\0' {
          break;
        }
// label_103a9d694:
        if v39 == 0 {
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103a9dc74 */ panic!("kuna: unstructured goto to label_103a9dc74");
          }
          /* kuna: unstructured goto to label_103a9d834 */ panic!("kuna: unstructured goto to label_103a9d834");
        }
        v45 = *((v45 as i64 + v48 as i64 * 8 + 0x430) as *mut *mut ());
        v39 -= 1;
      }
      if v52[6] != -0x7ffffffffffffffd {
// label_103a9d82c:
        if v60 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103a9dc74 */ panic!("kuna: unstructured goto to label_103a9dc74");
        }
// label_103a9d834:
        v39 = v65;
        v23 = v60;
        /* kuna: unstructured goto to label_103a9d844 */ panic!("kuna: unstructured goto to label_103a9d844");
      }
      v50 = v52[8] as *mut ();
      v51 = *v51 as *mut i64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a3 = 0xc as *mut u8;
      v8._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1);
      v24 = SUB168(v8._0_16_,0);
      if v24 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103a9e5fc */ panic!("kuna: unstructured goto to label_103a9e5fc");
      }
      v24[8] = b'k';
      v24[9] = b'i';
      v24[10] = b'n';
      v24[0xb] = b'd';
      *(v24 as *mut u64) = s_10829b8e3._244_8_;
      v15 = 0xc as *mut u32;
      v87 = SUB164(v8._0_16_,4);
      v86 = SUB164(v8._0_16_,0);
      v20[0] = 0xc as *mut u8;
      if 0 <= (v51 as i64) {
        if v51 != core::ptr::null_mut__ { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v24,SUB168(v8._0_16_,8));
          v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,1) as *mut ();
          if v57 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103a9e620 */ panic!("kuna: unstructured goto to label_103a9e620");
          }
          memcpy(v57,v50,v51 as u64);
        }
        else {
          v57 = 0x1 as *mut ();
        }
        v69 = ((v51 as u64) >> 0x20) as i32;
        v13 = v51 as u32;
        v70 = ((v57 as u64) >> 8) as [u8; 7];
        v18 = v57 as u8;
        v71 = v13;
        v72 = v69;
        __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(v5,&mut v12,&mut v15,&mut v13);
        if (v5._0_8_ != -1 && (v5._0_8_ != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
        }
        v60 = v14;
        /* kuna: unstructured goto to label_103a9d82c */ panic!("kuna: unstructured goto to label_103a9d82c");
      }
      v8._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0);
      v44 = SUB168(v8._0_16_,8);
      v24 = SUB168(v8._0_16_,0);
// label_103a9d700:
      if v41 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v24,v44);
        v44 = 1;
        v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v41,1) as *mut u8;
        if v24 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103a9d5a4 */ panic!("kuna: unstructured goto to label_103a9d5a4");
        }
        memcpy(v24,v23,v41 as u64);
        a3 = v24;
      }
      else {
        a3 = 0x1 as *mut u8;
      }
      v69 = ((v41 as u64) >> 0x20) as i32;
      v13 = v41 as u32;
      v70 = ((a3 as u64) >> 8) as [u8; 7];
      v18 = a3 as u8;
      v71 = v13;
      v72 = v69;
      v44 = __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(v5,&mut v12,&mut v15,&mut v13);
      v39 = v5._0_8_;
      v34 = v36;
      if (v5._0_8_ != -1 && (v5._0_8_ != 0)) {
        v8._0_16_ = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
        v39 = SUB168(v8._0_16_,8);
        v44 = SUB168(v8._0_16_,0);
        v34 = v37;
      }
      v31 = v41; // branch-flip
      if v41 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v44,v39);
        v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v41,1) as *mut ();
        if v59 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103a9e608 */ panic!("kuna: unstructured goto to label_103a9e608");
        }
        memcpy(v59,v23,v41 as u64);
        v9 = 1;
        v34 = v38;
        v58 = v41;
      }
      else {
        v9 = 1;
        v58 = core::ptr::null_mut__;
        v59 = 0x1 as *mut ();
      }
      /* kuna: unstructured goto to label_103a9d5c0 */ panic!("kuna: unstructured goto to label_103a9d5c0");
    }
  }
  else {
// label_103a9e5d8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
// label_103a9e5e4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a4);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
// label_103a9e5fc:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a3);
// label_103a9e608:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v41);
// label_103a9e614:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe);
// label_103a9e620:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v51);
// label_103a9e62c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
// label_103a9e638:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
  /* kuna: unstructured goto to label_103a9e644 */ panic!("kuna: unstructured goto to label_103a9e644");
// label_103a9d5a4:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v44,v41);
  v34 = v35;
  /* kuna: unstructured goto to label_103a9d5b0 */ panic!("kuna: unstructured goto to label_103a9d5b0");
// label_103a9dba4:
  v60 = *((v60 as i64 + v49 * 8 + 0x430) as *mut *mut ());
  v39 -= 1;
  /* kuna: unstructured goto to label_103a9db24 */ panic!("kuna: unstructured goto to label_103a9db24");
// label_103a9d844:
  v48 = (*((v23 as i64 + 0x42a) as *mut u16) as u64) as *mut ();
  v43 = (v48 as i64 * 0x18) as *mut u32;
  v50 = 0xffffffffffffffff as *mut ();
  v25 = (v23 as i64 + 8) as *mut u64;
  v51 = (v23 as i64 + 0xe0) as *mut i64;
  loop {
    v52 = v51;
    if v43 == core::ptr::null_mut__ {
      v43 = core::ptr::null_mut__;
      v50 = v48;
      v51 = v52;
      /* kuna: unstructured goto to label_103a9d8b8 */ panic!("kuna: unstructured goto to label_103a9d8b8");
    }
    v41 = &mut v25[3];
    v46 = v25[2];
    a3 = (0xf - v46) as *mut u8;
    if 0x10 <= v46 || a3 == core::ptr::null_mut__ {
      v46 = 0xf;
    }
    v22 = memcmp(_file_open_stagefile_open_surfacenavigation_originthread_id_,v25[1] as *mut (),v46);
    v24 = a3;
    if v22 != 0 {
      v24 = (v22 as i64) as *mut u8;
    }
    v1 = 0 < (v24 as i64);
    if (v24 as i64) <= -1 {
      v1 = 0xff;
    }
    v51 = &mut v52[9];
    v50 = (v50 as i64 + 1) as *mut ();
    v43 = &mut v43[-6];
    v25 = v41;
    if !(v1 == 0x1) {
      break;
    }
  }
  if v1 != b'\0' {
// label_103a9d8b8:
    if v39 == 0 {
      /* kuna: unstructured goto to label_103a9d948 */ panic!("kuna: unstructured goto to label_103a9d948");
    }
    v23 = *((v23 as i64 + v50 as i64 * 8 + 0x430) as *mut *mut ());
    v39 -= 1;
    /* kuna: unstructured goto to label_103a9d844 */ panic!("kuna: unstructured goto to label_103a9d844");
  }
  if v52[6] == -0x7ffffffffffffffd {
    v23 = v52[8] as *mut ();
    v51 = *v51 as *mut i64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    a3 = 0xf as *mut u8;
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut u64;
    if v25 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103a9e5fc */ panic!("kuna: unstructured goto to label_103a9e5fc");
    }
    *v25 = CONCAT17(s_10829b8e3[0x107],s_10829b8e3._256_7_);
    *((v25 as i64 + 7) as *mut u64) = CONCAT71(s_10829b8e3._264_7_,s_10829b8e3[0x107]);
    v15 = 0xf as *mut u32;
    v87 = ((v25 as u64) >> 0x20) as i32;
    v86 = v25 as u32;
    v20[0] = 0xf as *mut u8;
    v60 = v48;
    if (v51 as i64) < 0 {
      /* kuna: unstructured goto to label_103a9dc04 */ panic!("kuna: unstructured goto to label_103a9dc04");
    }
    if v51 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v25,v57);
      v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,1) as *mut ();
      if v57 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103a9e620 */ panic!("kuna: unstructured goto to label_103a9e620");
      }
      memcpy(v57,v23,v51 as u64);
    }
    else {
      v57 = 0x1 as *mut ();
    }
    v69 = ((v51 as u64) >> 0x20) as i32;
    v13 = v51 as u32;
    v70 = ((v57 as u64) >> 8) as [u8; 7];
    v18 = v57 as u8;
    v71 = v13;
    v72 = v69;
    __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(v5,&mut v12,&mut v15,&mut v13);
    if (v5._0_8_ != -1 && (v5._0_8_ != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
    }
    v60 = v14;
    if v14 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103a9d9a8 */ panic!("kuna: unstructured goto to label_103a9d9a8");
    }
    /* kuna: unstructured goto to label_103a9dc74 */ panic!("kuna: unstructured goto to label_103a9dc74");
  }
// label_103a9d948:
  if v60 != core::ptr::null_mut__ {
// label_103a9d9a8:
    v39 = v65;
    v23 = v60;
    loop {
      v48 = (*((v23 as i64 + 0x42a) as *mut u16) as u64) as *mut ();
      v43 = (v48 as i64 * 0x18) as *mut u32;
      v50 = 0xffffffffffffffff as *mut ();
      v25 = (v23 as i64 + 8) as *mut u64;
      v51 = (v23 as i64 + 0xe0) as *mut i64;
      loop {
        v52 = v51;
        if v43 == core::ptr::null_mut__ {
          v43 = core::ptr::null_mut__;
          v50 = v48;
          v51 = v52;
          /* kuna: unstructured goto to label_103a9da30 */ panic!("kuna: unstructured goto to label_103a9da30");
        }
        v41 = &mut v25[3];
        v46 = v25[2];
        a3 = (0x11 - v46) as *mut u8;
        if 0x12 <= v46 || a3 == core::ptr::null_mut__ {
          v46 = 0x11;
        }
        v22 = memcmp(_file_open_surfacenavigation_originthread_id_,v25[1] as *mut (),v46);
        v24 = a3;
        if v22 != 0 {
          v24 = (v22 as i64) as *mut u8;
        }
        v1 = 0 < (v24 as i64);
        if (v24 as i64) <= -1 {
          v1 = 0xff;
        }
        v51 = &mut v52[9];
        v50 = (v50 as i64 + 1) as *mut ();
        v43 = &mut v43[-6];
        v25 = v41;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        break;
      }
// label_103a9da30:
      if v39 == 0 {
        /* kuna: unstructured goto to label_103a9dac0 */ panic!("kuna: unstructured goto to label_103a9dac0");
      }
      v23 = *((v23 as i64 + v50 as i64 * 8 + 0x430) as *mut *mut ());
      v39 -= 1;
    }
    if v52[6] == -0x7ffffffffffffffd {
      v23 = v52[8] as *mut ();
      v51 = *v51 as *mut i64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a3 = 0x11 as *mut u8;
      v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut u8;
      if v24 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103a9e5fc */ panic!("kuna: unstructured goto to label_103a9e5fc");
      }
      v24[0x10] = b'e';
      *(v24 as *mut [u8; 16]) = s_10829b8e3._271_16_;
      v15 = 0x11 as *mut u32;
      v87 = ((v24 as u64) >> 0x20) as i32;
      v86 = v24 as u32;
      v20[0] = 0x11 as *mut u8;
      v60 = v48;
      if (v51 as i64) < 0 {
        /* kuna: unstructured goto to label_103a9dc04 */ panic!("kuna: unstructured goto to label_103a9dc04");
      }
      if v51 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v24,v57);
        v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,1) as *mut ();
        if v57 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103a9e620 */ panic!("kuna: unstructured goto to label_103a9e620");
        }
        memcpy(v57,v23,v51 as u64);
      }
      else {
        v57 = 0x1 as *mut ();
      }
      v69 = ((v51 as u64) >> 0x20) as i32;
      v13 = v51 as u32;
      v70 = ((v57 as u64) >> 8) as [u8; 7];
      v18 = v57 as u8;
      v71 = v13;
      v72 = v69;
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(v5,&mut v12,&mut v15,&mut v13);
      if (v5._0_8_ != -1 && (v5._0_8_ != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
      }
      v60 = v14;
      if v14 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103a9db14 */ panic!("kuna: unstructured goto to label_103a9db14");
      }
      /* kuna: unstructured goto to label_103a9dc74 */ panic!("kuna: unstructured goto to label_103a9dc74");
    }
// label_103a9dac0:
    if v60 != core::ptr::null_mut__ {
// label_103a9db14:
      v39 = v65;
// label_103a9db24:
      v49 = *((v60 as i64 + 0x42a) as *mut u16) as u64;
      v43 = (v49 * 0x18) as *mut u32;
      v46 = 0xffffffffffffffff;
      v25 = (v60 as i64 + 8) as *mut u64;
      v51 = (v60 as i64 + 0xe0) as *mut i64;
      loop {
        v52 = v51;
        v48 = v60;
        if v43 == core::ptr::null_mut__ {
          v43 = core::ptr::null_mut__;
          v51 = v52;
          /* kuna: unstructured goto to label_103a9dba0 */ panic!("kuna: unstructured goto to label_103a9dba0");
        }
        v41 = &mut v25[3];
        v2 = v25[2];
        a3 = (0x11 - v2) as *mut u8;
        if 0x12 <= v2 || a3 == core::ptr::null_mut__ {
          v2 = 0x11;
        }
        v22 = memcmp(_navigation_originthread_id_,v25[1] as *mut (),v2);
        v24 = a3;
        if v22 != 0 {
          v24 = (v22 as i64) as *mut u8;
        }
        v1 = 0 < (v24 as i64);
        if (v24 as i64) <= -1 {
          v1 = 0xff;
        }
        v51 = &mut v52[9];
        v46 += 1;
        v43 = &mut v43[-6];
        v25 = v41;
        if !(v1 == 0x1) {
          break;
        }
      }
      v49 = v46; // branch-flip
      if v1 != b'\0' {
// label_103a9dba0:
        if v39 != 0 {
          /* kuna: unstructured goto to label_103a9dba4 */ panic!("kuna: unstructured goto to label_103a9dba4");
        }
      }
      else if v52[6] == -0x7ffffffffffffffd {
        v23 = v52[8] as *mut ();
        v51 = *v51 as *mut i64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        a3 = 0x11 as *mut u8;
        v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut u8;
        if v24 != core::ptr::null_mut__ {
          v24[0x10] = b'n';
          *(v24 as *mut [u8; 16]) = s_10829b8e3._288_16_;
          v15 = 0x11 as *mut u32;
          v87 = ((v24 as u64) >> 0x20) as i32;
          v86 = v24 as u32;
          v20[0] = 0x11 as *mut u8;
          if (v51 as i64) <= -1 {
// label_103a9dc04:
            v8._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v57);
            v57 = SUB168(v8._0_16_,8);
            v24 = SUB168(v8._0_16_,0);
          }
          if v51 == core::ptr::null_mut__ {
            a3 = 0x1 as *mut u8;
// label_103a9dc3c:
            v69 = ((v51 as u64) >> 0x20) as i32;
            v13 = v51 as u32;
            v70 = ((a3 as u64) >> 8) as [u8; 7];
            v18 = a3 as u8;
            v71 = v13;
            v72 = v69;
            __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(v5,&mut v12,&mut v15,&mut v13);
            v48 = v60;
            if (v5._0_8_ != -1 && (v5._0_8_ != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
            }
            /* kuna: unstructured goto to label_103a9dc74 */ panic!("kuna: unstructured goto to label_103a9dc74");
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v24,v57);
          v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,1) as *mut u8;
          if v24 != core::ptr::null_mut__ {
            memcpy(v24,v23,v51 as u64);
            a3 = v24;
            /* kuna: unstructured goto to label_103a9dc3c */ panic!("kuna: unstructured goto to label_103a9dc3c");
          }
          /* kuna: unstructured goto to label_103a9e620 */ panic!("kuna: unstructured goto to label_103a9e620");
        }
        /* kuna: unstructured goto to label_103a9e5fc */ panic!("kuna: unstructured goto to label_103a9e5fc");
      }
      /* kuna: unstructured goto to label_103a9dc74 */ panic!("kuna: unstructured goto to label_103a9dc74");
    }
  }
// label_103a9dc74:
  v47 = &mut v13;
  v41 = 0x60000020 as *mut u64;
  a4 = a1;
  if a2 & 1 == 0 {
// label_103a9e320:
    __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(v7);
    v15 = core::ptr::null_mut__;
    v87 = 0;
    v86 = 1;
    v20[0] = core::ptr::null_mut__;
    v71 = 0x60000020;
    v72 = 0;
    v69 = ((&mut v15 as u64) >> 0x20) as i32;
    v13 = &mut v15 as u32;
    v70 = 0x1097634;
    v18 = 0xd8;
    if __RNvXsZ_NtCsghpBqRFaYSg_4uuid3fmtNtB5_6SimpleNtNtCs8Mbv00yxnRz_4core3fmt8LowerHex3fmt(v7,&mut v13) != 0 {
// label_103a9e570:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredTemporarilyUnavailableretry_after_msreference_idSetupFailedexit_codelogs_availableSetupTimedOutRunnerFailedToStartRunnerDidNotConnectUnknownOrderedMapKeykeykey_bytesLastEntryKey_,0x37,v21,0x109762d08,0x109763508);
// label_103a9e594:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_103a9e5a0:
      v15 = CONCAT71(v70,v18) as *mut u32;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__value_,0x2b,&mut v15,0x109762ae8,0x109763098);
// label_103a9e5cc:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1097596c0);
      /* kuna: unstructured goto to label_103a9e5d8 */ panic!("kuna: unstructured goto to label_103a9e5d8");
    }
    *(&mut v47[0x20] as *mut [u8; 16]) = *(&mut v47[0x34] as *mut [u8; 16]);
    v6._0_8_ = v20[0] as u64;
    v56 = __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime3now();
    v86 = SUB124(v56,8);
    v15 = SUB128(v56,0);
    __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime14duration_since(&mut v13,&mut v15,0,0);
    v53 = f64::from_bits(NEON_ucvtf(CONCAT71(v70,v18)) as u64);
    v54 = f64::from_bits(NEON_ucvtf(v71 as u64) as u64);
    v55 = 0.0;
    if v13 == 0 {
      v55 = v54 / 1000000000.0 + v53;
    }
    v46 = *(&mut a4[0x32] as *mut u8) as u64;
    v39 = v46 - 0x17;
    if *(&mut a4[0x32] as *mut u8) <= 0x17 {
      v39 = 0;
    }
    if v39 != 0 { // branch-flip
      if v39 != 1 { // branch-flip
        v46 = *(&mut a4[0x36] as *mut u64);
        v39 = *(&mut a4[0x34] as *mut i64) + 0x10;
      }
      else {
        v39 = *(&mut a4[0x34] as *mut i64);
        v46 = *(&mut a4[0x36] as *mut u64);
      }
    }
    else {
      v39 = a4 as i64 + 0xc9;
    }
    v8._0_16_ = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtNtCs8Mbv00yxnRz_4core4cell4lazy8LazyCellNtNtNtCs678bS8kaJWH_5regex5regex6string5RegexEE4withNCNvNtCs5yj3heXl1W2_12delta_common15error_redaction12redact_paths0INtNtCshxvaOLs88l5_5alloc6borrow3CoweEEB2z_(&mut v13,0x109767458,v39,v46);
    v27 = SUB168(v8._0_16_,8);
    v44 = SUB168(v8._0_16_,0);
    v23 = CONCAT71(v70,v18) as *mut ();
    v43 = CONCAT44(v72,v71) as *mut u32;
    v32 = CONCAT44(v69,v13) as *mut u32;
    v50 = v23;
    if CONCAT44(v69,v13) as *mut u32 == 0xffffffffffffffff as *mut u32 {
      if 0 <= v72 {
        /* kuna: unstructured goto to label_103a9e528 */ panic!("kuna: unstructured goto to label_103a9e528");
      }
      a3 = core::ptr::null_mut__;
      loop {
        v8._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a3,v43);
        v27 = SUB168(v8._0_16_,8);
        v44 = SUB168(v8._0_16_,0);
// label_103a9e528:
        if v43 == core::ptr::null_mut__ {
          v32 = core::ptr::null_mut__;
          v50 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_103a9e418 */ panic!("kuna: unstructured goto to label_103a9e418");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v44,v27);
        a3 = 0x1 as *mut u8;
        v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v43,1) as *mut ();
        if !(v50 == core::ptr::null_mut__) {
          break;
        }
      }
      memcpy(v50,v23,v43 as u64);
      v47 = &mut v13;
      v32 = v43;
    }
// label_103a9e418:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
    v25 = SUB168(v8._0_16_,0);
    v41 = a6;
    if v25 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103a9e594 */ panic!("kuna: unstructured goto to label_103a9e594");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v25,SUB168(v8._0_16_,8));
    v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
    if v23 != core::ptr::null_mut__ {
      memcpy(v23,a5,a6 as u64);
      *v25 = a6 as u64;
      v25[1] = v23 as u64;
      v25[2] = a6 as u64;
      v25[3] = v31 as u64;
      v25[4] = v59 as u64;
      v25[5] = v58 as u64;
      a0[0x14] = v12;
      a0[0x15] = v63;
      a0[0x16] = v64;
      a0[0x17] = v14 as u64;
      a0[0x18] = v65;
      a0[0x19] = v66;
      v44 = *(&mut v47[0x22] as *mut u64);
      *a0 = *(&mut v47[0x20] as *mut u64);
      a0[1] = v44;
      a0[0x13] = v55;
      a0[2] = v6._0_8_;
      a0[3] = v32 as u64;
      a0[4] = v50 as u64;
      a0[5] = v43 as u64;
      a0[0xf] = 0x10829ba57 as u64;
      a0[0x10] = 5;
      a0[6] = 2;
      a0[7] = v25 as u64;
      a0[0x11] = 0x107811d48;
      a0[0x12] = 4;
      *(&mut a0[8] as *mut [u8; 16]) = dat_1078017b0;
      if (v9 && (v10 != core::ptr::null_mut__)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v10,1);
      }
      return;
    }
    /* kuna: unstructured goto to label_103a9e608 */ panic!("kuna: unstructured goto to label_103a9e608");
  }
  v39 = *(&mut a1[0x44] as *mut i64);
  v32 = *((v39 + 0x10) as *mut *mut u32);
  if (v32 != core::ptr::null_mut__ && (v51 = *((v39 + 0x20) as *mut *mut i64), v51 != core::ptr::null_mut__)) {
    a4 = core::ptr::null_mut__;
    v46 = *((v39 + 0x18) as *mut u64);
    v43 = 0x1 as *mut u32;
    loop {
      v47 = &mut v13;
      if a4 != core::ptr::null_mut__ { // branch-flip
        v42 = a4;
        v49 = v46;
        if *((a4 as i64 + 0x3d2) as *mut u16) <= v46 {
// label_103a9dcec:
          loop {
            v42 = *(&mut a4[0x2c] as *mut *mut u32);
            if v42 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103a9e5cc */ panic!("kuna: unstructured goto to label_103a9e5cc");
            }
            v32 = (v32 as i64 + 1) as *mut u32;
            v40 = &mut a4[0xf4];
            v49 = *(v40 as *mut u16) as u64;
            a4 = v42;
            if !(*((v42 as i64 + 0x3d2) as *mut u16) <= *(v40 as *mut u16)) {
              break;
            }
          }
        }
      }
      else {
        while  {
          a4 = v32;
          v46 != 0
        } {
          v46 -= 1;
          v32 = *(&mut a4[0xf6] as *mut *mut u32);
        }
        v32 = core::ptr::null_mut__;
        v49 = 0;
        v42 = a4;
        if *((a4 as i64 + 0x3d2) as *mut i16) == 0 {
          /* kuna: unstructured goto to label_103a9dcec */ panic!("kuna: unstructured goto to label_103a9dcec");
        }
      }
      if v32 != core::ptr::null_mut__ { // branch-flip
        v40 = &mut v42[v49 * 2 + 0xf8];
        loop {
          a4 = *(v40 as *mut *mut u32);
          v40 = &mut a4[0xf6];
          v32 = (v32 as i64 + -1) as *mut u32;
          if !(v32 != core::ptr::null_mut__) {
            break;
          }
        }
        v46 = 0;
        v32 = &mut v42[v49 * 4];
        a3 = *(&mut v32[2] as *mut *mut u8);
      }
      else {
        v46 = v49 + 1;
        v32 = &mut v42[v49 * 4];
        a3 = *(&mut v32[2] as *mut *mut u8);
        a4 = v42;
      }
      if (a3 as i64) < 0 {
        /* kuna: unstructured goto to label_103a9e204 */ panic!("kuna: unstructured goto to label_103a9e204");
      }
      if a3 != core::ptr::null_mut__ { // branch-flip
        v50 = *(v32 as *mut *mut ());
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
        if v23 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,a3); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v23,v50,a3 as u64);
        v48 = v23;
      }
      else {
        v23 = 0x1 as *mut ();
        v48 = 0x1 as *mut ();
      }
      __RNvNtCs5yj3heXl1W2_12delta_common12sentry_event17redacted_metadata(&mut v16,&mut v42[v49 * 0x12 + 0x2e]);
      v69 = ((a3 as u64) >> 0x20) as i32;
      v13 = a3 as u32;
      v70 = ((v23 as u64) >> 8) as [u8; 7];
      v18 = v23 as u8;
      v7._8_8_ = v23 as u64;
      v7._0_8_ = a3 as u64;
      v6._1_7_ = v76;
      v6[0] = v75;
      v6._8_8_ = v77;
      v82 = v78;
      v83 = v79;
      v84._0_16_ = v11._0_16_;
      v85 = v80;
      v5._1_7_ = v73;
      v5[0] = v16;
      v5._8_8_ = v74 as u64;
      v71 = v13;
      v72 = v69;
      v81 = a3;
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE6insertCs5yj3heXl1W2_12delta_common(&mut v15,&mut v14,v7,v5);
      if v15 != 0xffffffffffffffff as *mut u32 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v15);
      }
      v32 = core::ptr::null_mut__;
      v51 = (v51 as i64 + -1) as *mut i64;
      if !(v51 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v47 = &mut v13;
  if *(&mut a1[0x1a] as *mut u8) == 0x2 {
// label_103a9deec:
    if *a1 & 1 != 0 {
      v17 = *(&mut a1[4] as *mut u64);
      v67 = *(&mut a1[6] as *mut *mut u8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
      if v26 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103a9e650 */ panic!("kuna: unstructured goto to label_103a9e650");
      }
      *((v26 as i64 + 3) as *mut u32) = 0x64695f6e;
      *v26 = 0x6e696f6a;
      v7._8_8_ = v26 as u64;
      v7._0_8_ = 7;
      v81 = 0x7 as *mut u8;
      v15 = core::ptr::null_mut__;
      v87 = 0;
      v86 = 1;
      v20[0] = core::ptr::null_mut__;
      v71 = 0x60000020;
      v72 = 0;
      v69 = ((&mut v15 as u64) >> 0x20) as i32;
      v13 = &mut v15 as u32;
      v70 = 0x1097634;
      v18 = 0xd8;
      a4 = a1;
      if __RNvXs7n_Csakq3HPjOKnm_10entity_idsNtB6_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v17,&mut v13) != 0 {
        /* kuna: unstructured goto to label_103a9e570 */ panic!("kuna: unstructured goto to label_103a9e570");
      }
      v5._8_4_ = v86;
      v5._0_8_ = v15 as u64;
      v5._12_4_ = v87;
      v6._0_8_ = v20[0] as u64;
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(&mut v13,&mut v12,v7,v5);
      v39 = CONCAT44(v69,v13);
      if (v39 != -1 && (v39 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v70,v18),v39,1);
      }
    }
    if *(&mut a1[8] as *mut i64) == 1 {
      v15 = core::ptr::null_mut__;
      v87 = 0;
      v86 = 1;
      v20[0] = core::ptr::null_mut__;
      v71 = 0x60000020;
      v72 = 0;
      v69 = ((&mut v15 as u64) >> 0x20) as i32;
      v13 = &mut v15 as u32;
      v70 = 0x1097634;
      v18 = 0xd8;
      v8._0_16_ = __RNvXs2_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut a1[10],&mut v13);
      a4 = a1;
      if SUB164(v8._0_16_,0) != 0 {
        /* kuna: unstructured goto to label_103a9e570 */ panic!("kuna: unstructured goto to label_103a9e570");
      }
      v7._8_4_ = v86;
      v7._0_8_ = v15 as u64;
      v7._12_4_ = v87;
      v81 = v20[0];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(SUB168(v8._0_16_,0),SUB168(v8._0_16_,8));
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
      if v25 != core::ptr::null_mut__ {
        v44 = CONCAT26(s_10829ba24._6_2_,s_10829ba24._0_6_);
        *v25 = v44;
        a3 = CONCAT62(s_10829ba24._8_6_,s_10829ba24._6_2_) as *mut u8;
        *((v25 as i64 + 6) as *mut *mut u8) = a3;
        v5._8_8_ = v25 as u64;
        v5._0_8_ = 0xe;
        v6._0_8_ = 0xe;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,v7);
        v69 = -0x80000000;
        v13 = 3;
        v8._0_16_ = __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE6insertCs5yj3heXl1W2_12delta_common(&mut v15,&mut v14,v5,&mut v13);
        v28 = SUB168(v8._0_16_,8);
        v27 = SUB168(v8._0_16_,0);
        if v15 != 0xffffffffffffffff as *mut u32 {
          v8._0_16_ = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v15);
          v28 = SUB168(v8._0_16_,8);
          v27 = SUB168(v8._0_16_,0);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v27,v28);
        v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
        if v25 != core::ptr::null_mut__ {
          *v25 = v44;
          *((v25 as i64 + 6) as *mut *mut u8) = a3;
          v15 = 0xe as *mut u32;
          v87 = ((v25 as u64) >> 0x20) as i32;
          v86 = v25 as u32;
          v20[0] = 0xe as *mut u8;
          v70 = SUB167(v7._0_16_,9);
          v18 = SUB161(v7._0_16_,8);
          v69 = SUB164(v7._0_16_,4);
          v13 = SUB164(v7._0_16_,0);
          v72 = ((v81 as u64) >> 0x20) as i32;
          v71 = v81 as u32;
          __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(v5,&mut v12,&mut v15,&mut v13);
          if (v5._0_8_ != -1 && (v5._0_8_ != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
          }
          /* kuna: unstructured goto to label_103a9e0cc */ panic!("kuna: unstructured goto to label_103a9e0cc");
        }
      }
      /* kuna: unstructured goto to label_103a9e614 */ panic!("kuna: unstructured goto to label_103a9e614");
    }
// label_103a9e0cc:
    v39 = *(&mut a1[0x26] as *mut i64);
    a4 = a1;
    if v39 == 0 {
      /* kuna: unstructured goto to label_103a9e320 */ panic!("kuna: unstructured goto to label_103a9e320");
    }
    a3 = *(&mut a1[0x24] as *mut *mut u8);
    v19._0_16_ = *(&mut a3[0x10] as *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut u8;
    if v24 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103a9e62c */ panic!("kuna: unstructured goto to label_103a9e62c");
    }
    v24[0x10] = b'd';
    *(v24 as *mut [u8; 16]) = s_10829ba24._14_16_;
    v7._8_8_ = v24 as u64;
    v7._0_8_ = 0x11;
    v81 = 0x11 as *mut u8;
    v15 = core::ptr::null_mut__;
    v87 = 0;
    v86 = 1;
    v20[0] = core::ptr::null_mut__;
    v71 = 0x60000020;
    v72 = 0;
    v69 = ((&mut v15 as u64) >> 0x20) as i32;
    v13 = &mut v15 as u32;
    v70 = 0x1097634;
    v18 = 0xd8;
    if __RNvXs8_NtCs3D23YHuNlAj_7deltadb7historyNtB5_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v19,&mut v13) != 0 {
      /* kuna: unstructured goto to label_103a9e570 */ panic!("kuna: unstructured goto to label_103a9e570");
    }
    v5._8_4_ = v86;
    v5._0_8_ = v15 as u64;
    v5._12_4_ = v87;
    v6._0_8_ = v20[0] as u64;
    v44 = __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(&mut v13,&mut v12,v7,v5);
    v29 = CONCAT44(v69,v13);
    if (v29 != -1 && (v29 != 0)) {
      v8._0_16_ = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v70,v18),v29,1);
      v29 = SUB168(v8._0_16_,8);
      v44 = SUB168(v8._0_16_,0);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v44,v29);
    v8._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1);
    v44 = SUB168(v8._0_16_,8);
    v24 = SUB168(v8._0_16_,0);
    if v24 != core::ptr::null_mut__ {
      v24[0x10] = b'_';
      v24[0x11] = b'i';
      v24[0x12] = b'd';
      v24[0x13] = b's';
      *(v24 as *mut [u8; 16]) = s_10829ba24._31_16_;
      v17 = 0x14;
      v68 = 0x14;
      v5._8_8_ = &mut (&mut a3[0x10])[v39 * 0x10] as u64;
      v5._0_8_ = &mut a3[0x10] as u64;
      v6._0_8_ = 1;
      v42 = (v39 + -1) as *mut u32;
      a3 = (v42 as i64 * 0x18) as *mut u8;
      v67 = v24;
      if v42 <= (0x555555555555555 as *mut u32) {
        /* kuna: unstructured goto to label_103a9e214 */ panic!("kuna: unstructured goto to label_103a9e214");
      }
      v47 = core::ptr::null_mut__;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v47,a3);
// label_103a9e204:
        v43 = core::ptr::null_mut__;
        v8._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v48);
        v44 = SUB168(v8._0_16_,8);
        v24 = SUB168(v8._0_16_,0);
// label_103a9e214:
        if a3 == core::ptr::null_mut__ {
          v42 = core::ptr::null_mut__;
          v39 = 8;
          /* kuna: unstructured goto to label_103a9e240 */ panic!("kuna: unstructured goto to label_103a9e240");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v24,v44);
        v47 = 0x8 as *mut u32;
        v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,8);
        if !(v39 == 0) {
          break;
        }
      }
      v47 = &mut v13;
// label_103a9e240:
      v87 = ((v39 as u64) >> 0x20) as i32;
      v86 = v39 as u32;
      v20[0] = core::ptr::null_mut__;
      v70 = 0;
      v18 = b'\0';
      v69 = ((v20 as u64) >> 0x20) as i32;
      v13 = v20 as u32;
      v71 = v86;
      v72 = v87;
      v15 = v42;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_4skip4SkipINtNtNtBc_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEENvYB1F_NtNtCshxvaOLs88l5_5alloc6string8ToString9to_stringENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB3l_8for_each4callNtB2y_6StringNCINvMsj_NtB2A_3vecINtB4K_3VecB4o_E14extend_trustedBN_E0E0ECs5yj3heXl1W2_12delta_common(v5,&mut v13);
      *(&mut v47[0x18] as *mut [u8; 16]) = *(&mut v47[0x34] as *mut [u8; 16]);
      v81 = v20[0];
      __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB1Y_6string6StringEECs5yj3heXl1W2_12delta_common(&mut v13,v7);
      if CONCAT44(v69,v13) != -1 {
        *(&mut v47[0x3c] as *mut u64) = *(&mut v47[8] as *mut u64);
        *(&mut v47[0x3e] as *mut u64) = *(&mut v47[10] as *mut u64);
        *(&mut v47[0x40] as *mut [u8; 16]) = *(&mut v47[0xc] as *mut [u8; 16]);
        v88 = v79;
        v4._4_4_ = v69;
        v4._0_4_ = v13;
        v4[8] = v18;
        v4._9_7_ = v70;
        *(&mut v47[0x34] as *mut [u8; 16]) = v4._0_16_;
        *(&mut v47[0x38] as *mut [u8; 16]) = *(&mut v47[4] as *mut [u8; 16]);
        __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE6insertCs5yj3heXl1W2_12delta_common(&mut v13,&mut v14,&mut v17,&mut v15);
        if CONCAT44(v69,v13) != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v13);
        }
        a3 = v7._8_8_ as *mut u8;
        if v81 != core::ptr::null_mut__ {
          v43 = (v7._8_8_ + 8) as *mut u32;
          v24 = v81;
          loop {
            if *(&mut v43[-2] as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v43 as *mut u64),*(&mut v43[-2] as *mut i64),1);
            }
            v43 = &mut v43[6];
            v24 = &mut v24[-1];
            if !(v24 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v7._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3,v7._0_8_ * 0x18,8);
        }
        /* kuna: unstructured goto to label_103a9e320 */ panic!("kuna: unstructured goto to label_103a9e320");
      }
      /* kuna: unstructured goto to label_103a9e5a0 */ panic!("kuna: unstructured goto to label_103a9e5a0");
    }
    /* kuna: unstructured goto to label_103a9e638 */ panic!("kuna: unstructured goto to label_103a9e638");
  }
  v69 = ((*(&mut a1[0x18] as *mut u64) as u64) >> 0x20) as i32;
  v13 = *(&mut a1[0x18] as *mut u64) as u32;
  v44 = *((a1 as i64 + 0x71) as *mut u64);
  v71._0_1_ = ((*((a1 as i64 + 0x69) as *mut u64) as u64) >> 0x38) as u8;
  v70 = *((a1 as i64 + 0x69) as *mut u64) as [u8; 7];
  v16 = ((v44 as u64) >> 0x38) as u8;
  v72 = ((v44 as u64) >> 0x18) as i32;
  v71._1_3_ = v44 as [u8; 3];
  v74 = SUB168(*((a1 as i64 + 0x79) as *mut [u8; 16]),7);
  v73 = SUB167(*((a1 as i64 + 0x79) as *mut [u8; 16]),0);
  v76 = ((*(&mut a1[0x22] as *mut u64) as u64) >> 8) as [u8; 7];
  v75 = *(&mut a1[0x22] as *mut u64) as u8;
  v18 = *(&mut a1[0x1a] as *mut u8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u8;
  if v24 != core::ptr::null_mut__ {
    v24[8] = b'd';
    *(v24 as *mut u64) = s_10829b8e3._305_8_;
    v17 = 9;
    v67 = v24;
    v68 = 9;
    v5._0_16_ = ZEXT816(1) << 0x40;
    v8._8_8_ = 0;
    v8._0_8_ = v6._8_8_;
    v6._0_16_ = v8._0_16_ << 0x40;
    v20[0] = 0x60000020 as *mut u8;
    v15 = v5 as *mut u32;
    v87 = 1;
    v86 = 0x97634d8;
    a4 = a1;
    if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v13,&mut v15) == 0 {
      v7._0_16_ = v5._0_16_;
      v81 = v6._0_8_ as *mut u8;
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCs5yj3heXl1W2_12delta_common(&mut v15,&mut v12,&mut v17,v7);
      if (v15 != 0xffffffffffffffff as *mut u32 && (v15 != core::ptr::null_mut__)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v87,v86),v15,1);
      }
      /* kuna: unstructured goto to label_103a9deec */ panic!("kuna: unstructured goto to label_103a9deec");
    }
    /* kuna: unstructured goto to label_103a9e570 */ panic!("kuna: unstructured goto to label_103a9e570");
  }
// label_103a9e644:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
// label_103a9e650:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,a3);
}
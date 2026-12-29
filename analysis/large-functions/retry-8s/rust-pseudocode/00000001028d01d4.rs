// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1028d01d4; symbol: __RNvNtCs8IpwkmZUuEM_11thread_view7summary30parse_generated_search_summary

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view7summary30parse_generated_search_summary(mut a0: *mut u64, mut a1: *mut *const (), mut a2: *mut *const ()) -> i64
{
  let mut v1: u64; // stack - 0x248 | stack - 0x250 | x11 | x9
  let mut v2: u8; // w10 | w11 | w12 | w13 | w14 | w23 | w24
  let mut v3: u8; // w8
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x1e0 | stack - 0x290
  let mut v5: [u8; 16]; // q1 | q2 | stack - 0x1d0 | stack - 0x280
  let mut v6: [u8; 16]; // d0 | q0 | q1 | ram 0x109647b28 | stack - 0x100 | stack - 0x168 | stack - 0x170 | stack - 0x340 | stack - 0xa8 | stack - 0xb0 | x1:x0
  let mut v7: [u8; 16]; // q0 | q3 | stack - 0x1b0
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x150 | stack - 0xbf | stack - 0xc0 | stack - 0xf8
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x350 | stack - 0x8f | stack - 0x90 | stack - 0xb0 | x23 | x9
  let mut v10: bool; // tmpzr | w26 | zr
  let mut v11: bool; // tmpzr | w22 | zr
  let mut v12: *mut *const (); // d0 | stack - 0x128 | stack - 0x130 | stack - 0x330 | stack - 0x340 | stack - 0x88 | stack - 0x90 | x0 | x20 | x24 | x8 | x9
  let mut v13: [u8; 16]; // q0 | q1 | ram 0x109647b38 | stack - 0x350
  let mut v14: u64; // q0 | stack - 0x2a8 | stack - 0x308 | x1
  let mut v15: *mut *const (); // stack - 0x130 | stack - 0x340 | stack - 0x90 | w8 | x21 | x23 | x28 | x8 | x9
  let mut v16: *mut *const (); // stack - 0x238 | stack - 0x258 | x10 | x22 | x8
  let mut v17: *mut *const (); // d1 | stack - 0x130 | stack - 0x2d0 | stack - 0x330 | x1 | x21
  let mut v18: i64; // stack - 0x270 | x1
  let mut v19: *const (); // stack - 0x90
  let mut v20: *mut *const (); // stack - 0xc8 | x23 | x28 | x8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x150 | stack - 0xb0 | x8
  let mut v22: *mut *const (); // q1 | stack - 0x130 | stack - 0x188 | stack - 0xe8 | x28 | x8
  let mut v23: *mut *const (); // stack - 0x128 | stack - 0x88 | stack - 0xa8 | stack - 0xc0 | x0 | x24 | x25 | x8 | x9
  let mut v24: [u8; 16]; // q0 | q1 | ram 0x109647b28 | stack - 0x220 | stack - 0x340 | x1
  let mut v25: i64; // d0 | d1 | stack - 0x100 | stack - 0x150 | stack - 0x1a0 | stack - 0x2a0 | stack - 0x300 | x8
  let mut v26: [u8; 16]; // d0 | q0 | q1 | stack - 0x1e0 | stack - 0x290 | stack - 0x2f0 | x10 | x8
  let mut v27: i64; // d0 | stack - 0x100 | stack - 0x150 | stack - 0x1a0 | stack - 0x1f0 | x8
  let mut v28: [u8; 16]; // q1 | stack - 0x1e0 | stack - 0x290 | x8
  let mut v29: [u8; 17]; // stack - 0x71
  let mut v30: bool; // tmpzr | w10 | w22 | zr
  let mut v31: bool; // tmpzr | w22 | w26 | zr
  let mut v32: i64; // stack - 0x260 | stack - 0xb0 | x0 | x1 | x12 | x23 | x8
  let mut v33: u64; // q0 | stack - 0x2b8 | stack - 0x318 | x0 | x1 | x2 | x25
  let mut v34: *mut *const (); // stack - 0x128 | stack - 0x2c8 | stack - 0x88 | stack - 0xa8 | stack - 0xc0 | stack - 0xd0 | x0 | x20 | x21 | x22 | x24 | x25 | x28
  let mut v35: *mut *const (); // stack - 0x128 | stack - 0x88 | stack - 0xa8 | stack - 0xc0 | x0 | x23 | x24
  let mut v36: u64; // d1 | stack - 0x248 | stack - 0x320 | x1 | x10 | x22 | x8 | x9
  let mut v37: u64; // d0 | stack - 0x2b0 | stack - 0x310 | x1 | x26 | x3
  let mut v38: *mut *const (); // d0 | q1 | stack - 0x110 | stack - 0x120 | stack - 0x128 | stack - 0x238 | stack - 0x258 | stack - 0x2c8 | stack - 0x310 | stack - 0x318 | stack - 0x328 | stack - 0x88 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x28 | x8
  let mut v39: *mut u8; // stack - 0x90 | x8
  let mut v40: u64; // q0 | stack - 0x230 | stack - 0x250 | stack - 0x308 | x1 | x25 | x8 | x9
  let mut v41: *mut *const (); // q0 | stack - 0x120 | stack - 0x130 | stack - 0x2d0 | stack - 0x328 | stack - 0xd0 | x0 | x1 | x2 | x20 | x21 | x22 | x24 | x8
  let mut v42: u32; // w24 | w8
  let mut v43: *mut *const (); // d0 | stack - 0x128 | stack - 0x180 | stack - 0x88 | stack - 0xe0 | x0 | x20 | x23 | x24 | x25
  let mut v44: bool; // w25
  let mut v45: bool; // tmpzr | w25 | w26 | zr
  let mut v46: i32; // w25
  let mut v47: *mut *const (); // q0 | stack - 0x120 | stack - 0x128 | stack - 0x160 | stack - 0x178 | stack - 0x80 | stack - 0xa0 | stack - 0xd8 | x0 | x22 | x24 | x25 | x8 | x9
  let mut v48: *mut *const (); // d1 | stack - 0x120 | x26
  let mut v49: *mut *const (); // stack - 0x108 | stack - 0x120 | x0 | x27
  let mut v50: *mut *const (); // q1 | stack - 0x130 | stack - 0x188 | stack - 0xe8 | x28
  let mut v51: *mut *const (); // d1 | q1 | stack - 0x118 | stack - 0x128 | stack - 0x130 | stack - 0x1b8 | stack - 0x2d0 | stack - 0x318 | stack - 0x330 | stack - 0xc8 | x1 | x21 | x23 | x28
  let mut v52: *mut *const (); // stack - 0x108 | stack - 0x368 | stack - 0x80 | x10 | x8
  let mut v53: *mut *const (); // d1 | stack - 0x120 | stack - 0x360 | stack - 0x80 | x8 | x9
  let mut v54: *mut *const (); // stack - 0x110 | stack - 0x358 | stack - 0x88 | x0 | x8
  let mut v55: i64; // stack - 0x350 | stack - 0xb0 | x9
  let mut v56: [u8; 16]; // stack - 0x338 | stack - 0x340 | x23 | x28 | x8
  let mut v57: i64; // q0 | q1 | stack - 0x148 | stack - 0x198 | stack - 0x298 | stack - 0x2f8 | stack - 0xf8 | x9
  let mut v58: [u8; 16]; // d1 | q1 | q2 | stack - 0x1d0 | stack - 0x280 | stack - 0x2d8 | stack - 0x2e0 | x10 | x8 | x9
  let mut v59: *mut *const (); // q1 | stack - 0x128 | stack - 0x2c8 | stack - 0x328 | stack - 0x88 | stack - 0xa8 | stack - 0xc0 | stack - 0xd0 | x0 | x20 | x21 | x22 | x23 | x24 | x25
  let mut v60: [u8; 16]; // d0 | q0 | q4 | stack - 0x210 | stack - 0x2c0 | stack - 0x318 | stack - 0x320 | x1
  let mut v61: [u8; 16]; // d0 | q0 | q3 | stack - 0x1b0 | stack - 0x2b0 | stack - 0x308 | stack - 0x310 | x1 | x26
  let mut v62: i64; // d0 | d1 | stack - 0x100 | stack - 0x150 | stack - 0x1a0 | stack - 0x2a0
  let mut v63: i64; // q0 | q1 | stack - 0x148 | stack - 0x198 | stack - 0x298 | stack - 0xf8
  let mut v64: i64; // stack - 0x268 | x13 | x9
  let mut v65: i64; // stack - 0x260 | x12 | x8
  let mut v66: u64; // stack - 0x230 | stack - 0x250 | x8 | x9
  let mut v67: u64; // stack - 0x248 | x10 | x11 | x12 | x8 | x9
  let mut v68: u64; // stack - 0x240
  let mut v69: *mut *const (); // stack - 0x238 | stack - 0x258 | x22
  let mut v70: u64; // stack - 0x230 | stack - 0x250 | x8
  let mut v71: u8; // stack - 0x228 | w8
  let mut v72: [u8; 16]; // q0 | q1 | q4 | ram 0x109647b38 | stack - 0x210 | stack - 0x2c0 | stack - 0x350 | x1
  let mut v73: [u8; 16]; // q0 | q3 | stack - 0x1b0 | stack - 0x200
  let mut v74: i64; // q0 | stack - 0x148 | stack - 0x198 | stack - 0x1e8 | stack - 0xf8
  let mut v75: [u8; 16]; // q2 | stack - 0x1d0 | stack - 0x280
  let mut v76: *mut *const (); // d1 | stack - 0x120 | stack - 0x1c0 | stack - 0x360 | stack - 0x80 | x26 | x8 | x9
  let mut v77: *mut *const (); // q1 | stack - 0x118 | stack - 0x130 | stack - 0x1b8 | stack - 0xc8 | x23
  let mut v78: i64; // d0 | stack - 0x100 | stack - 0x150 | stack - 0x1a0
  let mut v79: i64; // q0 | stack - 0x148 | stack - 0x198 | stack - 0xf8
  let mut v80: *mut *const (); // d1 | stack - 0x140 | stack - 0x190 | stack - 0x80 | stack - 0xa0 | stack - 0xb8 | stack - 0xf0 | x8
  let mut v81: *mut *const (); // q1 | stack - 0x130 | stack - 0x188 | stack - 0xe8 | x28
  let mut v82: *mut *const (); // d0 | stack - 0x128 | stack - 0x180 | stack - 0xe0 | x0 | x24 | x25
  let mut v83: *mut *const (); // q0 | stack - 0x120 | stack - 0x128 | stack - 0x160 | stack - 0x178 | stack - 0x80 | stack - 0xa0 | stack - 0xd8 | x0 | x22 | x24 | x25 | x8 | x9
  let mut v84: u64; // d0 | stack - 0x170 | stack - 0xb0
  let mut v85: u64; // q0 | stack - 0x168 | stack - 0xa8
  let mut v86: *mut *const (); // q0 | stack - 0x160 | stack - 0x80 | stack - 0xa0 | stack - 0xd8 | x8 | x9
  let mut v87: *mut *const (); // d1 | stack - 0x140 | stack - 0x80 | stack - 0xb8 | stack - 0xf0 | x8
  let mut v88: *mut *const (); // d0 | q1 | stack - 0x128 | stack - 0x318 | stack - 0x330 | stack - 0x88 | stack - 0xa8 | stack - 0xc0 | x0 | x20 | x22 | x23 | x24 | x25
  let mut v89: *mut *const (); // d0 | d1 | q0 | stack - 0x120 | stack - 0x310 | stack - 0x328 | stack - 0x360 | stack - 0x80 | x21 | x24 | x25 | x26 | x27 | x8 | x9
  let mut v90: *mut *const (); // q1 | stack - 0x118 | stack - 0x130 | stack - 0xc8 | x10 | x23
  let mut v91: *mut *const (); // stack - 0x110 | stack - 0x128 | stack - 0x238 | stack - 0x258 | stack - 0x358 | stack - 0x88 | x0 | x20 | x22 | x24 | x25 | x8
  let mut v92: *mut *const (); // stack - 0x108 | stack - 0x120 | stack - 0x368 | stack - 0x80 | x10 | x27 | x8
  let mut v93: *mut *const (); // d1 | stack - 0x140 | stack - 0x80 | stack - 0xa0 | stack - 0xb8 | stack - 0xf0 | x8
  let mut v94: *mut *const (); // d0 | stack - 0x128 | stack - 0x180 | stack - 0xe0 | x0 | x24 | x25
  let mut v95: *mut *const (); // q0 | stack - 0x120 | stack - 0x128 | stack - 0x160 | stack - 0x178 | stack - 0x80 | stack - 0xa0 | stack - 0xd8 | x0 | x22 | x24 | x25 | x8 | x9
  let mut v96: *mut *const (); // stack - 0xd0 | x0 | x20 | x21 | x22 | x24
  let mut v97: u8; // stack - 0xc0
  let mut v98: [u8; 7]; // stack - 0xbf
  let mut v99: *mut *const (); // stack - 0x80 | stack - 0xb8 | x8
  let mut v100: *mut *const (); // d1 | stack - 0x80 | stack - 0xa0 | stack - 0xf0 | x8
  let mut v101: [u8; 7]; // stack - 0x8f
  let mut v102: *mut *const (); // stack - 0x120 | stack - 0x80 | x8
  
  v41 = core::ptr::null_mut__;
  v49 = &mut v15 as *mut *const ();
  loop {
    loop {
      if 0x10 <= ((a2 as i64 - v41 as i64) as u64) { // branch-flip
        v6._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x7b,&mut a1[v41 as i64],a2 as i64 - v41 as i64);
        v36 = SUB168(v6._0_16_,8);
        v32 = SUB168(v6._0_16_,0);
        if v32 != 1 {
          /* kuna: unstructured goto to label_1028d0308 */ panic!("kuna: unstructured goto to label_1028d0308");
        }
      }
      else {
        v36 = 0;
        if a2 == v41 {
          v32 = 0;
          /* kuna: unstructured goto to label_1028d0308 */ panic!("kuna: unstructured goto to label_1028d0308");
        }
        while (&mut a1[v41 as i64])[v36] != 0x7b {
          v36 += 1;
          if a2 as i64 - v41 as i64 == v36 {
            v32 = 0;
            /* kuna: unstructured goto to label_1028d0308 */ panic!("kuna: unstructured goto to label_1028d0308");
          }
        }
        v32 = 1;
      }
      v51 = &mut v41[v36];
      v41 = &mut v51[1];
      if v51 < a2 {
        break;
      }
      if a2 < v41 {
        /* kuna: unstructured goto to label_1028d0308 */ panic!("kuna: unstructured goto to label_1028d0308");
      }
    }
    if !((v41 <= a2 && (a1[v51 as i64] != 0x7b))) {
      break;
    }
  }
  if a1[v51 as i64] == 0x7b {
    v38 = &mut a1[v51 as i64];
    v41 = a2;
    loop {
      v6._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr7memrchr(0x7d,a1,v41);
      v41 = SUB168(v6._0_16_,8);
      v32 = SUB168(v6._0_16_,0);
      if v32 != 1 {
        break;
      }
      if (v41 < a2 && (a1[v41 as i64] == 0x7d)) {
        v41 = &mut v41[1];
        if (v51 <= v41 && ((v41 == a2 || (0xc0 <= (a1[v41 as i64] as u8))))) {
          v68 = 0;
          v18 = 0;
          v64 = 1;
          v65 = 0;
          v71 = 0x80;
          v66 = v41 as i64 - v51 as i64;
          v67 = 0;
          v16 = v38;
          v69 = v38;
          v70 = v66;
          if v66 == 0 {
            /* kuna: unstructured goto to label_1028d03a4 */ panic!("kuna: unstructured goto to label_1028d03a4");
          }
          v36 = 0;
          /* kuna: unstructured goto to label_1028d037c */ panic!("kuna: unstructured goto to label_1028d037c");
        }
        break;
      }
      if a2 < v41 {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1028d0308 */ panic!("kuna: unstructured goto to label_1028d0308");
// label_1028d0454:
  loop {
    v38 = v20;
    v2 = v16[v36] as u8;
    if !(0x21 <= v2 || 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0) {
      v67 = v36 + 1;
      v36 = v67;
      if v40 == v67 {
        break;
      }
      /* kuna: unstructured goto to label_1028d0454 */ panic!("kuna: unstructured goto to label_1028d0454");
    }
    v34 = v56._0_8_ as *mut *const ();
    v12 = a1;
    if v2 == 0x7d {
      if v41 != 0xffffffffffffffff as *mut *const () {
        v30 = v56._0_8_ as *mut *const () == 0xffffffffffffffff as *mut *const ();
        if v30 {
          v101 = 0x107e4c6;
          v19 = 0xc2;
          v23 = 0x7 as *mut *const ();
          v15 = &mut v19 as *mut *const ();
          v88 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v35 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECs8IpwkmZUuEM_11thread_view(0x10939cd54,&mut v15) as *mut *const ();
          v31 = 1;
        }
        else {
          v31 = v51 == 0xffffffffffffffff as *mut *const ();
          if v31 {
            v101 = 0x106fed3;
            v19 = 0x28;
            v23 = 0x8 as *mut *const ();
            v15 = &mut v19 as *mut *const ();
            v88 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
            v35 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECs8IpwkmZUuEM_11thread_view(0x10939cd54,&mut v15) as *mut *const ();
          }
          else {
            if v55 != -1 {
              v84 = v9._0_8_;
              v85 = v9._8_8_;
              v86 = v100;
              v8[8] = v97;
              v8._0_8_ = v20 as u64;
              v8._9_7_ = v98;
              v87 = v99;
              v51 = v56._0_8_ as *mut *const ();
              /* kuna: unstructured goto to label_1028d0f64 */ panic!("kuna: unstructured goto to label_1028d0f64");
            }
            v33 = CONCAT71(v98,v97);
            v101 = 0x107e4c6;
            v19 = 0xc9;
            v23 = 0x7 as *mut *const ();
            v15 = &mut v19 as *mut *const ();
            v88 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
            v35 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECs8IpwkmZUuEM_11thread_view(0x10939cd54,&mut v15) as *mut *const ();
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v20);
            if v38 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v38 as i64 * 0x18,8);
            }
          }
          if v56._0_8_ as *mut *const () != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v56._0_8_,1);
          }
        }
        v45 = 1;
        v44 = 1;
        if v41 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v41,1);
        }
        v32 = v9._0_8_;
        v10 = v31;
        v11 = v30;
        /* kuna: unstructured goto to label_1028d1a4c */ panic!("kuna: unstructured goto to label_1028d1a4c");
      }
      v101 = 0x107e4c6;
      v19 = 0xbd;
      v23 = 0x5 as *mut *const ();
      v33 = 0x10939cd54;
// label_1028d188c:
      v15 = &mut v19 as *mut *const ();
      v88 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
      v35 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECs8IpwkmZUuEM_11thread_view(v33,&mut v15) as *mut *const ();
      /* kuna: unstructured goto to label_1028d0eb4 */ panic!("kuna: unstructured goto to label_1028d0eb4");
    }
    if v30 {
      if v2 != 0x22 {
// label_1028d19c4:
        v15 = 0x11 as *mut *const ();
        /* kuna: unstructured goto to label_1028d0e84 */ panic!("kuna: unstructured goto to label_1028d0e84");
      }
    }
    else {
      if v2 != 0x2c {
// label_1028d1858:
        v15 = 0x8 as *mut *const ();
        /* kuna: unstructured goto to label_1028d0e84 */ panic!("kuna: unstructured goto to label_1028d0e84");
      }
      v36 += 1;
      v67 = v36;
      if v40 <= v36 {
        /* kuna: unstructured goto to label_1028d0e00 */ panic!("kuna: unstructured goto to label_1028d0e00");
      }
      loop {
        v2 = v16[v36] as u8;
        if 0x22 < v2 {
          /* kuna: unstructured goto to label_1028d19b4 */ panic!("kuna: unstructured goto to label_1028d19b4");
        }
        if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
          break;
        }
        v36 += 1;
        v67 = v36;
        if v40 == v36 {
          /* kuna: unstructured goto to label_1028d0e00 */ panic!("kuna: unstructured goto to label_1028d0e00");
        }
      }
      if v2 != 0x22 {
// label_1028d19b4:
        v67 = v36;
        if v2 == 0x7d {
          v15 = 0x15 as *mut *const ();
          /* kuna: unstructured goto to label_1028d0e84 */ panic!("kuna: unstructured goto to label_1028d0e84");
        }
        /* kuna: unstructured goto to label_1028d19c4 */ panic!("kuna: unstructured goto to label_1028d19c4");
      }
    }
    v67 = v36 + 1;
    v65 = 0;
    __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read9parse_str(&mut v15,&mut v16,&mut v18);
    v35 = v88;
    if v15 == 0x2 as *mut *const () {
      /* kuna: unstructured goto to label_1028d0eb4 */ panic!("kuna: unstructured goto to label_1028d0eb4");
    }
    if v89 != 0x8 as *mut *const () {
      if v89 != 0x7 as *mut *const () { // branch-flip
        if (v89 != 0x5 as *mut *const () || (*(v88 as *mut i32) != 0x6c746974 || v88[4] != 0x65)) {
// label_1028d0644:
          v36 = v67;
          if v67 < v66 {
            loop {
              v2 = v16[v36] as u8;
              if 0x3a < v2 {
                /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
              }
              if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
                break;
              }
              v67 = v36 + 1;
              v36 = v67;
              if v66 == v67 {
                /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
              }
            }
            if v2 != 0x3a {
              /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
            }
            v36 += 1;
            v65 = 0;
            v67 = v36;
            if v36 < v66 {
              v46 = 0;
              v38 = v16;
              v40 = v66;
// label_1028d06c0:
              v36 += 5;
              loop {
                v2 = v38[v36 - 5] as u8;
                v35 = (v2 as u64) as *mut *const ();
                if 0x2c < v2 {
                  break;
                }
                if 0x22 < v2 {
                  /* kuna: unstructured goto to label_1028d08fc */ panic!("kuna: unstructured goto to label_1028d08fc");
                }
                if 1 << (v35 as u64 & 0x3f) & 0x100002600 == 0 {
                  if v35 != 0x22 as *mut *const () {
                    /* kuna: unstructured goto to label_1028d08fc */ panic!("kuna: unstructured goto to label_1028d08fc");
                  }
                  v67 = v36 - 4;
                  v35 = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read10ignore_str(&mut v16) as *mut *const ();
                  /* kuna: unstructured goto to label_1028d0910 */ panic!("kuna: unstructured goto to label_1028d0910");
                }
                v67 = v36 - 4;
                v36 += 1;
                if v36 - v40 == 5 {
                  /* kuna: unstructured goto to label_1028d0e00 */ panic!("kuna: unstructured goto to label_1028d0e00");
                }
              }
              if v2 > 0x6d {
                if v2 != 0x6e { // branch-flip
                  if v2 != 0x74 {
                    if v2 == 0x7b {
                      /* kuna: unstructured goto to label_1028d07c4 */ panic!("kuna: unstructured goto to label_1028d07c4");
                    }
// label_1028d08fc:
                    if 10 <= v2 as u32 - 0x30 {
                      v15 = 0xa as *mut *const ();
                      /* kuna: unstructured goto to label_1028d0e84 */ panic!("kuna: unstructured goto to label_1028d0e84");
                    }
                    /* kuna: unstructured goto to label_1028d0908 */ panic!("kuna: unstructured goto to label_1028d0908");
                  }
                  v67 = v36 - 4;
                  v1 = v67;
                  if v67 <= v40 {
                    v1 = v40;
                  }
                  if v67 < v40 {
                    v67 = v36 - 3;
                    if v38[v36 - 4] == 0x72 {
                      if v67 == v1 {
                        /* kuna: unstructured goto to label_1028d1048 */ panic!("kuna: unstructured goto to label_1028d1048");
                      }
                      v67 = v36 - 2;
                      if v38[v36 - 3] == 0x75 {
                        if v67 == v1 {
                          /* kuna: unstructured goto to label_1028d1048 */ panic!("kuna: unstructured goto to label_1028d1048");
                        }
                        v3 = v38[v36 - 2] as u8;
                        v67 = v36 - 1;
// label_1028d0874:
                        if v3 == b'e' {
                          /* kuna: unstructured goto to label_1028d0914 */ panic!("kuna: unstructured goto to label_1028d0914");
                        }
                      }
                    }
                    /* kuna: unstructured goto to label_1028d1080 */ panic!("kuna: unstructured goto to label_1028d1080");
                  }
                }
                else {
                  v67 = v36 - 4;
                  v1 = v67;
                  if v67 <= v40 {
                    v1 = v40;
                  }
                  if v40 > v67 {
                    v67 = v36 - 3;
                    if v38[v36 - 4] == 0x75 {
                      if v67 == v1 {
                        /* kuna: unstructured goto to label_1028d1048 */ panic!("kuna: unstructured goto to label_1028d1048");
                      }
                      v67 = v36 - 2;
                      if v38[v36 - 3] == 0x6c {
                        if v67 == v1 {
                          /* kuna: unstructured goto to label_1028d1048 */ panic!("kuna: unstructured goto to label_1028d1048");
                        }
                        v67 = v36 - 1;
                        if v38[v36 - 2] == 0x6c {
                          /* kuna: unstructured goto to label_1028d0914 */ panic!("kuna: unstructured goto to label_1028d0914");
                        }
                      }
                    }
// label_1028d1080:
                    v15 = 0x9 as *mut *const ();
                    /* kuna: unstructured goto to label_1028d104c */ panic!("kuna: unstructured goto to label_1028d104c");
                  }
                }
// label_1028d1048:
                v15 = 0x5 as *mut *const ();
// label_1028d104c:
                v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read8position(&mut v16);
                v37 = SUB168(v6._0_16_,8);
                v33 = SUB168(v6._0_16_,0);
                /* kuna: unstructured goto to label_1028d0e94 */ panic!("kuna: unstructured goto to label_1028d0e94");
              }
              if v2 != 0x2d { // branch-flip
                if v2 != 0x5b {
                  if v2 != 0x66 {
                    /* kuna: unstructured goto to label_1028d08fc */ panic!("kuna: unstructured goto to label_1028d08fc");
                  }
                  v67 = v36 - 4;
                  v1 = v67;
                  if v67 <= v40 {
                    v1 = v40;
                  }
                  if v67 < v40 {
                    v67 = v36 - 3;
                    if v38[v36 - 4] != 0x61 {
                      /* kuna: unstructured goto to label_1028d1080 */ panic!("kuna: unstructured goto to label_1028d1080");
                    }
                    if v67 != v1 {
                      v67 = v36 - 2;
                      if v38[v36 - 3] != 0x6c {
                        /* kuna: unstructured goto to label_1028d1080 */ panic!("kuna: unstructured goto to label_1028d1080");
                      }
                      if v67 != v1 {
                        v67 = v36 - 1;
                        if v38[v36 - 2] != 0x73 {
                          /* kuna: unstructured goto to label_1028d1080 */ panic!("kuna: unstructured goto to label_1028d1080");
                        }
                        if v67 != v1 {
                          v3 = v38[v36 - 1] as u8;
                          v67 = v36;
                          /* kuna: unstructured goto to label_1028d0874 */ panic!("kuna: unstructured goto to label_1028d0874");
                        }
                      }
                    }
                  }
                  /* kuna: unstructured goto to label_1028d1048 */ panic!("kuna: unstructured goto to label_1028d1048");
                }
// label_1028d07c4:
                __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VechE14extend_trustedINtNtCs8Mbv00yxnRz_4core6option8IntoIterhEECs8IpwkmZUuEM_11thread_view(&mut v18,v46,v43);
                v30 = 0;
                v67 += 1;
                v43 = v35;
              }
              else {
                v67 = v36 - 4;
// label_1028d0908:
                v35 = __RNvMs3_NtCsiplOEWqr4uH_10serde_json2deINtB5_12DeserializerNtNtB7_4read7StrReadE14ignore_integerCs8IpwkmZUuEM_11thread_view(&mut v18) as *mut *const ();
// label_1028d0910:
                if v35 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_1028d0eb4 */ panic!("kuna: unstructured goto to label_1028d0eb4");
                }
// label_1028d0914:
                if v46 == 0 {
                  if v65 == 0 {
                    /* kuna: unstructured goto to label_1028d0bf4 */ panic!("kuna: unstructured goto to label_1028d0bf4");
                  }
                  v65 -= 1;
                  v43 = (*((v64 + v65) as *mut u8) as u64) as *mut *const ();
                }
                v30 = 1;
              }
              if v67 < v66 {
                v36 = v67;
                v32 = v65;
                loop {
                  v2 = v16[v36] as u8;
                  v42 = v43 as u32;
                  if 0x2d > v2 {
                    if 1 << (v2 as u64 & 0x3f) & 0x100002600 != 0 {
                      v36 += 1;
                      v67 = v36;
                      if v66 == v36 {
                        break;
                      }
                      continue;
                    }
                    if v2 == 0x2c {
                      if v30 {
                        v36 += 1;
                        v67 = v36;
                      }
                      /* kuna: unstructured goto to label_1028d09e4 */ panic!("kuna: unstructured goto to label_1028d09e4");
                    }
                  }
                  if v2 != 0x5d { // branch-flip
                    if (v2 != 0x7d || (v42 & 0xff != 0x7b)) {
                      /* kuna: unstructured goto to label_1028d09d0 */ panic!("kuna: unstructured goto to label_1028d09d0");
                    }
                  }
                  else if v42 & 0xff != 0x5b {
                    /* kuna: unstructured goto to label_1028d09d0 */ panic!("kuna: unstructured goto to label_1028d09d0");
                  }
                  v36 += 1;
                  v67 = v36;
                  if v32 == 0 {
                    /* kuna: unstructured goto to label_1028d0bf4 */ panic!("kuna: unstructured goto to label_1028d0bf4");
                  }
                  v32 -= 1;
                  v43 = (*((v64 + v32) as *mut u8) as u64) as *mut *const ();
                  v30 = 1;
                  v65 = v32;
                  if v66 <= v36 {
                    break;
                  }
                }
              }
              v42 = v43 as u32 & 0xff;
              if v42 != 0x5b { // branch-flip
                if v42 != 0x7b {
                  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x107e4c600,0x28,0x109649670);
                  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x107e4c600,0x28,0x109649688); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                v15 = 0x3 as *mut *const ();
              }
              else {
                v15 = 0x2 as *mut *const ();
              }
              v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
              v35 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8)) as *mut *const ();
              /* kuna: unstructured goto to label_1028d0da4 */ panic!("kuna: unstructured goto to label_1028d0da4");
            }
// label_1028d0e00:
            v15 = 0x5 as *mut *const ();
            /* kuna: unstructured goto to label_1028d0e84 */ panic!("kuna: unstructured goto to label_1028d0e84");
          }
// label_1028d0e80:
          v15 = 0x3 as *mut *const ();
          /* kuna: unstructured goto to label_1028d0e84 */ panic!("kuna: unstructured goto to label_1028d0e84");
        }
        if v41 != 0xffffffffffffffff as *mut *const () {
          v39 = 0x107e4c6bd as *mut u8;
          v23 = 0x5 as *mut *const ();
// label_1028d1a70:
          v101 = ((v39 as u64) >> 8) as [u8; 7];
          v19 = SUB81(v39,0);
          v33 = 0x10939cd87;
          /* kuna: unstructured goto to label_1028d188c */ panic!("kuna: unstructured goto to label_1028d188c");
        }
        v36 = v67;
        if v66 <= v67 { // branch-flip
// label_1028d17c4:
          v15 = 0x3 as *mut *const ();
// label_1028d17c8:
          v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
          v35 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8)) as *mut *const ();
        }
        else {
          loop {
            v2 = v16[v36] as u8;
            if 0x3a < v2 {
              /* kuna: unstructured goto to label_1028d1a5c */ panic!("kuna: unstructured goto to label_1028d1a5c");
            }
            if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
              break;
            }
            v67 = v36 + 1;
            v36 = v67;
            if v66 == v67 {
              /* kuna: unstructured goto to label_1028d17c4 */ panic!("kuna: unstructured goto to label_1028d17c4");
            }
          }
          if v2 != 0x3a {
// label_1028d1a5c:
            v15 = 0x6 as *mut *const ();
            /* kuna: unstructured goto to label_1028d17c8 */ panic!("kuna: unstructured goto to label_1028d17c8");
          }
          v67 = v36 + 1;
          __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_stringNtNtB1j_5impls13StringVisitorECs8IpwkmZUuEM_11thread_view(&mut v19,&mut v18);
          v41 = CONCAT71(v101,v19) as *mut *const ();
          v35 = v23;
          if v41 != 0xffffffffffffffff as *mut *const () {
            v53 = v102;
            a1 = v23;
            /* kuna: unstructured goto to label_1028d0bf4 */ panic!("kuna: unstructured goto to label_1028d0bf4");
          }
        }
        v41 = 0xffffffffffffffff as *mut *const ();
      }
      else {
        if *(v88 as *mut i32) == 0x6d6d7573 && *(&mut v88[3] as *mut i32) == 0x7972616d {
          if v56._0_8_ as *mut *const () != 0xffffffffffffffff as *mut *const () {
            v101 = 0x107e4c6;
            v19 = 0xc2;
            v23 = 0x7 as *mut *const ();
            v15 = &mut v19 as *mut *const ();
            v88 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
            v35 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECs8IpwkmZUuEM_11thread_view(0x10939cd87,&mut v15) as *mut *const ();
            /* kuna: unstructured goto to label_1028d1a4c */ panic!("kuna: unstructured goto to label_1028d1a4c");
          }
          v36 = v67;
          if v66 <= v67 { // branch-flip
// label_1028d1808:
            v15 = 0x3 as *mut *const ();
// label_1028d180c:
            v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
            v35 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8)) as *mut *const ();
          }
          else {
            loop {
              v2 = v16[v36] as u8;
              if 0x3a < v2 {
                /* kuna: unstructured goto to label_1028d1a54 */ panic!("kuna: unstructured goto to label_1028d1a54");
              }
              if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
                break;
              }
              v67 = v36 + 1;
              v36 = v67;
              if v66 == v67 {
                /* kuna: unstructured goto to label_1028d1808 */ panic!("kuna: unstructured goto to label_1028d1808");
              }
            }
            if v2 != 0x3a {
// label_1028d1a54:
              v15 = 0x6 as *mut *const ();
              /* kuna: unstructured goto to label_1028d180c */ panic!("kuna: unstructured goto to label_1028d180c");
            }
            v67 = v36 + 1;
            __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_stringNtNtB1j_5impls13StringVisitorECs8IpwkmZUuEM_11thread_view(&mut v19,&mut v18);
            v56._0_8_ = CONCAT71(v101,v19);
            v35 = v23;
            if CONCAT71(v101,v19) != -1 {
              v52 = v102;
              v54 = v23;
              /* kuna: unstructured goto to label_1028d0bf4 */ panic!("kuna: unstructured goto to label_1028d0bf4");
            }
          }
          v34 = 0xffffffffffffffff as *mut *const ();
// label_1028d0da4:
// label_1028d1a4c:
          v30 = 1;
          v31 = 1;
          v45 = 0;
          v44 = 0;
          v32 = v9._0_8_;
          v10 = 1;
          v11 = 1;
          /* kuna: unstructured goto to label_1028d1a4c */ panic!("kuna: unstructured goto to label_1028d1a4c");
        }
        if *(v88 as *mut i32) != 0x65746e69 || *(&mut v88[3] as *mut i32) != 0x73746e65 {
          /* kuna: unstructured goto to label_1028d0644 */ panic!("kuna: unstructured goto to label_1028d0644");
        }
        if v55 != -1 {
          v39 = 0x107e4c6c9 as *mut u8;
          v23 = 0x7 as *mut *const ();
          /* kuna: unstructured goto to label_1028d1a70 */ panic!("kuna: unstructured goto to label_1028d1a70");
        }
        v36 = v67;
        if v66 <= v67 {
          /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
        }
        loop {
          v2 = v16[v36] as u8;
          if 0x3a < v2 {
            /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
          }
          if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
            break;
          }
          v67 = v36 + 1;
          v36 = v67;
          if v66 == v67 {
            /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
          }
        }
        if v2 != 0x3a {
          /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
        }
        v67 = v36 + 1;
        __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_seqINtNvXsh_NtB1j_5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB1j_11Deserialize11deserialize10VecVisitorNtNtB2J_6string6StringEECs8IpwkmZUuEM_11thread_view(&mut v19,&mut v18);
        v55 = CONCAT71(v101,v19);
        v35 = v23;
        if v55 != -1 {
          v9._8_8_ = v23 as u64;
          v9._0_8_ = v55;
          v100 = v102;
          /* kuna: unstructured goto to label_1028d0bf4 */ panic!("kuna: unstructured goto to label_1028d0bf4");
        }
      }
      /* kuna: unstructured goto to label_1028d0eb4 */ panic!("kuna: unstructured goto to label_1028d0eb4");
    }
    if *(v88 as *mut i64) != 0x7364726f7779656b {
      /* kuna: unstructured goto to label_1028d0644 */ panic!("kuna: unstructured goto to label_1028d0644");
    }
    if v51 != 0xffffffffffffffff as *mut *const () {
      v39 = _keywordsquestionfinishedagent_idsequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_;
      v23 = 0x8 as *mut *const ();
      /* kuna: unstructured goto to label_1028d1a70 */ panic!("kuna: unstructured goto to label_1028d1a70");
    }
    v36 = v67;
    if v66 <= v67 {
      /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
    }
    loop {
      v2 = v16[v36] as u8;
      if 0x3a < v2 {
        /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
      }
      if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
        break;
      }
      v67 = v36 + 1;
      v36 = v67;
      if v66 == v67 {
        /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
      }
    }
    if v2 != 0x3a {
      /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
    }
    v67 = v36 + 1;
    __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_seqINtNvXsh_NtB1j_5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB1j_11Deserialize11deserialize10VecVisitorNtNtB2J_6string6StringEECs8IpwkmZUuEM_11thread_view(&mut v19,&mut v18);
    v51 = CONCAT71(v101,v19) as *mut *const ();
    v35 = v23;
    if v51 == 0xffffffffffffffff as *mut *const () {
      /* kuna: unstructured goto to label_1028d0eb4 */ panic!("kuna: unstructured goto to label_1028d0eb4");
    }
    v98 = ((v23 as u64) >> 8) as [u8; 7];
    v97 = SUB81(v23,0);
    v99 = v102;
    v20 = v51;
// label_1028d0bf4:
    v30 = 0;
    v36 = v67;
    v43 = a1;
    v40 = v66;
    if !(v66 > v67) {
      break;
    }
  }
// label_1028d0dc4:
  v15 = 0x3 as *mut *const ();
  v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
  v35 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8)) as *mut *const ();
// label_1028d0eb4:
  loop {
    v10 = 1;
    v31 = 1;
    v45 = 0;
    v44 = 0;
    v11 = 1;
    v30 = 1;
    v12 = a1;
    v32 = v9._0_8_;
    v34 = v56._0_8_ as *mut *const ();
// label_1028d1a4c:
    a1 = v35;
    if v32 != -1 {
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v9);
      v44 = v45;
      v31 = v10;
      v30 = v11;
      if v32 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v32 * 0x18,8);
      }
    }
    v51 = v20;
    v45 = 0;
    if v20 != 0xffffffffffffffff as *mut *const () {
      v45 = v31;
    }
    if (v45 && (__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v20), v51 != core::ptr::null_mut__)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v98,v97),v51 as i64 * 0x18,8);
    }
    v31 = 0;
    if &mut v34[-1] <= (0xfffffffffffffffd as *mut *const ()) {
      v31 = v30;
    }
    if v31 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v34,1);
    }
    if &mut v41[1] <= (0x1 as *mut *const ()) {
      v44 = 1;
    }
    if !v44 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v41,1);
    }
    v41 = 0xffffffffffffffff as *mut *const ();
// label_1028d0f64:
    v71 += 0x1;
    v36 = v67;
    if v67 < v66 {
      loop {
        v2 = v16[v36] as u8;
        if 0x2c < v2 {
// label_1028d1280:
          if v2 == 0x7d {
            v34 = core::ptr::null_mut__;
            v67 = v36 + 1;
            /* kuna: unstructured goto to label_1028d1294 */ panic!("kuna: unstructured goto to label_1028d1294");
          }
          v15 = 0x16 as *mut *const ();
          /* kuna: unstructured goto to label_1028d0fb8 */ panic!("kuna: unstructured goto to label_1028d0fb8");
        }
        if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
          if v2 != 0x2c {
            /* kuna: unstructured goto to label_1028d1280 */ panic!("kuna: unstructured goto to label_1028d1280");
          }
          v15 = 0x15 as *mut *const ();
          /* kuna: unstructured goto to label_1028d0fb8 */ panic!("kuna: unstructured goto to label_1028d0fb8");
        }
        v67 = v36 + 1;
        v36 = v67;
        if !(v66 != v67) {
          break;
        }
      }
    }
    v15 = 0x3 as *mut *const ();
// label_1028d0fb8:
    v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
    v34 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8)) as *mut *const ();
// label_1028d1294:
    v89 = v53;
    v91 = v54;
    v92 = v52;
    v21._0_16_ = v8._0_16_;
    v6._8_8_ = v85;
    v6._0_8_ = v84;
    *(&mut v49[0x48] as *mut [u8; 16]) = v6._0_16_;
    v93 = v87;
    v95 = v86;
    v15 = v41;
    v88 = a1;
    v90 = v51;
    v96 = v34;
    if v41 != 0xffffffffffffffff as *mut *const () { // branch-flip
      if v34 != core::ptr::null_mut__ { // branch-flip
        if v41 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v41,1);
          v51 = v90;
        }
        if v51 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v51,1);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v21);
        if v21._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21._8_8_,v21._0_8_ * 0x18,8);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v22);
        if v22 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v22 as i64 * 0x18,8);
        }
        v41 = 0xffffffffffffffff as *mut *const ();
      }
      else {
        v78 = v8._0_8_;
        v79 = v8._8_8_;
        v80 = v87;
        v81 = v22;
        v82 = v94;
        v83 = v86;
        v7._8_8_ = v52 as u64;
        v7._0_8_ = v54 as u64;
        v76 = v53;
// label_1028d13a8:
        v34 = a1;
        v77 = v51;
        v15 = v41;
        v88 = v34;
      }
    }
    else {
      v47 = v95;
      v41 = v34;
      if v34 != core::ptr::null_mut__ {
        if *(v34 as *mut i64) != 1 { // branch-flip
          if (*(v34 as *mut i64) == 0 && (*(&mut v34[0x10] as *mut i64) != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v34[8] as *mut i64),*(&mut v34[0x10] as *mut i64),1);
          }
        }
        else {
          v36 = *(&mut v34[8] as *mut u64) & 3;
          if (2 <= v36 - 2 && (v36 != 0)) {
            v23 = (*(&mut v34[8] as *mut u64) - 1) as *mut *const ();
            v19 = 3;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v23);
          }
        }
// label_1028d13e8:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x28,8);
        v47 = v95;
        v41 = v96;
      }
// label_1028d13f4:
      v96 = v41;
      v95 = v47;
      v34 = a1;
      v41 = 0xffffffffffffffff as *mut *const ();
    }
// label_1028d13f8:
    if v41 == 0xffffffffffffffff as *mut *const () {
      /* kuna: unstructured goto to label_1028d17b4 */ panic!("kuna: unstructured goto to label_1028d17b4");
    }
    v4._8_8_ = v81 as u64;
    v4._0_8_ = v80 as u64;
    v62 = v78;
    v63 = v79;
    v5._8_8_ = v83 as u64;
    v5._0_8_ = v82 as u64;
    v60._8_8_ = v77 as u64;
    v60._0_8_ = v76 as u64;
    v61._0_16_ = v7._0_16_;
    v73._0_16_ = v7._0_16_;
    v27 = v78;
    v74 = v79;
    v24._8_8_ = v34 as u64;
    v24._0_8_ = v41 as u64;
    v36 = v67;
    v17 = v41;
    v59 = v34;
    v72._0_16_ = v60._0_16_;
    v28._0_16_ = v4._0_16_;
    v75._0_16_ = v5._0_16_;
    if v67 < v66 {
      loop {
        if 0x21 <= (v16[v36] as u8) || 1 << ((v16[v36] as u8) as u64 & 0x3f) & 0x100002600 == 0 {
          v15 = 0x16 as *mut *const ();
          v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
          v59 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8)) as u64;
          v17 = 0xffffffffffffffff as *mut *const ();
          if v24._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24._8_8_,v24._0_8_,1);
          }
          if v72._8_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73._0_8_,v72._8_8_,1);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v27);
          if v27 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v27 * 0x18,8);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v28[8]);
          if v28._8_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75._0_8_,v28._8_8_ * 0x18,8);
          }
          /* kuna: unstructured goto to label_1028d03d8 */ panic!("kuna: unstructured goto to label_1028d03d8");
        }
        v67 = v36 + 1;
        v36 = v67;
        if !(v66 != v67) {
          break;
        }
      }
    }
    if v18 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v18,1);
    }
    v38 = v59;
    v51 = v17;
    v33 = v60._8_8_;
    v37 = v61._0_8_;
    v14 = v61._8_8_;
    v25 = v62;
    v57 = v63;
    v26._0_16_ = v4._0_16_;
    v58._0_16_ = v5._0_16_;
    v6._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(v59,v60._0_8_);
    v36 = SUB168(v6._0_16_,8);
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(&mut v15,v36,0,1,1);
    a1 = v88;
    if v15 as u64 & 1 != 0 { // branch-flip
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v88,v89);
    }
    else {
      v41 = v89;
      if v36 != 0 {
        memcpy(v89,SUB168(v6._0_16_,0),v36);
      }
      if v51 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v51,1);
      }
      v6._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(v37,v14);
      v40 = SUB168(v6._0_16_,8);
      v49 = SUB168(v6._0_16_,0);
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(&mut v15,v40,0,1,1);
      v51 = v88;
      v38 = v88;
      if v15 as u64 & 1 == 0 {
        v38 = v89;
        if v40 != 0 {
          memcpy(v89,v49,v40);
        }
        if v33 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v33,1);
        }
        v13 = dat_109647b38;
        v6._0_16_ = dat_109647b28;
        v24._0_16_ = dat_109647b28;
        v72._0_16_ = dat_109647b38;
        v90 = (v57 + v26._0_8_ * 0x18) as i64;
        v15 = v57 as *mut *const ();
        v88 = v57 as *mut *const ();
        v89 = v25 as *mut *const ();
        v92 = 0x14 as *mut *const ();
        v91 = v24 as *mut *const ();
        __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters4take4TakeINtNtB1b_6filter6FilterIB1X_INtNtB1b_3map3MapINtNtB4_9into_iter8IntoIterNtNtB6_6string6StringENCNvNtCs8IpwkmZUuEM_11thread_view7summary18normalized_phrases0ENCB3u_s_0ENCB3u_s0_0EEB36_EB3y_(&mut v25,&mut v15);
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringuEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v24);
        v24._0_16_ = v6._0_16_;
        v72._0_16_ = v13;
        v90 = (v58._0_8_ + v58._8_8_ * 0x18) as i64;
        v15 = v58._0_8_ as *mut *const ();
        v88 = v58._0_8_ as *mut *const ();
        v89 = v26._8_8_ as *mut *const ();
        v92 = 0x6 as *mut *const ();
        v91 = v24 as *mut *const ();
        __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters4take4TakeINtNtB1b_6filter6FilterIB1X_INtNtB1b_3map3MapINtNtB4_9into_iter8IntoIterNtNtB6_6string6StringENCNvNtCs8IpwkmZUuEM_11thread_view7summary18normalized_phrases0ENCB3u_s_0ENCB3u_s0_0EEB36_EB3y_(&mut v26[8],&mut v15);
        v32 = __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringuEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v24);
        if (((v36 != 0 && (v40 != 0)) && (v26._0_8_ != 0)) && (v58._8_8_ != 0)) {
          a0[4] = v38 as u64;
          a0[5] = v40;
          a0[6] = v25;
          a0[7] = v57;
          a0[8] = v26._0_8_;
          a0[9] = v26._8_8_;
          a0[10] = v58._0_8_;
          a0[0xb] = v58._8_8_;
          *a0 = a1 as u64;
          a0[1] = v41 as u64;
          a0[2] = v36;
          a0[3] = v51 as u64;
          return v32;
        }
        *a0 = 0xffffffffffffffff;
        if a1 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,a1,1);
        }
        if v51 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v51,1);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v25);
        if v25 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v25 * 0x18,8);
        }
        v32 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v26[8]);
        if v26._8_8_ != 0 {
          v32 = v26._8_8_ * 0x18;
          return __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58._0_8_,v32,8);
        }
        return v32;
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v38,v89);
// label_1028d1794:
    v15 = 0x6 as *mut *const ();
// label_1028d0e84:
    v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
    v37 = SUB168(v6._0_16_,8);
    v33 = SUB168(v6._0_16_,0);
// label_1028d0e94:
    v35 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,v33,v37) as *mut *const ();
  }
// label_1028d09d0:
  if v30 {
    if v42 & 0xff == 0x5b {
      v15 = 0x7 as *mut *const ();
      /* kuna: unstructured goto to label_1028d0e84 */ panic!("kuna: unstructured goto to label_1028d0e84");
    }
    if v42 & 0xff != 0x7b {
      __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x107e4c600,0x28,0x109649688);
    }
    /* kuna: unstructured goto to label_1028d1858 */ panic!("kuna: unstructured goto to label_1028d1858");
  }
// label_1028d09e4:
  if v42 & 0xff == 0x7b {
    if v66 <= v36 {
      /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
    }
    loop {
      v2 = v16[v36] as u8;
      if 0x22 < v2 {
        /* kuna: unstructured goto to label_1028d19c4 */ panic!("kuna: unstructured goto to label_1028d19c4");
      }
      if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
        break;
      }
      v36 += 1;
      v67 = v36;
      if v66 == v36 {
        /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
      }
    }
    if v2 != 0x22 {
      /* kuna: unstructured goto to label_1028d19c4 */ panic!("kuna: unstructured goto to label_1028d19c4");
    }
    v67 = v36 + 1;
    v35 = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read10ignore_str(&mut v16) as *mut *const ();
    if v35 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1028d0eb4 */ panic!("kuna: unstructured goto to label_1028d0eb4");
    }
    v36 = v67;
    if v66 <= v67 {
      /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
    }
    loop {
      v2 = v16[v36] as u8;
      if 0x3a < v2 {
        /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
      }
      if 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
        break;
      }
      v67 = v36 + 1;
      v36 = v67;
      if v66 == v67 {
        /* kuna: unstructured goto to label_1028d0e80 */ panic!("kuna: unstructured goto to label_1028d0e80");
      }
    }
    if v2 != 0x3a {
      /* kuna: unstructured goto to label_1028d1794 */ panic!("kuna: unstructured goto to label_1028d1794");
    }
    v36 += 1;
    v67 = v36;
  }
  v46 = 1;
  v38 = v16;
  v40 = v66;
  if v66 <= v36 {
    /* kuna: unstructured goto to label_1028d0e00 */ panic!("kuna: unstructured goto to label_1028d0e00");
  }
  /* kuna: unstructured goto to label_1028d06c0 */ panic!("kuna: unstructured goto to label_1028d06c0");
// label_1028d17b4:
  v59 = __RINvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5Error12fix_positionNCNvMs3_NtB8_2deINtB1b_12DeserializerNtNtB8_4read7StrReadE12fix_position0ECs8IpwkmZUuEM_11thread_view(v34,&mut v18) as u64;
  /* kuna: unstructured goto to label_1028d03d0 */ panic!("kuna: unstructured goto to label_1028d03d0");
  loop {
    v36 += 1;
    v67 = v36;
    if v66 == v36 {
      break;
    }
// label_1028d037c:
    v2 = v38[v36] as u8;
    if 0x21 <= v2 || 1 << (v2 as u64 & 0x3f) & 0x100002600 == 0 {
      if v2 == 0x5b {
        v71 = 0x7f;
        v67 = v36 + 1;
        v20 = &mut v18 as *mut *const ();
        v97 = 1;
        __RINvNvXs7_NtCsiplOEWqr4uH_10serde_json2deINtB8_9SeqAccesspENtNtCslyhr8wrNgdB_10serde_core2de9SeqAccess17next_element_seed16has_next_elementNtNtBa_4read7StrReadECs8IpwkmZUuEM_11thread_view(&mut v15,&mut v20);
        if v15._0_1_ != 1 { // branch-flip
          if v15._1_1_ == 0x1 {
            __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_stringNtNtB1j_5impls13StringVisitorECs8IpwkmZUuEM_11thread_view(&mut v15,v20);
            a1 = v88;
            v41 = v15;
            if v15 != 0xffffffffffffffff as *mut *const () {
              v48 = v89;
              __RINvNvXs7_NtCsiplOEWqr4uH_10serde_json2deINtB8_9SeqAccesspENtNtCslyhr8wrNgdB_10serde_core2de9SeqAccess17next_element_seed16has_next_elementNtNtBa_4read7StrReadECs8IpwkmZUuEM_11thread_view(&mut v15,&mut v20);
              if v15._0_1_ != 1 { // branch-flip
                if v15._1_1_ != 0x1 { // branch-flip
                  v34 = __RNvYNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error14invalid_lengthCs8IpwkmZUuEM_11thread_view(1,0x109647a98,0x109647aa8) as *mut *const ();
                }
                else {
                  __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_stringNtNtB1j_5impls13StringVisitorECs8IpwkmZUuEM_11thread_view(&mut v15,v20);
                  v38 = v88;
                  v51 = v15;
                  v34 = v88;
                  if v15 != 0xffffffffffffffff as *mut *const () {
                    v49 = v89;
                    __RINvNvXs7_NtCsiplOEWqr4uH_10serde_json2deINtB8_9SeqAccesspENtNtCslyhr8wrNgdB_10serde_core2de9SeqAccess17next_element_seed16has_next_elementNtNtBa_4read7StrReadECs8IpwkmZUuEM_11thread_view(&mut v15,&mut v20);
                    if v15._0_1_ != 1 { // branch-flip
                      if v15._1_1_ != 0x1 { // branch-flip
                        v34 = __RNvYNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error14invalid_lengthCs8IpwkmZUuEM_11thread_view(2,0x109647a98,0x109647aa8) as *mut *const ();
                      }
                      else {
                        __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_seqINtNvXsh_NtB1j_5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB1j_11Deserialize11deserialize10VecVisitorNtNtB2J_6string6StringEECs8IpwkmZUuEM_11thread_view(&mut v15,v20);
                        v34 = v88;
                        v12 = v15;
                        if v15 != 0xffffffffffffffff as *mut *const () {
                          v56._0_8_ = v15 as u64;
                          v101 = ((v15 as u64) >> 8) as [u8; 7];
                          v19 = SUB81(v15,0);
                          v23 = v88;
                          v102 = v89;
                          __RINvNvXs7_NtCsiplOEWqr4uH_10serde_json2deINtB8_9SeqAccesspENtNtCslyhr8wrNgdB_10serde_core2de9SeqAccess17next_element_seed16has_next_elementNtNtBa_4read7StrReadECs8IpwkmZUuEM_11thread_view(&mut v15,&mut v20);
                          if v15._0_1_ != 1 { // branch-flip
                            if v15._1_1_ != 0x1 { // branch-flip
                              v43 = __RNvYNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error14invalid_lengthCs8IpwkmZUuEM_11thread_view(3,0x109647a98,0x109647aa8) as *mut *const ();
                            }
                            else {
                              __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read7StrReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_seqINtNvXsh_NtB1j_5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB1j_11Deserialize11deserialize10VecVisitorNtNtB2J_6string6StringEECs8IpwkmZUuEM_11thread_view(&mut v15,v20);
                              v43 = v88;
                              v50 = v15;
                              if v15 != 0xffffffffffffffff as *mut *const () {
                                v9._1_7_ = v101;
                                v9[0] = v19;
                                v9._8_8_ = v23 as u64;
                                v100 = v102;
                                v47 = v89;
                                /* kuna: unstructured goto to label_1028d1104 */ panic!("kuna: unstructured goto to label_1028d1104");
                              }
                            }
                          }
                          else {
                            v43 = v88;
                          }
                          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v19);
                          if v12 != core::ptr::null_mut__ {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v12 as i64 * 0x18,8);
                          }
                          v34 = v43;
                        }
                      }
                    }
                    else {
                      v34 = v88;
                    }
                    if v51 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v51,1);
                    }
                    v47 = v34;
                  }
                }
              }
              else {
                v34 = v88;
              }
              if v41 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v41,1);
              }
              v41 = 0xffffffffffffffff as *mut *const ();
              a1 = v34;
              v38 = v34;
            }
            /* kuna: unstructured goto to label_1028d1104 */ panic!("kuna: unstructured goto to label_1028d1104");
          }
          a1 = __RNvYNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error14invalid_lengthCs8IpwkmZUuEM_11thread_view(0,0x109647a98,0x109647aa8) as *mut *const ();
        }
        else {
          a1 = v88;
        }
        v41 = 0xffffffffffffffff as *mut *const ();
// label_1028d1104:
        v71 += 0x1;
        v34 = __RNvMs3_NtCsiplOEWqr4uH_10serde_json2deINtB5_12DeserializerNtNtB7_4read7StrReadE7end_seqCs8IpwkmZUuEM_11thread_view(&mut v18) as *mut *const ();
        v21._0_16_ = v9._0_16_;
        v6._0_16_ = v21._0_16_;
        v93 = v100;
        v96 = v34;
        v15 = v41;
        v88 = a1;
        v89 = v48;
        v90 = v51;
        v91 = v38;
        v92 = v49;
        v22 = v50;
        v94 = v43;
        v95 = v47;
        if v41 == 0xffffffffffffffff as *mut *const () {
          v41 = v34;
          if v34 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1028d13f4 */ panic!("kuna: unstructured goto to label_1028d13f4");
          }
          if *(v34 as *mut i64) != 1 { // branch-flip
            if *(v34 as *mut i64) != 0 {
              /* kuna: unstructured goto to label_1028d13e8 */ panic!("kuna: unstructured goto to label_1028d13e8");
            }
            if *(&mut v34[0x10] as *mut i64) == 0 {
              /* kuna: unstructured goto to label_1028d13e8 */ panic!("kuna: unstructured goto to label_1028d13e8");
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v34[8] as *mut i64),*(&mut v34[0x10] as *mut i64),1);
          }
          else {
            v36 = *(&mut v34[8] as *mut u64) & 3;
            if v36 - 2 <= 1 {
              /* kuna: unstructured goto to label_1028d13e8 */ panic!("kuna: unstructured goto to label_1028d13e8");
            }
            if v36 == 0 {
              /* kuna: unstructured goto to label_1028d13e8 */ panic!("kuna: unstructured goto to label_1028d13e8");
            }
            v23 = (*(&mut v34[8] as *mut u64) - 1) as *mut *const ();
            v19 = 3;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v23);
          }
          /* kuna: unstructured goto to label_1028d13e8 */ panic!("kuna: unstructured goto to label_1028d13e8");
        }
        if v34 != core::ptr::null_mut__ {
          if v41 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v41,1);
            v51 = v90;
          }
          if v51 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v51,1);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v21);
          if v21._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21._8_8_,v21._0_8_ * 0x18,8);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v22);
          if v22 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v22 as i64 * 0x18,8);
          }
          v41 = 0xffffffffffffffff as *mut *const ();
          /* kuna: unstructured goto to label_1028d13f8 */ panic!("kuna: unstructured goto to label_1028d13f8");
        }
        v21._0_8_ = SUB168(v9._0_16_,0);
        v21._8_8_ = SUB168(v9._0_16_,8);
        v78 = v21._0_8_;
        v79 = v21._8_8_;
        v80 = v100;
        v7._8_8_ = v49 as u64;
        v7._0_8_ = v38 as u64;
        v76 = v48;
        v81 = v50;
        v82 = v43;
        v83 = v47;
        v21._0_16_ = v6._0_16_;
        /* kuna: unstructured goto to label_1028d13a8 */ panic!("kuna: unstructured goto to label_1028d13a8");
      }
      if v2 != 0x7b {
        v34 = __RNvMs3_NtCsiplOEWqr4uH_10serde_json2deINtB5_12DeserializerNtNtB7_4read7StrReadE17peek_invalid_typeCs8IpwkmZUuEM_11thread_view(&mut v18,v29,0x109647b08) as *mut *const ();
        /* kuna: unstructured goto to label_1028d17b4 */ panic!("kuna: unstructured goto to label_1028d17b4");
      }
      v71 = 0x7f;
      v67 = v36 + 1;
      v41 = 0xffffffffffffffff as *mut *const ();
      v20 = 0xffffffffffffffff as *mut *const ();
      v9._0_8_ = 0xffffffffffffffff;
      if v66 > v67 {
        v55 = -1;
        v51 = 0xffffffffffffffff as *mut *const ();
        v56._0_8_ = 0xffffffffffffffff;
        v30 = 1;
        v36 = v67;
        v40 = v66;
        /* kuna: unstructured goto to label_1028d0454 */ panic!("kuna: unstructured goto to label_1028d0454");
      }
      v56._0_8_ = 0xffffffffffffffff;
      a1 = v43;
      /* kuna: unstructured goto to label_1028d0dc4 */ panic!("kuna: unstructured goto to label_1028d0dc4");
    }
  }
// label_1028d03a4:
  v15 = 0x5 as *mut *const ();
  v6._0_16_ = __RNvXs8_NtCsiplOEWqr4uH_10serde_json4readNtB5_7StrReadNtB5_4Read13peek_position(&mut v16);
  v59 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v15,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8)) as u64;
// label_1028d03d0:
  v17 = 0xffffffffffffffff as *mut *const ();
// label_1028d03d8:
  if v18 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v18,1);
  }
  v32 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCs8IpwkmZUuEM_11thread_view7summary28GeneratedThreadSearchSummaryNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEEB11_(&mut v17);
// label_1028d0308:
  *a0 = 0xffffffffffffffff;
  return v32;
}
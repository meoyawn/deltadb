// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100018df0; symbol: delta::render_worktree_result

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta22render_worktree_result(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64) // return-dupe x6
{
  let mut v1: u64; // x22 | x28
  let mut v2: *mut u64; // stack - 0x140 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x20 | x28 | x8
  let mut v3: [u8; 16]; // q0 | ram 0x10067b886 | ram 0x10067b88a | x1:x0
  let mut v4: [u8; 16]; // stack - 0x198
  let mut v5: [u8; 16]; // stack - 0xe6 | stack - 0xe8 | w22
  let mut v6: [u8; 16]; // stack - 0xe6 | stack - 0xe8 | w22
  let mut v7: i64; // q1 | stack - 0x210 | stack - 0xc8 | x0
  let mut v8: *mut i64; // stack - 0x148 | stack - 0x1a0 | stack - 0x258 | x10 | x21 | x8 | x9
  let mut v9: [u8; 8]; // q0 | q1 | stack - 0x100 | stack - 0x1b0 | w8 | x1 | x8
  let mut v10: *mut i64; // d0 | stack - 0x248 | x1 | x10 | x21 | x8 | x9
  let mut v11: *mut i64; // d0 | stack - 0x148 | stack - 0x200 | x1 | x11 | x22 | x23 | x8 | x9
  let mut v12: [u8; 16]; // d0 | q0 | q1 | ram 0x10067e8a0 | ram 0x10067e8b0 | stack - 0x100 | stack - 0x198 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1f8 | stack - 0x200 | stack - 0xf0 | x0 | x1 | x21 | x8
  let mut v13: i64; // d0 | stack - 0x160
  let mut v14: *mut i64; // stack - 0x110 | x1 | x10 | x20 | x8
  let mut v15: *mut i64; // stack - 0x88 | x25 | x8
  let mut v16: [u8; 17]; // stack - 0x71
  let mut v17: *mut i64; // stack - 0x130 | x14
  let mut v18: u64; // stack - 0x120 | x12
  let mut v19: bool; // tmpzr | zr
  let mut v20: *mut i64; // stack - 0x138 | stack - 0x148 | stack - 0x1a0 | stack - 0x200 | stack - 0x248 | stack - 0x258 | stack - 0x268 | x0 | x1 | x21 | x22 | x23 | x24 | x25 | x26 | x9
  let mut v21: *mut u64; // stack - 0x140 | stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x0 | x19 | x20 | x26 | x28 | x8
  let mut v22: u64; // stack - 0x100 | stack - 0x80 | x0 | x19 | x23 | x24
  let mut v23: *mut (); // stack - 0x1a0 | x0 | x20 | x22
  let mut v24: *mut struct_0; // x0 | x21
  let mut v25: *mut u32; // stack - 0x1a0 | x0
  let mut v26: i64; // stack - 0x1a0 | stack - 0x1a8 | stack - 0x240 | stack - 0xf8 | x0 | x1 | x10 | x19 | x21 | x23 | x24
  let mut v27: *mut struct_1; // x0 | x20
  let mut v28: u64; // x0 | x10
  let mut v29: *mut i64; // stack - 0x138 | stack - 0x88 | x0 | x23 | x25
  let mut v30: i64; // x1
  let mut v31: u64; // stack - 0x198 | stack - 0x1a8 | stack - 0xf0 | x0 | x1 | x11 | x13 | x14 | x16 | x17 | x19 | x2 | x21 | x22 | x8
  let mut v32: i64; // stack - 0x260 | x8 | x9
  let mut v33: i64; // x22 | x8
  let mut v34: *mut [u8; 16]; // x8
  let mut v35: *mut u64; // x12 | x9
  let mut v36: *mut u64; // x9
  let mut v37: u64; // x1 | x11 | x13 | x14 | x16 | x8
  let mut v38: u64; // x11
  let mut v39: u64; // x13 | x14 | x16 | x17 | x8
  let mut v40: u64; // x13 | x14 | x16 | x2 | x8
  let mut v41: u64; // x15
  let mut v42: u64; // x19
  let mut v43: i64; // x20
  let mut v44: *mut u64; // stack - 0x140 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x20 | x28 | x8
  let mut v45: u16; // stack - 0xe8 | w22
  let mut v46: *mut (); // x22 | x23
  let mut v47: u64; // x23
  let mut v48: u64; // x26
  let mut v49: *mut u64; // stack - 0x198 | x26 | x28
  let mut v50: u64; // x27
  let mut v51: u64; // stack - 0x258 | x8 | x9
  let mut v52: u64; // stack - 0x250 | x10 | x9
  let mut v53: i64; // q0 | stack - 0x240 | x0 | x9
  let mut v54: i64; // stack - 0x238 | x8
  let mut v55: u64; // stack - 0x230
  let mut v56: u64; // d0 | stack - 0x228
  let mut v57: [u8; 16]; // d1 | q0 | q1 | ram 0x10075d3e8 | stack - 0x220
  let mut v58: i64; // stack - 0x208 | x1 | x8
  let mut v59: *mut *const (); // q0 | stack - 0x1f8 | x10 | x9
  let mut v60: *mut i64; // stack - 0x138 | stack - 0x1f0 | x8
  let mut v61: *mut *mut i64; // q1 | stack - 0x1e8 | stack - 0xe0
  let mut v62: *mut *const (); // stack - 0x1c0 | stack - 0xb8 | x8
  let mut v63: [u8; 16]; // q0 | stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1f0 | stack - 0xf0 | x1 | x21 | x8 | x9
  let mut v64: *mut *mut i64; // d0 | stack - 0x190 | stack - 0xe0
  let mut v65: *mut *const (); // q0 | stack - 0x188 | stack - 0xd8
  let mut v66: *mut *mut i64; // d1 | stack - 0x180 | stack - 0xd0
  let mut v67: *mut u64; // stack - 0x170 | stack - 0xc0 | x8
  let mut v68: i64; // q0 | stack - 0x158
  let mut v69: i64; // stack - 0x150 | stack - 0x1a0 | stack - 0x238 | x1 | x8
  let mut v70: *mut u64; // stack - 0x140 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x0 | x19 | x28 | x8 | x9
  let mut v71: *mut i64; // stack - 0x138 | x10 | x23 | x25 | x8
  let mut v72: u64; // stack - 0x128 | x13
  let mut v73: u64; // stack - 0x118 | x11
  let mut v74: u64; // stack - 0x108 | x9
  let mut v75: i64; // d0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x200 | stack - 0xf8 | x0 | x23 | x8
  let mut v76: [u8; 6]; // stack - 0xe6
  let mut v77: *mut *mut i64; // d0 | q1 | stack - 0xe0 | stack - 0xf0 | x10 | x19 | x23 | x8
  let mut v78: *mut *const (); // q0 | stack - 0xd8
  let mut v79: *mut *mut i64; // d1 | stack - 0xd0 | x8
  let mut v80: u16; // stack - 0xc8
  let mut v81: [u8; 6]; // stack - 0xc6
  let mut v82: *mut u64; // stack - 0xc0 | x8
  let mut v83: *mut *const (); // stack - 0xb8 | x8
  let mut v84: u64; // stack - 0xb0
  let mut v85: u16; // stack - 0xa8
  let mut v86: *mut *mut i64; // stack - 0xa0 | x8
  let mut v87: *mut *const (); // stack - 0x98
  let mut v88: u64; // stack - 0x80 | x24
  let mut v89: [u8; 10]; // d1 | q0 | stack - 0x1a0 | stack - 0x1f0 | stack - 0x1f8 | stack - 0x238 | stack - 0xe8 | stack - 0xf0 | x21 | x8 | x9
  
  v31 = *a1 + 0x8000000000000001 & *a1 >> 0x3f;
  v20 = a0;
  if a2 & 1 == 0 {
    if 3 <= (v31 as i64) {
      if 4 < (v31 as i64) {
        if v31 == 5 {
          v8 = &mut a1[1];
          v20 = a1[0xc] as *mut i64;
          v11 = a1[8] as *mut i64;
          v59 = a1[9] as i64;
          v9._0_8_ = &mut v10 as *mut *mut i64;
          v75 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v89._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v89._0_8_ = &mut v8 as u64;
          v78 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v10 = v20;
          v77 = &mut v11;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c2cb,v9);
          if v20 != core::ptr::null_mut__ {
            v26 = v20 as i64 * 0x50;
            v20 = (a1[0xb] + 0x40) as *mut i64;
            loop {
              v9._0_8_ = &mut v20[-5] as *mut *mut i64;
              v11 = v20[-1] as *mut i64;
              v59 = *v20 as *mut *const ();
              v75 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              v89._8_8_ = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              v89._0_8_ = &mut v11 as u64;
              v31 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c2f7,v9);
              if v31 & 1 != 0 {
                /* kuna: unstructured goto to label_100019e08 */ panic!("kuna: unstructured goto to label_100019e08");
              }
              v20 = &mut v20[10];
              v26 -= 0x50;
              if !(v26 != 0) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_1000194bc */ panic!("kuna: unstructured goto to label_1000194bc");
        }
        v11 = &mut a1[1];
        v12._0_8_ = &mut a1[4] as u64;
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v9._0_8_ = &mut v11 as [u8; 8];
        v89._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v89._0_8_ = v12 as u64;
        v22 = 0x10072c300;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v22,v9); // return-dupe
        return;
      }
      if v31 == 3 {
        v11 = &mut a1[1];
        v12._0_16_ = *(&mut a1[5] as *mut [u8; 16]);
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v9._0_8_ = &mut v11 as [u8; 8];
        v89._8_8_ = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v89._0_8_ = v12 as u64;
        v22 = 0x10072c249;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v22,v9);
        return;
      }
      v15 = &mut a1[10];
      v14 = &mut a1[1];
      if *v15 != -1 { // branch-flip
        v19 = *((a1 as i64 + 0x81) as *mut u8) == b'\0';
        v8 = 0x10067ea20 as *mut i64;
        if v19 {
          v8 = 0x10067eb50 as *mut i64;
        }
        v70 = 0x10 as *mut u64;
        if v19 {
          v70 = 0x8 as *mut u64;
        }
        v10 = a1[5] as *mut i64;
        v53 = a1[6];
        v11 = 0x10067b896 as *mut i64;
        if a1[0xd] != -1 {
          v11 = a1[0xe] as *mut i64;
        }
        v59 = 3 as *mut *const ();
        if a1[0xd] != -1 {
          v59 = a1[0xf] as *mut *const ();
        }
        v9._0_8_ = &mut v8 as *mut *mut i64;
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v89._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v89._0_8_ = &mut v15 as u64;
        v77 = &mut v10;
        v78 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v79 = &mut v11;
        v81 = 0x10008;
        v80 = 0xadcc;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c25c,v9);
        if a1[9] != 0 {
          __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs40CL2fjZNU_5delta(v9,a1[8],a1[9],0x10067b94d,2);
          v59 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v11 = v9 as *mut i64;
          v31 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c299,&mut v11);
          if v31 & 1 != 0 {
            v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
            *a0 = -1;
            a0[1] = v26;
            if v9._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v9._0_8_,1);
            }
            /* kuna: unstructured goto to label_100019e14 */ panic!("kuna: unstructured goto to label_100019e14");
          }
          if v9._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v9._0_8_,1);
          }
        }
      }
      else {
        v10 = 0x10067b984 as *mut i64;
        if *(&mut a1[0x10] as *mut u8) == b'\0' {
          v10 = 0x10067b94f as *mut i64;
        }
        v53 = 0x23;
        if *(&mut a1[0x10] as *mut u8) == b'\0' {
          v53 = 0x35;
        }
        v11 = a1[5] as *mut i64;
        v59 = a1[6] as *mut *const ();
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v9._0_8_ = &mut v10 as [u8; 8];
        v89._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v89._0_8_ = &mut v14 as u64;
        v77 = &mut v11;
        v78 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c2bd,v9);
        if *((a1 as i64 + 0x82) as *mut u8) & 1 != 0 {
          v26 = v63._0_8_;
          if ((v12._0_8_ - v63._0_8_) as u64) < 0x51 {
            /* kuna: unstructured goto to label_10001a3d8 */ panic!("kuna: unstructured goto to label_10001a3d8");
          }
          /* kuna: unstructured goto to label_100019b20 */ panic!("kuna: unstructured goto to label_100019b20");
        }
      }
// label_100019b58:
      *a0 = v12._0_8_;
      a0[1] = v12._8_8_;
      v69 = v63._0_8_;
      /* kuna: unstructured goto to label_10001a2c8 */ panic!("kuna: unstructured goto to label_10001a2c8");
    }
    if v31 == 0 {
      v15 = &mut a1[3];
      v8 = &mut a1[6];
      v10 = &mut a1[9];
      v9._0_8_ = &mut v14 as *mut *mut i64;
      v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v89._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v89._0_8_ = &mut v8 as u64;
      v77 = &mut v15;
      v78 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v79 = &mut v10;
      v81 = 0x10008;
      v80 = 0x418;
      v14 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c1d9,v9);
      if *(&mut a1[0x12] as *mut u8) & 1 != 0 {
        if ((v12._0_8_ - v63._0_8_) as u64) < 0x1c {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(v12,v63._0_8_,0x1c,1,1);
        }
        v21 = (v12._8_8_ + v63._0_8_) as *mut u64;
        *v21 = dat_10067b87a;
        v21[1] = CONCAT44(dat_10067b886,dat_10067b882);
        v3._4_12_ = dat_10067b88a;
        v3._0_4_ = dat_10067b886;
        *((v21 as i64 + 0xc) as *mut [u8; 16]) = v3._0_16_;
        v63._0_8_ += 0x1c;
      }
      if a1[0xe] != 0 {
        v20 = a1[0xd] as *mut i64;
        v26 = a1[0xe] * 0x18;
        loop {
          v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v11 = v20;
          v9._0_8_ = &mut v11 as [u8; 8];
          if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c20b,v9) & 1 != 0 {
            /* kuna: unstructured goto to label_100019e08 */ panic!("kuna: unstructured goto to label_100019e08");
          }
          v20 = &mut v20[3];
          v26 -= 0x18;
          if !(v26 != 0) {
            break;
          }
        }
      }
      if a1[0x11] != 0 {
        v20 = a1[0x10] as *mut i64;
        v26 = a1[0x11] * 0x18;
        loop {
          v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v11 = v20;
          v9._0_8_ = &mut v11 as [u8; 8];
          v31 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c227,v9);
          if v31 & 1 != 0 {
            /* kuna: unstructured goto to label_100019e08 */ panic!("kuna: unstructured goto to label_100019e08");
          }
          v20 = &mut v20[3];
          v26 -= 0x18;
          if !(v26 != 0) {
            break;
          }
        }
      }
// label_1000194bc:
      *a0 = v12._0_8_;
      a0[1] = v12._8_8_;
      a0[2] = v63._0_8_;
      return;
    }
    if v31 == 1 {
      v12._0_8_ = &mut a1[1] as u64;
      v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v9._0_8_ = v12 as [u8; 8];
      v22 = 0x10072bd8a;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v22,v9);
      return;
    }
    v8 = core::ptr::null_mut__;
    v70 = 0x8 as *mut u64;
    v71 = core::ptr::null_mut__;
    if a1[3] != 0 { // branch-flip
      v26 = a1[2];
      v32 = v26 + a1[3] * 0x78;
      loop {
        if *((v26 + 0x60) as *mut i64) != -1 { // branch-flip
          v52 = *((v26 + 0x68) as *mut u64);
          v51 = *((v26 + 0x70) as *mut u64);
          v33 = *((v26 + 0x40) as *mut i64);
          if v33 == 0 {
            /* kuna: unstructured goto to label_100019558 */ panic!("kuna: unstructured goto to label_100019558");
          }
// label_10001952c:
          v43 = *((v26 + 0x38) as *mut i64);
          v33 = v43 + v33 * 0x50;
// label_10001963c:
          loop {
            v42 = *((*((v43 + 0x48) as *mut u8) as u64 * 8 + 0x10067e6b0) as *mut u64);
            v50 = *((*((v43 + 0x48) as *mut u8) as u64 * 8 + 0x10075d848) as *mut u64);
            v22 = *((v26 + 8) as *mut u64);
            v1 = *((v26 + 0x10) as *mut u64);
            v10 = *((v43 + 8) as *mut *mut i64);
            v53 = *((v43 + 0x10) as *mut i64);
            v12._0_16_ = ZEXT816(1) << 0x40;
            v4._8_8_ = 0;
            v4._0_8_ = v63._8_8_;
            v63._0_16_ = v4._0_16_ << 0x40;
            v89._0_8_ = 0x60000020;
            v9._0_8_ = v12 as *mut u8;
            v75 = 0x10075d458 as *mut *const ();
            if __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v10,v9) != 0 {
              v26 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10067d19b as *mut u8,0x37,v16,0x10075d590,0x10075d5f0);
              /* kuna: unstructured goto to label_100019d8c */ panic!("kuna: unstructured goto to label_100019d8c");
            }
            v20 = v71;
            v11 = v12._0_8_ as *mut i64;
            v59 = v12._8_8_ as *mut *const ();
            v60 = v63._0_8_ as *mut i64;
            if *((v43 + 0x30) as *mut i64) != -1 { // branch-flip
              v47 = *((v43 + 0x38) as *mut u64);
              v48 = *((v43 + 0x40) as *mut u64);
            }
            else {
              v47 = 0;
            }
            v9._0_16_ = v12._0_16_;
            v89._0_8_ = v63._0_8_;
            if v71 == v8 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTReNtNtB7_6string6StringBN_BN_INtNtCs8Mbv00yxnRz_4core6option6OptionBN_EEE8grow_oneCs40CL2fjZNU_5delta(&mut v8);
            }
            v43 += 0x50;
            v34 = &mut v70[v20 as i64 * 0xb] as *mut [u8; 16];
            *v34 = v9._0_16_;
            *(v34[1] as *mut u64) = v89._0_8_;
            *((v34[1] as i64 + 8) as *mut u64) = v22;
            *(v34[2] as *mut u64) = v1;
            *((v34[2] as i64 + 8) as *mut u64) = v50;
            *(v34[3] as *mut u64) = v42;
            *((v34[3] as i64 + 8) as *mut u64) = v52;
            *(v34[4] as *mut u64) = v51;
            *((v34[4] as i64 + 8) as *mut u64) = v47;
            *(v34[5] as *mut u64) = v48;
            v71 = (v20 as i64 + 1) as *mut i64;
            if !(v43 != v33) {
              break;
            }
          }
        }
        else {
          v51 = 3;
          v52 = 0x10067b896;
          v33 = *((v26 + 0x40) as *mut i64);
          if v33 != 0 {
            /* kuna: unstructured goto to label_10001952c */ panic!("kuna: unstructured goto to label_10001952c");
          }
// label_100019558:
          v22 = *((v26 + 8) as *mut u64);
          v1 = *((v26 + 0x10) as *mut u64);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut struct_1;
          if v27 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10001a400 */ panic!("kuna: unstructured goto to label_10001a400");
          }
          v29 = v71;
          (*v27).field_0x2 = 0x94;
          (*v27).field_0x0 = 0x80e2;
          if v71 == v8 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTReNtNtB7_6string6StringBN_BN_INtNtCs8Mbv00yxnRz_4core6option6OptionBN_EEE8grow_oneCs40CL2fjZNU_5delta(&mut v8);
          }
          v21 = &mut v70[v29 as i64 * 0xb];
          *v21 = 3;
          v21[1] = v27 as u64;
          v21[2] = 3;
          v21[3] = v22;
          v21[4] = v1;
          v21[5] = 0x10067b899;
          v21[6] = 9;
          v21[7] = v52;
          v21[8] = v51;
          v21[9] = 0;
          v71 = (v29 as i64 + 1) as *mut i64;
          if *((v26 + 0x40) as *mut i64) != 0 {
            v43 = *((v26 + 0x38) as *mut i64);
            v33 = v43 + *((v26 + 0x40) as *mut i64) * 0x50;
            /* kuna: unstructured goto to label_10001963c */ panic!("kuna: unstructured goto to label_10001963c");
          }
        }
        v21 = v70;
        v26 += 0x78;
        if !(v26 != v32) {
          break;
        }
      }
      if v71 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100019a7c */ panic!("kuna: unstructured goto to label_100019a7c");
      }
      a1 = &mut v70[v71 as i64 * 0xb];
      if 0x20 <= (v70[4] as u64) { // branch-flip
        v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v70[3]);
      }
      else {
        v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v70[3],v70[4]);
      }
      v28 = __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterTReNtNtCshxvaOLs88l5_5alloc6string6StringB1o_B1o_INtNtBc_6option6OptionB1o_EEENCNvCs40CL2fjZNU_5delta22render_worktree_result0ENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNvB3q_6max_by4foldjNvYjNtNtBc_3cmp3Ord3cmpE0EB2H_(&mut v21[0xb],a1,v22);
      v21 = v70;
      v31 = v28;
      if v28 <= 10 {
        v31 = 10;
      }
      v45 = v31 as u16;
      v20 = (v28 >> 0x10) as *mut i64;
      if v71 != core::ptr::null_mut__ { // branch-flip
        v44 = &mut v70[v71 as i64 * 0xb];
        if 0x20 <= (v70[2] as u64) { // branch-flip
          v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v70[1]);
        }
        else {
          v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v70[1],v70[2]);
        }
        v29 = __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterTReNtNtCshxvaOLs88l5_5alloc6string6StringB1o_B1o_INtNtBc_6option6OptionB1o_EEENCNvCs40CL2fjZNU_5delta22render_worktree_results_0ENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNvB3s_6max_by4foldjNvYjNtNtBc_3cmp3Ord3cmpE0EB2H_(&mut v21[0xb],v44,v22) as *mut i64;
        a1 = v29;
        if v29 <= (0x9 as *mut i64) {
          a1 = 0x9 as *mut i64;
        }
        if v71 != core::ptr::null_mut__ { // branch-flip
          v31 = v70[6];
          if v71 != 0x1 as *mut i64 {
            v37 = v71 as i64 * 0x58 - 0x58;
            v28 = v37 / 0x58;
            if 0x160 <= v37 { // branch-flip
              v38 = v28 & 0x3fffffffffffffc;
              v35 = &mut v70[0x1c];
              v41 = v28 & 0x3fffffffffffffc;
              v39 = v31;
              v40 = v31;
              v37 = v31;
              loop {
                if v31 <= v35[-0xb] {
                  v31 = v35[-0xb];
                }
                if v37 <= *v35 {
                  v37 = *v35;
                }
                if v40 <= v35[0xb] {
                  v40 = v35[0xb];
                }
                if v39 <= v35[0x16] {
                  v39 = v35[0x16];
                }
                v35 = &mut v35[0x2c];
                v41 -= 4;
                if !(v41 != 0) {
                  break;
                }
              }
              if v31 <= v37 {
                v31 = v37;
              }
              if v31 <= v40 {
                v31 = v40;
              }
              if v31 <= v39 {
                v31 = v39;
              }
              if v28 == v38 {
                /* kuna: unstructured goto to label_10001a0a4 */ panic!("kuna: unstructured goto to label_10001a0a4");
              }
            }
            else {
              v38 = 0;
            }
            v26 = v28 - v38;
            v35 = &mut v70[v38 * 0xb + 0x11];
            loop {
              v36 = &mut v35[0xb];
              if v31 <= *v35 {
                v31 = *v35;
              }
              v26 -= 1;
              v35 = v36;
              if !(v26 != 0) {
                break;
              }
            }
          }
// label_10001a0a4:
          if v31 <= 5 {
            v31 = 5;
          }
        }
        else {
          v31 = 5;
        }
        if ((v20 != core::ptr::null_mut__ || ((v29 as u64) >> 0x10 != 0)) || (v31 >> 0x10 != 0)) {
// label_10001a350:
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10067b92d,0x41,0x10075d4b8);
          /* kuna: unstructured goto to label_10001a368 */ panic!("kuna: unstructured goto to label_10001a368");
        }
      }
      else {
        if v20 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10001a350 */ panic!("kuna: unstructured goto to label_10001a350");
        }
        a1 = 0x9 as *mut i64;
        v31 = 5;
      }
    }
    else {
// label_100019a7c:
      a1 = 0x9 as *mut i64;
      v45 = 10;
      v31 = 5;
    }
    v9._0_8_ = 0x10075d488;
    v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v6._2_6_ = v76;
    v6._0_2_ = v45;
    v6._8_8_ = 0;
    v89._0_16_ = v6._0_16_ << 0x40;
    v77 = 0x10075d498 as *mut *mut i64;
    v78 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v79 = core::ptr::null_mut__;
    v82 = 0x10075d4a8 as *mut u64;
    v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v84 = 0;
    v80 = a1 as i16;
    v85 = v31 as i16;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v10,0x10067b8d7,v9);
    v44 = v70;
    v20 = v8;
    v49 = &mut v70[v71 as i64 * 0xb];
    v12._8_8_ = v70 as u64;
    v12._0_8_ = v70 as u64;
    v63._8_8_ = v49 as u64;
    v63._0_8_ = v8 as i64;
    v21 = v70;
    if v71 != core::ptr::null_mut__ {
      v2 = v70;
      loop {
        v21 = &mut v2[0xb];
        if *v2 as *mut i64 == 0xffffffffffffffff as *mut i64 {
          /* kuna: unstructured goto to label_10001a24c */ panic!("kuna: unstructured goto to label_10001a24c");
        }
        v29 = v2[9] as *mut i64;
        v22 = v2[10];
        v14 = v2[7] as *mut i64;
        v74 = v2[8];
        v18 = v2[5];
        v73 = v2[6];
        v17 = v2[3] as *mut i64;
        v72 = v2[4];
        v60 = SUB168(*(&mut v2[1] as *mut [u8; 16]),8);
        v59 = SUB168(*(&mut v2[1] as *mut [u8; 16]),0);
        v9._0_8_ = &mut v17 as *mut *mut i64;
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v5._2_6_ = v76;
        v5._0_2_ = v45;
        v5._8_8_ = 0;
        v89._0_16_ = v5._0_16_ << 0x40;
        v78 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v79 = core::ptr::null_mut__;
        v82 = &mut v18;
        v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v84 = 0;
        v86 = &mut v14;
        v87 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v11 = *v2 as *mut i64;
        v77 = &mut v11;
        v80 = a1 as i16;
        v85 = v31 as i16;
        v28 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x10075d458,0x10067b905,v9);
        if v28 & 1 != 0 {
// label_10001a2ec:
          v12._8_8_ = v21 as u64;
          v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
          *a0 = -1;
          a0[1] = v26;
          if v11 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v11,1);
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTReNtNtB9_6string6StringBX_BX_INtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEENtNtNtB1v_3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v12);
          if v10 == core::ptr::null_mut__ {
            return;
          }
          v26 = v53;
          v20 = v10;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v20,1); // return-dupe
          return;
        }
        if v29 != core::ptr::null_mut__ {
          v9._0_8_ = &mut v15 as *mut *mut i64;
          v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v15 = v29;
          v88 = v22;
          v28 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v10,0x10075d458,0x10072c242,v9);
          if v28 & 1 != 0 {
            /* kuna: unstructured goto to label_10001a2ec */ panic!("kuna: unstructured goto to label_10001a2ec");
          }
        }
        if v11 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v11,1);
        }
        v2 = v21;
        if !(v21 != v49) {
          break;
        }
      }
      v21 = v49;
// label_10001a24c:
      v12._8_8_ = v21 as u64;
    }
    if v49 as i64 - v21 as i64 != 0 {
      v31 = (v49 as i64 - v21 as i64) as u64 / 0x58;
      v21 = &mut v21[1];
      loop {
        if v21[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v21,v21[-1],1);
        }
        v21 = &mut v21[0xb];
        v31 -= 1;
        if !(v31 != 0) {
          break;
        }
      }
    }
    if v20 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v20 as i64 * 0x58,8);
    }
    *a0 = v10 as i64;
    a0[1] = v53;
    v69 = v54;
// label_10001a2c8:
    a0[2] = v69;
    return;
  }
  if v31 != 5 { // branch-flip
    if v31 != 6 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
      if v26 != 0 {
        v9._0_8_ = 0x80;
        v75 = v26 as *mut *const ();
        v89._0_8_ = 0;
        v11 = v9 as *mut i64;
        v26 = __RINvXNvCslVgUnQAawMN_9delta_ipcsN_1__NtB5_14WorktreeResultNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs40CL2fjZNU_5delta(a1,&mut v11);
        if v26 != 0 {
// label_100019d8c:
          if v9._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v9._0_8_,1);
          }
// label_100019dac:
          v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v26);
          *v20 = -1;
          v20[1] = v26;
          return;
        }
        v26 = v75 as i64;
        if v9._0_8_ == 0xffffffffffffffff {
          /* kuna: unstructured goto to label_100019dac */ panic!("kuna: unstructured goto to label_100019dac");
        }
        v12._0_8_ = v9._0_8_;
        v12._8_8_ = v75 as u64;
        v63._0_8_ = v89._0_8_;
        v75 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v9._0_8_ = v12 as [u8; 8];
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v13,0x10072bd8a,v9);
        if v12._0_8_ as *mut u8 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,v12._0_8_,1);
        }
// label_100019c3c:
        *a0 = v13;
        a0[1] = v68;
        /* kuna: unstructured goto to label_10001a2c8 */ panic!("kuna: unstructured goto to label_10001a2c8");
      }
// label_10001a40c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
      /* kuna: unstructured goto to label_10001a418 */ panic!("kuna: unstructured goto to label_10001a418");
    }
    v20 = (*dat_1007dee38)() as *mut i64;
    if *(&mut v20[2] as *mut u8) != 0x1 { // branch-flip
// label_10001a368:
      v3._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v58 = SUB168(v3._0_16_,8);
      v7 = SUB168(v3._0_16_,0);
      v20[1] = v58;
      *(&mut v20[2] as *mut u8) = 1;
    }
    else {
      v7 = *v20;
      v58 = v20[1];
    }
    *v20 = v7 + 1;
    v10 = core::ptr::null_mut__;
    v53 = 8;
    v54 = 0;
    v56 = SUB168(dat_10075d3d8,8);
    v55 = SUB168(dat_10075d3d8,0);
    v57._0_16_ = dat_10075d3e8;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
    if v21 == core::ptr::null_mut__ {
// label_10001a3f4:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
// label_10001a400:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
      /* kuna: unstructured goto to label_10001a40c */ panic!("kuna: unstructured goto to label_10001a40c");
    }
    *(&mut v21[1] as *mut u8) = 0x6e;
    *v21 = dat_10067b9f8;
    v8 = 0x9 as *mut i64;
    v70 = v21;
    v71 = 0x9 as *mut i64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
    if v21 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10001a3f4 */ panic!("kuna: unstructured goto to label_10001a3f4");
    }
    *(&mut v21[1] as *mut u8) = 100;
    *v21 = dat_10067b899;
    v12._0_16_ = dat_10067e8a0;
    v63._8_8_ = 9;
    v63._0_8_ = v21 as i64;
    v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
    v59 = v70 as *mut *const ();
    v11 = v8;
    v60 = v71;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
    v11 = v75 as *mut i64;
    v59 = v89._0_8_ as *mut *const ();
    v60 = v89._8_8_ as *mut i64;
    v61 = v77;
    v62 = v83;
    if v75 != 0xffffffffffffffff as *mut *const () {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v11);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
    if v21 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10001a3f4 */ panic!("kuna: unstructured goto to label_10001a3f4");
    }
    *(&mut v21[1] as *mut u8) = 100;
    *v21 = dat_10067ba01;
    v8 = 0x9 as *mut i64;
    v70 = v21;
    v71 = 0x9 as *mut i64;
    v31 = a1[3];
    if (v31 as i64) < 0 {
      /* kuna: unstructured goto to label_100019d24 */ panic!("kuna: unstructured goto to label_100019d24");
    }
    if v31 != 0 { // branch-flip
      v46 = a1[2] as *mut ();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v22 = 1;
      v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1) as *mut ();
      if v23 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100019d28 */ panic!("kuna: unstructured goto to label_100019d28");
      }
      memcpy(v23,v46,v31);
    }
    else {
      v23 = 0x1 as *mut ();
    }
    v12._8_8_ = v31;
    v12._0_8_ = 0x8000000000000003;
    v63._8_8_ = v31;
    v63._0_8_ = v23 as i64;
    v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
    v59 = v70 as *mut *const ();
    v11 = v8;
    v60 = v71;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
    v11 = v75 as *mut i64;
    v59 = v89._0_8_ as *mut *const ();
    v60 = v89._8_8_ as *mut i64;
    v61 = v77;
    v62 = v83;
    if v75 != 0xffffffffffffffff as *mut *const () {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v11);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u64;
    if v21 != core::ptr::null_mut__ {
      *((v21 as i64 + 4) as *mut u8) = 0x72;
      *(v21 as *mut u32) = 0x656e776f;
      v8 = 0x5 as *mut i64;
      v70 = v21;
      v71 = 0x5 as *mut i64;
      v31 = a1[6];
      if 0 <= (v31 as i64) {
        /* kuna: unstructured goto to label_100019930 */ panic!("kuna: unstructured goto to label_100019930");
      }
      v22 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,v31);
// label_100019930:
        if v31 == 0 {
          v23 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_100019b70 */ panic!("kuna: unstructured goto to label_100019b70");
        }
        v46 = a1[5] as *mut ();
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v22 = 1;
        v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1) as *mut ();
        if !(v23 == core::ptr::null_mut__) {
          break;
        }
      }
      memcpy(v23,v46,v31);
// label_100019b70:
      v12._8_8_ = v31;
      v12._0_8_ = 0x8000000000000003;
      v63._8_8_ = v31;
      v63._0_8_ = v23 as i64;
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
      v59 = v70 as *mut *const ();
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
      v59 = v89._0_8_ as *mut *const ();
      v60 = v89._8_8_ as *mut i64;
      v11 = v75 as *mut i64;
      /* kuna: unstructured goto to label_100019f7c */ panic!("kuna: unstructured goto to label_100019f7c");
    }
  }
  else {
    v24 = (*dat_1007dee38)() as *mut struct_0;
    if (*v24).field_0x10 != 0x1 { // branch-flip
      v3._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v58 = SUB168(v3._0_16_,8);
      v7 = SUB168(v3._0_16_,0);
      (*v24).field_0x8 = v58;
      (*v24).field_0x10 = 1;
    }
    else {
      v7 = (*v24).field_0x0;
      v58 = (*v24).field_0x8;
    }
    (*v24).field_0x0 = v7 + 1;
    v10 = core::ptr::null_mut__;
    v53 = 8;
    v54 = 0;
    v56 = SUB168(dat_10075d3d8,8);
    v55 = SUB168(dat_10075d3d8,0);
    v57._0_16_ = dat_10075d3e8;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
    if v21 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10001a3f4 */ panic!("kuna: unstructured goto to label_10001a3f4");
    }
    *(&mut v21[1] as *mut u8) = 0x6e;
    *v21 = dat_10067b9f8;
    v8 = 0x9 as *mut i64;
    v70 = v21;
    v71 = 0x9 as *mut i64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
    if v25 != core::ptr::null_mut__ {
      *((v25 as i64 + 3) as *mut u32) = 0x6465746e;
      *v25 = 0x6e756f6d;
      v12._0_16_ = dat_10067e8b0;
      v63._8_8_ = 7;
      v63._0_8_ = v25 as i64;
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
      v59 = v70 as *mut *const ();
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
      v11 = v75 as *mut i64;
      v59 = v89._0_8_ as *mut *const ();
      v60 = v89._8_8_ as *mut i64;
      v61 = v77;
      v62 = v83;
      if v75 != 0xffffffffffffffff as *mut *const () {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v11);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
      if v21 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10001a3f4 */ panic!("kuna: unstructured goto to label_10001a3f4");
      }
      *(&mut v21[1] as *mut u8) = 100;
      *v21 = dat_10067ba01;
      v8 = 0x9 as *mut i64;
      v70 = v21;
      v71 = 0x9 as *mut i64;
      v31 = a1[3];
      if 0 <= (v31 as i64) { // branch-flip
        if v31 == 0 {
          v23 = 0x1 as *mut ();
// label_100019968:
          v12._8_8_ = v31;
          v12._0_8_ = 0x8000000000000003;
          v63._8_8_ = v31;
          v63._0_8_ = v23 as i64;
          v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
          v59 = v70 as *mut *const ();
          v11 = v8;
          v60 = v71;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
          v11 = v75 as *mut i64;
          v59 = v89._0_8_ as *mut *const ();
          v60 = v89._8_8_ as *mut i64;
          v61 = v77;
          v62 = v83;
          if v75 != 0xffffffffffffffff as *mut *const () {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v11);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u64;
          if v21 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10001a424 */ panic!("kuna: unstructured goto to label_10001a424");
          }
          *((v21 as i64 + 4) as *mut u8) = 0x72;
          *(v21 as *mut u32) = 0x656e776f;
          v8 = 0x5 as *mut i64;
          v70 = v21;
          v71 = 0x5 as *mut i64;
          v31 = a1[6];
          if 0 <= (v31 as i64) {
            if v31 != 0 { // branch-flip
              v46 = a1[5] as *mut ();
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v22 = 1;
              v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1) as *mut ();
              if v23 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_100019d28 */ panic!("kuna: unstructured goto to label_100019d28");
              }
              memcpy(v23,v46,v31);
            }
            else {
              v23 = 0x1 as *mut ();
            }
            v12._8_8_ = v31;
            v12._0_8_ = 0x8000000000000003;
            v63._8_8_ = v31;
            v63._0_8_ = v23 as i64;
            v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
            v59 = v70 as *mut *const ();
            v11 = v8;
            v60 = v71;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
            v11 = v75 as *mut i64;
            v59 = v89._0_8_ as *mut *const ();
            v60 = v89._8_8_ as *mut i64;
            v61 = v77;
            v62 = v83;
            if v75 != 0xffffffffffffffff as *mut *const () {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v11);
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
            if v21 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10001a3f4 */ panic!("kuna: unstructured goto to label_10001a3f4");
            }
            *(&mut v21[1] as *mut u8) = 0x79;
            *v21 = dat_10067ba0f;
            v8 = 0x9 as *mut i64;
            v70 = v21;
            v71 = 0x9 as *mut i64;
            __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v9,a1[8],a1[9]);
            if v9._0_4_ & 1 != 0 {
              v22 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs40CL2fjZNU_5delta(_path_contains_invalid_UTF_8_characters__,0x26); // return-dupe
              v9._0_8_ = v22 as [u8; 8];
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed_,0x2b,v9,0x10075d570,0x10075d4d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v31 = v89._0_8_;
            if 0 <= (v89._0_8_ as i64) {
              /* kuna: unstructured goto to label_100019d34 */ panic!("kuna: unstructured goto to label_100019d34");
            }
          }
          /* kuna: unstructured goto to label_100019d24 */ panic!("kuna: unstructured goto to label_100019d24");
        }
        v46 = a1[2] as *mut ();
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v22 = 1;
        v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1) as *mut ();
        if v23 != core::ptr::null_mut__ {
          memcpy(v23,v46,v31);
          /* kuna: unstructured goto to label_100019968 */ panic!("kuna: unstructured goto to label_100019968");
        }
      }
      else {
// label_100019d24:
        v22 = 0;
      }
// label_100019d28:
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,v31);
// label_100019d34:
        if v31 == 0 {
          v23 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_100019e30 */ panic!("kuna: unstructured goto to label_100019e30");
        }
        v26 = v75 as i64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v22 = 1;
        v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1) as *mut ();
        if !(v23 == core::ptr::null_mut__) {
          break;
        }
      }
      memcpy(v23,v26 as *mut (),v31);
// label_100019e30:
      v12._8_8_ = v31;
      v12._0_8_ = 0x8000000000000003;
      v63._8_8_ = v31;
      v63._0_8_ = v23 as i64;
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
      v59 = v70 as *mut *const ();
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
      v11 = v75 as *mut i64;
      v59 = v89._0_8_ as *mut *const ();
      v60 = v89._8_8_ as *mut i64;
      v61 = v77;
      v62 = v83;
      if v75 != 0xffffffffffffffff as *mut *const () {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v11);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
      if v21 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10001a3f4 */ panic!("kuna: unstructured goto to label_10001a3f4");
      }
      *(&mut v21[1] as *mut u8) = 0x73;
      *v21 = dat_10067ba18;
      v8 = 0x9 as *mut i64;
      v70 = v21;
      v71 = 0x9 as *mut i64;
      __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecNtCslVgUnQAawMN_9delta_ipc21ThreadMountedWorktreeEECs40CL2fjZNU_5delta(v9,&mut a1[10]);
      if v9._0_8_ == 0xffffffffffffffff {
        v12._0_8_ = v75 as u64;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed_,0x2b,v12,0x10075d570,0x10075d4d0);
        v26 = v30;
// label_10001a3d8:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(v12,v26,0x51,1,1);
// label_100019b20:
        v21 = (v12._8_8_ + v63._0_8_) as *mut u64;
        *(&mut v21[10] as *mut u8) = 10;
        v21[4] = dat_10067b9c7;
        v21[5] = dat_10067b9cf;
        v21[6] = dat_10067b9d7;
        v21[7] = dat_10067b9df;
        v21[8] = dat_10067b9e7;
        v21[9] = dat_10067b9ef;
        *v21 = dat_10067b9a7;
        v21[1] = dat_10067b9af;
        v21[2] = dat_10067b9b7;
        v21[3] = dat_10067b9bf;
        v63._0_8_ += 0x51;
        /* kuna: unstructured goto to label_100019b58 */ panic!("kuna: unstructured goto to label_100019b58");
      }
      v64 = v77;
      v65 = v78;
      v66 = v79;
      v67 = v82;
      v12._0_16_ = v9._0_16_;
      v63._0_16_ = v89._0_16_;
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v7,&mut v8);
      v59 = v70 as *mut *const ();
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&mut v10,v22,&mut v11,v12);
      v59 = v89._0_8_ as *mut *const ();
      v60 = v89._8_8_ as *mut i64;
      v11 = v75 as *mut i64;
// label_100019f7c:
      if v11 != 0xffffffffffffffff as *mut i64 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v11);
      }
      v77 = v56 as *mut *mut i64;
      v78 = v57._0_8_ as *mut *const ();
      v79 = v57._8_8_ as *mut *mut i64;
      v81 = ((v7 as u64) >> 0x10) as [u8; 6];
      v80 = v7 as u16;
      v82 = v58 as *mut u64;
      v89._8_8_ = v55 as *mut *const ();
      v89._0_8_ = v54;
      v75 = v53 as *mut *const ();
      v9._0_8_ = v10 as [u8; 8];
      v12._8_8_ = __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
      v12._0_8_ = v9 as u64;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v13,0x10072bd8a,v12);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(v9);
      /* kuna: unstructured goto to label_100019c3c */ panic!("kuna: unstructured goto to label_100019c3c");
    }
// label_10001a418:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7);
  }
// label_10001a424:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
  v22 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs40CL2fjZNU_5delta(_path_contains_invalid_UTF_8_characters__,0x26);
  v9._0_8_ = v22 as [u8; 8];
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed_,0x2b,v9,0x10075d570,0x10075d4d0);
// label_100019e08:
  v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
  *a0 = -1;
  a0[1] = v26;
// label_100019e14:
  if v12._0_8_ as *mut i64 == core::ptr::null_mut__ {
    return;
  }
  v26 = v12._8_8_;
  v20 = v12._0_8_ as *mut i64;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v20,1);
  return;
}

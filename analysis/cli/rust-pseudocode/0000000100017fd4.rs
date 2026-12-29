// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100017fd4; symbol: delta::finish_auth_attempt

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta19finish_auth_attempt(mut a0: *mut struct_0, mut a1: *mut u64, mut a2: u64) // return-dupe x2
{
  let mut v1: i32; // w9
  let mut v2: *mut u64; // stack - 0x58 | stack - 0xc0 | x1 | x8
  let mut v3: *mut u64; // stack - 0x58 | x0 | x1 | x8
  let mut v4: *mut *mut u64; // sp | stack - 0xa0 | x0 | x8
  let mut v5: i64; // stack - 0x70 | x22
  let mut v6: *mut u64; // stack - 0xa8 | x1 | x20 | x8
  let mut v7: i64; // stack - 0x50 | stack - 0x70 | stack - 0xb8 | x0 | x20 | x22 | x8
  let mut v8: *mut [u8; 16]; // stack - 0x68 | x0 | x21
  let mut v9: i64; // x0
  let mut v10: *mut u64; // stack - 0x58 | stack - 0xc0 | x1
  let mut v11: i64; // x8
  let mut v12: u64; // stack - 0x60 | x0 | x23
  let mut v13: i64; // stack - 0x50 | stack - 0xb8 | x0 | x8
  let mut v14: u64; // stack - 0x48 | stack - 0xb0 | x9
  let mut v15: *mut *const (); // stack - 0x98
  let mut v16: [u8; 16]; // q0 | ram 0x10067e890 | stack - 0x90
  let mut v17: *mut *mut u64; // stack - 0x80 | x8
  let mut v18: *mut *const (); // stack - 0x78
  let mut v19: *mut [u8; 16]; // stack - 0x68 | x0 | x21
  let mut v20: u64; // stack - 0x60 | x23
  let mut v21: i64; // stack - 0x50 | x0 | x8
  let mut v22: u64; // stack - 0x48 | x9
  
  if a2 & 1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
    if v21 != 0 {
      v3 = 0x80 as *mut u64;
      v22 = 0;
      v4 = &mut v3;
      v15 = 0x10067aea8 as *mut *const ();
      v16._0_16_ = dat_10067e890;
      v17 = (v17 as u64 & 0xffffffffffffff00) as *mut *mut u64;
      v7 = __RINvXNvCslVgUnQAawMN_9delta_ipcsZ_1__NtB5_15AuthLoginResultNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB1R_15PrettyFormatterEECs40CL2fjZNU_5delta(a1,&mut v4);
      if v7 != 0 { // branch-flip
        if v3 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3,1);
        }
      }
      else {
        v7 = v21;
        if v3 != 0xffffffffffffffff as *mut u64 {
          v2 = v3;
          v13 = v21;
          v14 = v22;
          v15 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v4 = &mut v2;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10072bd8a,&mut v4);
          if v2 != core::ptr::null_mut__ {
            v7 = v13;
            v10 = v2;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10,1); // crossjump-dupe
          }
          /* kuna: unstructured goto to label_1000181d0 */ panic!("kuna: unstructured goto to label_1000181d0");
        }
      }
      v19 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v7) as *mut [u8; 16];
      /* kuna: unstructured goto to label_10001834c */ panic!("kuna: unstructured goto to label_10001834c");
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
// label_10001837c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x25); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v11 = *a1 + 0x8000000000000001 & (*a1 as i64) >> 0x3f;
  if 2 <= v11 { // branch-flip
    if v11 == 2 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut [u8; 16];
      if v8 != core::ptr::null_mut__ {
        *(&mut (*v8)[0xf] as *mut u32) = 0xa2e6465;
        *v8 = dat_10067b6ae;
        v12 = 0x13;
        v5 = 0x13;
        v19 = v8;
        v20 = 0x13;
        v7 = 0x13;
        /* kuna: unstructured goto to label_1000181e0 */ panic!("kuna: unstructured goto to label_1000181e0");
      }
      /* kuna: unstructured goto to label_10001837c */ panic!("kuna: unstructured goto to label_10001837c");
    }
    if v11 == 3 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x25,1) as *mut [u8; 16];
      if v8 != core::ptr::null_mut__ {
        *v8 = dat_10067b6c1;
        *(v8[1] as *mut u64) = dat_10067b6d1;
        *(&mut v8[1][8] as *mut u64) = CONCAT35(dat_10067b6de,dat_10067b6d9);
        *(&mut v8[1][0xd] as *mut u64) = CONCAT53(dat_10067b6e1,dat_10067b6de);
        v12 = 0x25;
        v5 = 0x25;
        v19 = v8;
        v20 = 0x25;
        v7 = 0x25;
        /* kuna: unstructured goto to label_1000181e0 */ panic!("kuna: unstructured goto to label_1000181e0");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x25);
    }
    v2 = &mut a1[1];
    v3 = &mut a1[4];
    v12 = 0x10072c0b0;
// label_1000181c4:
    v4 = &mut v2;
    v16._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta as u64;
    v16._0_8_ = &mut v3 as u64;
    v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,v12,&mut v4);
  }
  else {
    if v11 == 0 {
      v2 = &mut a1[3];
      v3 = &mut a1[6];
      v17 = &mut v6;
      v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v12 = 0x10067b624;
      v6 = a1;
      /* kuna: unstructured goto to label_1000181c4 */ panic!("kuna: unstructured goto to label_1000181c4");
    }
    if a1[4] != 0xffffffffffffffff { // branch-flip
      v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v16._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
      v16._0_8_ = &mut a1[1] as u64;
      v2 = &mut a1[4];
      v4 = &mut v2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v3,0x10072be2e,&mut v4);
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,&mut a1[1]);
    }
    v4 = &mut v3;
    v15 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10072c09d,&mut v4);
    if v3 != core::ptr::null_mut__ {
      v7 = v21;
      v10 = v3;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10,1);
    }
  }
// label_1000181d0:
  if v5 != -1 {
    v8 = v19;
    v7 = v5;
    v12 = v20;
// label_1000181e0:
    v4 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout() as *mut *mut u64;
    v3 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&mut v4) as *mut u64;
    v9 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&mut v3,v8,v12);
    if v9 != 0 { // branch-flip
      (*a0).field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v9);
      (*a0).field_0x0 = 1;
      v1 = *(&mut v3[2] as *mut i32);
      *(&mut v3[2] as *mut i32) = v1 + -1;
      if v1 + -1 == 0 {
        v3[1] = 0;
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v3);
      }
      if v7 == 0 {
        return;
      }
    }
    else {
      v1 = *(&mut v3[2] as *mut i32);
      *(&mut v3[2] as *mut i32) = v1 + -1;
      if v1 + -1 == 0 {
        v3[1] = 0;
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v3);
      }
      (*a0).field_0x1 = 0x8000000000000000 < *a1;
      (*a0).field_0x0 = 0;
      if v7 == 0 {
        return;
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7,1);
    return;
  }
// label_10001834c:
  (*a0).field_0x8 = v19 as u64;
  (*a0).field_0x0 = 1;
  return;
}

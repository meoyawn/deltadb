// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100018ce8; symbol: delta::current_cli_executable

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta22current_cli_executable(mut a0: *mut [u8; 16]) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x88 | stack - 0x90 | x23 | x8
  let mut v2: i64; // stack - 0x90 | x8
  let mut v3: i64; // stack - 0x78 | x21
  let mut v4: u64; // stack - 0x60 | stack - 0x70 | x20
  let mut v5: *mut u64; // stack - 0x50 | x8
  let mut v6: u64; // x0
  let mut v7: u64; // stack - 0x88 | x23
  let mut v8: u64; // stack - 0x80 | x8
  let mut v9: u64; // stack - 0x70 | x20
  let mut v10: u64; // stack - 0x68 | x22
  let mut v11: u64; // stack - 0x58 | stack - 0x68 | x22
  let mut v12: *mut *const (); // stack - 0x48
  
  __RNvNtCs82bWklYMk3w_3std3env11current_exe(&mut v3);
  if v3 == -1 {
    v6 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(v9,0x10067b860,0x1a);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v6;
    return;
  }
  __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(&mut v2,v9,v10);
  if v2 != -1 { // branch-flip
    v1._8_8_ = v7;
    v1._0_8_ = v2;
    *a0 = v1._0_16_;
    *(a0[1] as *mut u64) = v8;
    if v3 == 0 {
      return;
    }
  }
  else {
    v4 = v9;
    v11 = v10;
    v5 = &mut v4;
    v12 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v3,0x10072c889,&mut v5);
    v6 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v7,&mut v3);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v6;
    if v3 == 0 {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
  return;
}

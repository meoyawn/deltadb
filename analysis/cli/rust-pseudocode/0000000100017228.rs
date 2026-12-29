// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100017228; symbol: delta::run::{closure#4}

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNCNvCs40CL2fjZNU_5delta3runs2_0B3_(mut a0: *mut [u8; 16], mut a1: *mut i64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x88 | stack - 0x90 | x23 | x8
  let mut v2: i64; // stack - 0x90 | x8
  let mut v3: i64; // stack - 0x60 | x20
  let mut v4: [u8; 24]; // stack - 0x78
  let mut v5: *mut i64; // stack - 0x50 | x8
  let mut v6: u64; // stack - 0x88 | x0 | x23
  let mut v7: i64; // stack - 0x60 | x20
  let mut v8: i64; // stack - 0x58 | x1 | x22
  let mut v9: u64; // stack - 0x88 | x23
  let mut v10: u64; // stack - 0x80 | x8
  let mut v11: i64; // stack - 0x58 | x22
  let mut v12: *mut *const (); // stack - 0x48
  
  v8 = a1[2];
  if v8 != 0 { // branch-flip
    v7 = a1[1];
    __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v2,v7,v8);
    if v2 != -1 {
      v1._8_8_ = v9;
      v1._0_8_ = v2;
      *a0 = v1._0_16_;
      *(a0[1] as *mut u64) = v10;
      v8 = *a1;
      if v8 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8,1); // return-dupe
      return;
    }
    v6 = v9;
  }
  else {
    v6 = 0x1007602d8;
    v2 = -1;
    v9 = 0x1007602d8;
    v7 = a1[1];
  }
  v5 = &mut v3;
  v12 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v3 = v7;
  v11 = v8;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x10072c889,&mut v5);
  v6 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v6,v4);
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut u64) = v6;
  v8 = *a1;
  if v8 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8,1);
  return;
}

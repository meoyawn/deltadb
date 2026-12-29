// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010064d8dc; symbol: delta::decode_credentials::{closure#0}

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNCNvCs40CL2fjZNU_5delta18decode_credentials0B3_(mut a0: *mut i64) -> u64
{
  let mut v1: u64; // stack - 0x60
  let mut v2: [i64; 2]; // stack - 0x58 | x8
  let mut v3: u64; // x0 | x20
  let mut v4: u64; // x9
  let mut v5: *mut u8; // stack - 0x48 | x0
  let mut v6: u64; // stack - 0x40
  let mut v7: u64; // stack - 0x38
  let mut v8: u64; // stack - 0x30
  let mut v9: u16; // stack - 0x28
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x44,1) as *mut u8;
  if v5 != core::ptr::null_mut__ {
    v5[0x40] = b'o';
    v5[0x41] = b'k';
    v5[0x42] = b'e';
    v5[0x43] = b'n';
    *(v5 as *mut u64) = s_10067ae99._78_8_;
    *(&mut v5[8] as *mut u64) = s_10067ae99._86_8_;
    *(&mut v5[0x10] as *mut u64) = s_10067ae99._94_8_;
    *(&mut v5[0x18] as *mut u64) = s_10067ae99._102_8_;
    *(&mut v5[0x20] as *mut [u8; 16]) = s_10067ae99._110_16_;
    *(&mut v5[0x30] as *mut [u8; 16]) = s_10067ae99._126_16_;
    v7 = 0x10067ae81;
    v8 = 0x12;
    v6 = 0x44;
    v9 = 0xf00;
    v2[1] = 0x44;
    v1 = 0;
    v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(&mut v1);
    if *a0 != 1 { // branch-flip
      if (*a0 == 0 && (a0[2] != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[1],a0[2],1);
      }
    }
    else {
      v4 = a0[1] & 3;
      if (2 <= v4 - 2 && (v4 != 0)) {
        v2[0] = a0[1] - 1;
        v1 = CONCAT71(v1._1_7_,3);
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v2);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,0x28,8);
    return v3;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x44); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

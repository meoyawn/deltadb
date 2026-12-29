// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010064d840; symbol: delta::exchange_request::{closure#4}

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNCNvCs40CL2fjZNU_5delta16exchange_requests2_0B3_(mut a0: u64, mut a1: u64, mut a2: *mut i64) -> u64
{
  let mut v1: i64; // stack - 0x28 | x8
  let mut v2: u64; // x0 | x20
  let mut v3: u64; // x9
  
  v2 = __RNvCs40CL2fjZNU_5delta17unexpected_result();
  if *a2 != 1 { // branch-flip
    if (*a2 == 0 && (a2[2] != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],a2[2],1);
    }
  }
  else {
    v3 = a2[1] & 3;
    if 2 <= v3 - 2 && v3 != 0 {
      v1 = a2[1] - 1;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v1);
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,0x28,8);
  return v2;
}

// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100018c3c; symbol: delta::require_account_store

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta21require_account_store(mut a0: i64, mut a1: u8, mut a2: u64, mut a3: u64) -> u64
{
  let mut v1: u64; // stack - 0x70 | x2
  let mut v2: [u8; 24]; // stack - 0x40
  let mut v3: *mut u64; // stack - 0x60
  let mut v4: [u64; 2]; // stack - 0x50
  let mut v5: u64; // x0
  let mut v6: u64; // stack - 0x68 | x3
  let mut v7: *mut *const (); // stack - 0x58
  let mut v8: u64; // stack - 0x28
  let mut v9: u64; // stack - 0x20
  let mut v10: u16; // stack - 0x18
  
  if a0 != 0 { // branch-flip
    v5 = 0x10072c15a;
  }
  else {
    if a1 != 0x2 {
      return 0;
    }
    v5 = 0x10072c175;
  }
  v3 = &mut v1;
  v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
  v1 = a2;
  v6 = a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,v5,&mut v3);
  v9 = 0x12;
  v10 = 0xf00;
  v8 = 0x10067ae81;
  v4[0] = 0;
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v4);
}

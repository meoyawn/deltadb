// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010007f660; symbol: delta::delegate_channel::{closure#1}

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNCNvCs40CL2fjZNU_5delta16delegate_channels_0B3_(mut a0: u64, mut a1: u8)
{
  let mut v1: u64; // stack - 0x30 | x9
  let mut v2: *mut u8; // sp | stack - 0x20 | x8
  let mut v3: u64; // stack - 0x28 | x8
  let mut v4: *mut *const (); // stack - 0x18
  
  v2 = &mut v1;
  v1 = *((a1 as u64 * 8 + 0x100760078) as *mut u64);
  v3 = *((a1 as u64 * 8 + 0x1006808b0) as *mut u64);
  v4 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10072c8bc,&mut v2);
  return;
}

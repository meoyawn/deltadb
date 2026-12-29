// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010064d9e8; symbol: delta::unexpected_result

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta17unexpected_result(mut a0: u64, mut a1: u64)
{
  let mut v1: u64; // stack - 0x70 | x0
  let mut v2: [u8; 24]; // stack - 0x50
  let mut v3: *mut u8; // sp | stack - 0x20 | x8
  let mut v4: [u64; 2]; // stack - 0x60
  let mut v5: u64; // stack - 0x68 | x1
  let mut v6: *mut u8; // stack - 0x38
  let mut v7: u64; // stack - 0x30
  let mut v8: u16; // stack - 0x28
  let mut v9: *mut *const (); // stack - 0x18
  
  v3 = &mut v1;
  v9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
  v1 = a0;
  v5 = a1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10072bfc6,&mut v3);
  v7 = 0x11;
  v8 = 0x1000;
  v6 = _unexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
  v4[0] = 0;
  __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v4);
  return;
}

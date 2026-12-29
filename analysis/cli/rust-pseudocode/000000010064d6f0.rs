// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010064d6f0; symbol: delta::invalid_invocation::<&str>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs40CL2fjZNU_5delta18invalid_invocationReEB2_(mut a0: *mut (), mut a1: u64)
{
  let mut v1: [u64; 2]; // stack - 0x70
  let mut v2: *mut (); // x0 | x21
  let mut v3: u64; // stack - 0x50 | stack - 0x60 | x1 | x19
  let mut v4: *mut (); // stack - 0x58 | x0 | x21
  let mut v5: u64; // stack - 0x50 | stack - 0x60 | x1 | x19
  let mut v6: u64; // stack - 0x48
  let mut v7: u64; // stack - 0x40
  let mut v8: u16; // stack - 0x38
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1) as *mut ();
  if v2 != core::ptr::null_mut__ {
    memcpy(v2,a0,a1);
    v6 = 0x10067ae81;
    v7 = 0x12;
    v4 = v2;
    v8 = 0xf00;
    v1[0] = 0;
    v3 = a1;
    v5 = a1;
    __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a1); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::chunk::panic_out_of_bounds
// Address: 0x106f55f9c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb5chunk19panic_out_of_bounds(mut a0: u64, mut a1: u64)
{
  let mut v1: u64; // stack - 0x40 | x0
  let mut v2: u64; // stack - 0x38 | x1
  let mut v3: *mut u8; // sp | stack - 0x30 | x9
  let mut v4: *mut *const (); // stack - 0x28
  let mut v5: *mut u64; // stack - 0x20 | x9
  let mut v6: *mut *const (); // stack - 0x18
  
  v3 = &mut v1;
  v4 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v5 = &mut v2;
  v6 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v1 = a0;
  v2 = a1;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437428,&mut v3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

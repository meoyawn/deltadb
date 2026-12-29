// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::unavailable_tool_output_error
// Address: 0x106e18fa4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsjRfj4QlNGuc_5tools29unavailable_tool_output_error(mut a0: u64, mut a1: i32) -> u64
{
  let mut v1: i32; // stack - 0x24 | w1
  let mut v2: i64; // stack - 0x60 | x1
  let mut v3: *mut i32; // stack - 0x48 | x8
  let mut v4: u64; // stack - 0x68 | x0
  let mut v5: u64; // x0 | x19
  let mut v6: u64; // stack - 0x58 | x8
  let mut v7: u64; // stack - 0x50
  let mut v8: *mut *const (); // stack - 0x40
  let mut v9: *mut i64; // stack - 0x38 | x8
  let mut v10: *mut *const (); // stack - 0x30
  
  v4 = a0; // branch-flip
  if a1 != 0 {
    v3 = &mut v1;
    v8 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3num7nonzeroINtB5_7NonZeromENtNtB9_3fmt7Display3fmtCsjRfj4QlNGuc_5tools;
    v1 = a1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x1093ab5ac,&mut v3);
  }
  else {
    v2 = 0;
    v6 = 1;
    v7 = 0;
  }
  v3 = &mut v4 as *mut i32;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCsd3o7nXBhynO_6thread11tool_output16ToolOutputHandleNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v9 = &mut v2;
  v10 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x107e8f26c,&mut v3);
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2,1);
  }
  return v5;
}

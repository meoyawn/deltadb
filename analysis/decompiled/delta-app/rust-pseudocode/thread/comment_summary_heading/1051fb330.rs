// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::comment_summary_heading
// Address: 0x1051fb330; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread23comment_summary_heading(mut a0: *mut u64, mut a1: i64)
{
  let mut v1: i64; // stack - 0x38 | x0
  let mut v2: *mut i64; // stack - 0x30 | x10
  let mut v3: *mut u64; // x0
  let mut v4: *mut *const (); // stack - 0x28
  
  v1 = a1;
  if a1 != 1 {
    v2 = &mut v1;
    v4 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x1094061b0,&mut v2);
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
  if v3 != core::ptr::null_mut__ {
    *(&mut v3[1] as *mut u8) = 0x74;
    *v3 = dat_1090f13d4;
    *a0 = 9;
    a0[1] = v3 as u64;
    a0[2] = 9;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

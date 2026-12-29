// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::agent_file_edit::diff::compact_range
// Address: 0x10339d740; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCsjRfj4QlNGuc_5tools15agent_file_edit4diff13compact_range(mut a0: *mut u64, mut a1: i32, mut a2: i64)
{
  let mut v1: i64; // stack - 0x70 | x1
  let mut v2: *mut i32; // stack - 0x60 | x9
  let mut v3: i32; // stack - 0x64 | w0 | w9
  let mut v4: *mut (); // x0 | x20
  let mut v5: i64; // x1 | x19
  let mut v6: u64; // x22
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: *mut *const (); // stack - 0x58
  let mut v9: *mut u8; // sp | stack - 0x50 | x9
  let mut v10: *mut *const (); // stack - 0x48
  
  v3 = a1;
  if a2 != 0 {
    v3 = a1 + 1;
  }
  v1 = a2;
  if a2 == 1 {
    v7 = __RNvMsa_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impm4__fmt(a1 + 1,&mut v2,10);
    v5 = SUB168(v7,8);
    if 0 <= v5 { // branch-flip
      if v5 == 0 {
        v4 = 0x1 as *mut ();
// label_10339d81c:
        *a0 = v5;
        a0[1] = v4 as u64;
        a0[2] = v5;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = 1;
      v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,1) as *mut ();
      if v4 != core::ptr::null_mut__ {
        memcpy(v4,SUB168(v7,0),v5);
        /* kuna: unstructured goto to label_10339d81c */ panic!("kuna: unstructured goto to label_10339d81c");
      }
    }
    else {
      v6 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,v5);
  }
  v2 = &mut v3;
  v8 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
  v10 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v9 = &mut v1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x1093ab851,&mut v2);
  return;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::branch_picker_item::branch_commit_subject_aside
// Address: 0x103b6fb84; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common18branch_picker_item27branch_commit_subject_aside(mut a0: *mut u64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: *mut (); // x0 | x21
  let mut v2: *mut u64; // x0
  let mut v3: *mut u64; // x8
  let mut v4: u64; // x23
  
  if 0 <= (a2 as i64) {
    /* kuna: unstructured goto to label_103b6fbb0 */ panic!("kuna: unstructured goto to label_103b6fbb0");
  }
  v4 = 0;
  loop {
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v4,a2) as *mut ();
    a0 = v3;
// label_103b6fbb0:
    if a2 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = 1;
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
    if v1 != core::ptr::null_mut__ {
      memcpy(v1,a1,a2);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
// label_103b6fc44:
      if v2 != core::ptr::null_mut__ {
        *v2 = 1;
        v2[1] = 1;
        v2[2] = a2;
        v2[3] = v1 as u64;
        v2[4] = a2;
        *(&mut a0[2] as *mut u8) = 1;
        *a0 = v2 as u64;
        a0[1] = 0x109768508;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  v1 = 0x1 as *mut ();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
  /* kuna: unstructured goto to label_103b6fc44 */ panic!("kuna: unstructured goto to label_103b6fc44");
}

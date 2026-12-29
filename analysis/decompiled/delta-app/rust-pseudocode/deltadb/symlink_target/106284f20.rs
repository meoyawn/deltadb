// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::symlink_target::SymlinkTarget>::to_symlink_target_buf
// Address: 0x106284f20; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb14symlink_targetNtB2_13SymlinkTarget21to_symlink_target_buf(mut a0: *mut u64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: *mut (); // x0 | x20
  let mut v2: *mut u64; // x8
  let mut v3: u64; // x22
  
  if 0 <= (a2 as i64) {
    /* kuna: unstructured goto to label_106284f4c */ panic!("kuna: unstructured goto to label_106284f4c");
  }
  v3 = 0;
  loop {
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2) as *mut ();
    a0 = v2;
// label_106284f4c:
    if a2 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = 1;
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
    if v1 != core::ptr::null_mut__ {
      memcpy(v1,a1,a2);
// label_106284f8c:
      *a0 = a2;
      a0[1] = v1 as u64;
      a0[2] = a2;
      return;
    }
  }
  v1 = 0x1 as *mut ();
  /* kuna: unstructured goto to label_106284f8c */ panic!("kuna: unstructured goto to label_106284f8c");
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::symlink_target::SymlinkTarget>::from_os_path
// Address: 0x106284de0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb14symlink_targetNtB2_13SymlinkTarget12from_os_path(mut a0: *mut u64, mut a1: *mut u8, mut a2: u64)
{
  let mut v1: *mut *mut u8; // stack - 0x68 | x8
  let mut v2: *mut u8; // stack - 0x50
  let mut v3: *mut u8; // stack - 0x78 | x0
  let mut v4: *mut (); // x0 | x22
  let mut v5: u64; // stack - 0x58 | x0 | x20 | x9
  let mut v6: *mut u8; // x8
  let mut v7: *mut *const (); // stack - 0x60 | x21 | x8
  let mut v8: u64; // x0 | x23
  let mut v9: u64; // stack - 0x70 | x1
  let mut v10: *mut *const (); // stack - 0x60 | x21 | x8
  let mut v11: u64; // stack - 0x58 | x20 | x9
  let mut v12: u64; // stack - 0x48 | stack - 0x58 | x20 | x9
  
  v3 = a1;
  v9 = a2;
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v1);
  if v1 == 0x1 as *mut *mut u8 {
    v1 = &mut v3;
    v10 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
    v8 = 0x10943c7d2;
// label_106284edc:
    v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v8,&mut v1);
    *a0 = 0xffffffffffffffff;
    a0[1] = v5;
    return;
  }
  v2 = v10 as *mut u8;
  v12 = v11;
  if 0x10 <= v11 { // branch-flip
    if __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x5c,v10,v11) == 1 {
// label_106284ec4:
      v1 = &mut v2;
      v10 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
      v8 = 0x10943c7f8;
      /* kuna: unstructured goto to label_106284edc */ panic!("kuna: unstructured goto to label_106284edc");
    }
  }
  else {
    if v11 == 0 {
      v4 = 0x1 as *mut ();
      /* kuna: unstructured goto to label_106284ea4 */ panic!("kuna: unstructured goto to label_106284ea4");
    }
    v7 = v10;
    v5 = v11;
    loop {
      v6 = &mut v7[1] as *mut u8;
      if *v7 == 0x5c {
        /* kuna: unstructured goto to label_106284ec4 */ panic!("kuna: unstructured goto to label_106284ec4");
      }
      v5 -= 1;
      v7 = v6 as *mut *const ();
      if !(v5 != 0) {
        break;
      }
    }
  }
  if 0 <= (v11 as i64) {
    /* kuna: unstructured goto to label_106284e74 */ panic!("kuna: unstructured goto to label_106284e74");
  }
  v8 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,v11);
// label_106284e74:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1) as *mut ();
    if !(v4 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v4,v10,v11);
// label_106284ea4:
  *a0 = v11;
  a0[1] = v4 as u64;
  a0[2] = v11;
  return;
}

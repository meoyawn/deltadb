// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::credentials_provider::global
// Address: 0x101e9df6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app20credentials_provider6global() -> [u8; 16]
{
  let mut v1: [u32; 2]; // stack - 0x40 | w8
  let mut v2: bool; // tmpzr | w19 | zr
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: u64; // x1
  let mut v5: i64; // stack - 0x38 | x1
  let mut v6: *mut u8; // stack - 0x30 | x0
  let mut v7: i64; // stack - 0x28 | x8
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(v1,_DELTA_FIRST_RUNdirectory_has_no_existing_ancestordirectory_has_no_namethe_database_directory_argument_is_set_once_at_startupmanaged_repositories_,0xf);
  if v1[0] & 1 != 0 { // branch-flip
    if 0xfffffffffffffffe <= ((v5 - 1) as u64) { // branch-flip
      v2 = 0;
    }
    else {
      v2 = 0;
// label_101e9dfe8:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1);
    }
  }
  else {
    if v7 != 0 { // branch-flip
      if v7 != 1 { // branch-flip
        v2 = 1;
      }
      else {
        v2 = *v6 != b'0';
      }
    }
    else {
      v2 = 0;
    }
    if v5 != 0 {
      /* kuna: unstructured goto to label_101e9dfe8 */ panic!("kuna: unstructured goto to label_101e9dfe8");
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3._0_8_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
  if v2 {
    if v3._0_8_ == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    }
    v4 = 0x1095fab48;
  }
  else {
    if v3._0_8_ == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
    }
    v4 = 0x1095fab18;
  }
  *v3._0_8_ = 1;
  v3._0_8_[1] = 1;
  v3._8_8_ = v4;
  return v3._0_16_;
}

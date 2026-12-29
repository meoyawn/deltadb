// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::ErrorReport>::new::<gpui_shared_string::SharedString>
// Address: 0x1002eb050; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringECs8hsSsqM5tuH_9delta_app(mut a0: *mut struct_160, mut a1: *mut u64, mut a2: u64)
{
  let mut v1: bool; // tmp
  let mut v2: i64; // ram 0x1099fcbc0 | tmp_stxn
  let mut v3: *mut [u8; 16]; // x0 | x21
  let mut v4: *mut [u8; 16]; // x0 | x23
  let mut v5: *mut struct_161; // x0
  let mut v6: [u8; 16]; // d0 | q0
  let mut v7: [u8; 16]; // d0 | q0
  let mut v8: u64; // q0
  
  v2 = dat_1099fcbc0 + 1;
  v1 = dat_1099fcbc0 < 0;
  dat_1099fcbc0 = v2;
  if v1 {
    (*(SoftwareBreakpoint(1,0x1002eb184) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
  if v3 != core::ptr::null_mut__ { // branch-flip
    v6._8_8_ = 1;
    v6._0_8_ = 1;
    *v3 = v6._0_16_;
    *(v3[1] as *mut u64) = 0;
    *(v3[2] as *mut u64) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
    if v4 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1002eb168 */ panic!("kuna: unstructured goto to label_1002eb168");
    }
    v7._8_8_ = 1;
    v7._0_8_ = 1;
    *v4 = v7._0_16_;
    *(v4[1] as *mut u64) = 0;
    *(v4[2] as *mut u64) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut struct_161;
    if v5 != core::ptr::null_mut__ {
      (*v5).field_0x0 = 1;
      (*v5).field_0x8 = 1;
      (*v5).field_0x10 = 0;
      v8 = a1[1];
      (*a0).field_0xc8 = *a1;
      (*a0).field_0xd0 = v8;
      (*a0).field_0xd8 = a1[2];
      (*a0).field_0xe0 = 0xff;
      (*a0).field_0xb0 = 0;
      (*a0).field_0xb8 = 8;
      (*a0).field_0xc0 = 0;
      (*a0).field_0x58 = 0xffffffff;
      (*a0).field_0x98 = 0;
      (*a0).field_0xa0 = 0;
      (*a0).field_0x90 = STATIC_INNER_SLICE;
      (*a0).field_0x68 = 2;
      (*a0).field_0x0 = 0;
      (*a0).field_0x8 = 0;
      (*a0).field_0x20 = 0;
      (*a0).field_0x108 = v3;
      (*a0).field_0x110 = v4;
      (*a0).field_0x128 = 1;
      (*a0).field_0x118 = a2;
      (*a0).field_0x120 = v5 as *mut u64;
      return;
    }
  }
  else {
// label_1002eb168:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  (*(SoftwareBreakpoint(1,0x1002eb184) as *mut *const ()))();
  return;
}

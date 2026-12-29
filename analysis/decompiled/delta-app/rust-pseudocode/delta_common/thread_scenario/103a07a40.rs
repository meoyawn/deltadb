// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::thread_scenario::strategies::image_width
// Address: 0x103a07a40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs5yj3heXl1W2_12delta_common15thread_scenario10strategies11image_width(mut a0: *mut struct_56)
{
  let mut v1: *mut struct_57; // x0 | x20
  let mut v2: *mut struct_57; // x0 | x21
  let mut v3: *mut struct_57; // x0 | x22
  let mut v4: *mut u64; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut struct_57;
  if v1 != core::ptr::null_mut__ {
    (*v1).field_0x0 = 1;
    (*v1).field_0x8 = 1;
    (*v1).field_0x10 = 0x10;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut struct_57;
    if v2 != core::ptr::null_mut__ {
      (*v2).field_0x0 = 1;
      (*v2).field_0x8 = 1;
      (*v2).field_0x10 = 0x40;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut struct_57;
      if v3 != core::ptr::null_mut__ {
        (*v3).field_0x0 = 1;
        (*v3).field_0x8 = 1;
        (*v3).field_0x10 = 0x167;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
        if v4 != core::ptr::null_mut__ {
          *v4 = 1;
          v4[1] = 1;
          v4[2] = dat_108298030;
          (*a0).field_0x0 = 1;
          (*a0).field_0x8 = v1 as *mut u64;
          (*a0).field_0x10 = 1;
          (*a0).field_0x18 = v2 as *mut u64;
          (*a0).field_0x20 = 1;
          (*a0).field_0x28 = v3 as *mut u64;
          (*a0).field_0x30 = 1;
          (*a0).field_0x38 = v4;
          return;
        }
      }
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

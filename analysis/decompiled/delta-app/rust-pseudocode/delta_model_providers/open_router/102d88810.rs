// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::open_router::OpenRouterModelProvider>::fetch_model_catalog
// Address: 0x102d88810; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB4_23OpenRouterModelProvider19fetch_model_catalog(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut struct_69; // x0
  let mut v3: [u8; 16]; // q0 | stack - 0x30
  let mut v4: u64; // d0 | stack - 0x30
  let mut v5: u64; // q0 | stack - 0x28
  
  v1 = **((a0 as i64 + 0xf8) as *mut *mut i64);
  **((a0 as i64 + 0xf8) as *mut *mut i64) = v1 + 1;
  if 0 <= v1 {
    v3 = *((a0 as i64 + 0xf8) as *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x248,8) as *mut struct_69;
    if v2 != core::ptr::null_mut__ {
      v4 = SUB168(v3,0);
      v5 = SUB168(v3,8);
      (*v2).field_0x0 = v4;
      (*v2).field_0x8 = v5;
      (*v2).field_0x10 = a1;
      (*v2).field_0x18 = a2;
      (*v2).field_0x240 = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x248);
  }
  (*(SoftwareBreakpoint(1,0x102d8888c) as *mut *const ()))(); // jump-as-call
  return;
}

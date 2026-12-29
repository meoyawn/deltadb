// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::open_ai::OpenAiModelProvider>::fetch_model_catalog
// Address: 0x102dcfb94; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider19fetch_model_catalog(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut ())
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut struct_68; // x0
  let mut v3: *mut i64; // x21
  let mut v4: u64; // x22
  let mut v5: [u8; 16]; // q0 | stack - 0x40
  let mut v6: [u8; 16]; // q0 | stack - 0x50
  let mut v7: u64; // d0 | stack - 0x50
  let mut v8: u64; // q0 | stack - 0x48
  let mut v9: u64; // d1 | stack - 0x40
  let mut v10: u64; // q1 | stack - 0x38
  
  v1 = **((a0 as i64 + 0xd8) as *mut *mut i64);
  **((a0 as i64 + 0xd8) as *mut *mut i64) = v1 + 1;
  if 0 <= v1 {
    v5 = *((a0 as i64 + 0xd8) as *mut [u8; 16]);
    v3 = *((a3 as i64 + 0x278) as *mut *mut i64);
    v1 = *v3;
    *v3 = v1 + 1;
    if 0 <= v1 {
      v6 = *((a3 as i64 + 0x280) as *mut [u8; 16]);
      v1 = **((a3 as i64 + 0x288) as *mut *mut i64);
      **((a3 as i64 + 0x288) as *mut *mut i64) = v1 + 1;
      if 0 <= v1 {
        v4 = *((a3 as i64 + 0x290) as *mut u64);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(600,8) as *mut struct_68;
        if v2 != core::ptr::null_mut__ {
          v7 = SUB168(v6,0);
          v8 = SUB168(v6,8);
          v9 = SUB168(v5,0);
          v10 = SUB168(v5,8);
          (*v2).field_0x0 = v9;
          (*v2).field_0x8 = v10;
          (*v2).field_0x10 = a1;
          (*v2).field_0x18 = a2;
          (*v2).field_0x20 = v3;
          (*v2).field_0x28 = v7;
          (*v2).field_0x30 = v8;
          (*v2).field_0x38 = v4;
          (*v2).field_0x250 = 0;
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,600);
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102dcfc50) as *mut *const ()))(); // jump-as-call
  return;
}

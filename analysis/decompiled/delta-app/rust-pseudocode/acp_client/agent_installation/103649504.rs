// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::agent_installation::AgentInstaller>::new
// Address: 0x103649504; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client18agent_installationNtB2_14AgentInstaller3new(mut a0: *mut struct_141, mut a1: u64, mut a2: u64, mut a3: *mut i64, mut a4: u64, mut a5: *mut i64, mut a6: u64, mut a7: *mut u64)
{
  let mut v1: u64; // d0 | stack - 0xa0
  let mut v2: i64; // tmp_ldxn | x0 | x28 | x8
  let mut v3: *mut struct_12; // x0 | x24
  let mut v4: *mut struct_142; // x0
  let mut v5: i64; // x1 | x27
  let mut v6: u64; // d1
  let mut v7: u64; // q1
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // q0 | stack - 0x98
  let mut v10: u64; // stack - 0x90 | x8
  let mut v11: [u8; 7]; // stack - 0x87
  let mut v12: u8; // stack - 0x80
  let mut v13: u64; // q0 | stack - 0x7f
  let mut v14: [u8; 7]; // stack - 0x77
  let mut v15: u8; // stack - 0x70
  let mut v16: [u8; 7]; // stack - 0x6f
  let mut v17: u8; // stack - 0x68
  let mut v18: [u8; 7]; // stack - 0x67
  
  v2 = *a3;
  *a3 = v2 + 1;
  if (0 <= v2 && (v2 = *a5, *a5 = v2 + 1, 0 <= v2)) {
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v1,a7[1],a7[2],_registry_jsonmacos_,0xd);
    v3 = (*dat_1099fcff8)() as *mut struct_12;
    if (*v3).field_0x10 != 0x1 { // branch-flip
      v8 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v5 = SUB168(v8,8);
      v2 = SUB168(v8,0);
      (*v3).field_0x8 = v5;
      (*v3).field_0x10 = 1;
    }
    else {
      v2 = (*v3).field_0x0;
      v5 = (*v3).field_0x8;
    }
    (*v3).field_0x0 = v2 + 1;
    v14 = SUB167(dat_1096f24c8,9);
    v13 = SUB168(dat_1096f24c8,1);
    v12 = SUB161(dat_1096f24c8,0);
    v18 = SUB167(dat_1096f24d8,9);
    v17 = SUB161(dat_1096f24d8,8);
    v16 = SUB167(dat_1096f24d8,1);
    v15 = SUB161(dat_1096f24d8,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc0,8) as *mut struct_142;
    if v4 != core::ptr::null_mut__ {
      v6 = *a7;
      v7 = a7[1];
      (*v4).field_0x0 = 1;
      (*v4).field_0x8 = 1;
      (*v4).field_0x10 = v6;
      (*v4).field_0x18 = v7;
      *((*v4).field_0x49 as *mut u64) = CONCAT17(v12,v11);
      *(&mut (*v4).field_0x49[8] as *mut u64) = v13;
      (*v4).field_0x20 = a7[2];
      (*v4).field_0x28 = a3;
      (*v4).field_0x30 = a4;
      (*v4).field_0x38 = a5;
      (*v4).field_0x40 = a6;
      (*v4).field_0x48 = 0;
      *(&mut (*v4).field_0x49[0x10] as *mut u64) = CONCAT17(v15,v14);
      *(&mut (*v4).field_0x49[0x18] as *mut u64) = CONCAT17(v17,v16);
      (*v4).field_0x68 = CONCAT71(v18,v17);
      (*v4).field_0x70 = v2;
      (*v4).field_0x80 = 0;
      (*v4).field_0x88 = 0;
      (*v4).field_0x78 = v5;
      (*v4).field_0x90 = 0;
      (*v4).field_0x98 = 0;
      (*v4).field_0xa0 = 8;
      (*v4).field_0xb0 = 0;
      (*v4).field_0xb8 = 0;
      (*v4).field_0xa8 = 0;
      (*a0).field_0x10 = 0;
      (*a0).field_0x18 = 0;
      (*a0).field_0x20 = 0;
      (*a0).field_0x28 = 8;
      (*a0).field_0x38 = 0;
      (*a0).field_0x40 = 0;
      (*a0).field_0x30 = 0;
      (*a0).field_0x48 = v1;
      (*a0).field_0x50 = v9;
      (*a0).field_0x58 = v10;
      (*a0).field_0x60 = 0xffffffffffffffff;
      (*a0).field_0xc0 = 0xffffffff;
      (*a0).field_0xc8 = a1;
      (*a0).field_0xd0 = a2;
      (*a0).field_0xd8 = a3;
      (*a0).field_0xe0 = a4;
      (*a0).field_0xe8 = a5;
      (*a0).field_0xf0 = a6;
      (*a0).field_0xf8 = 0;
      (*a0).field_0x0 = v4 as *mut u64;
      (*a0).field_0x8 = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc0);
  }
  (*(SoftwareBreakpoint(1,0x1036496b0) as *mut *const ()))(); // jump-as-call
  return;
}

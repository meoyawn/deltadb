// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::registry::RegistryClient>::begin_refresh
// Address: 0x10364ae74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client8registryNtB5_14RegistryClient13begin_refresh(mut a0: *mut struct_145, mut a1: *mut ())
{
  let mut v1: i64; // stack - 0x38 | x8
  let mut v2: i64; // stack - 0x38 | tmp_ldxn | x8
  let mut v3: i64; // x9
  let mut v4: [u8; 16]; // q0 | stack - 0x60
  let mut v5: [u8; 16]; // q1 | stack - 0x70
  let mut v6: [u8; 12]; // w1:x0
  let mut v7: i64; // d0 | stack - 0x30 | stack - 0x50
  let mut v8: i64; // q0 | stack - 0x28 | stack - 0x48
  let mut v9: i64; // d0 | stack - 0x30
  let mut v10: i64; // q0 | stack - 0x28
  
  v6 = __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor3now(a1 as i64 + 0xa0);
  *((a1 as i64 + 0x70) as *mut i64) = SUB128(v6,0);
  *((a1 as i64 + 0x78) as *mut i32) = SUB124(v6,8);
  v2 = **((a1 as i64 + 0x80) as *mut *mut i64);
  **((a1 as i64 + 0x80) as *mut *mut i64) = v2 + 1;
  if 0 <= v2 {
    v4 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
    v2 = **((a1 as i64 + 0xa0) as *mut *mut i64);
    **((a1 as i64 + 0xa0) as *mut *mut i64) = v2 + 1;
    if 0 <= v2 {
      v5 = *((a1 as i64 + 0xa0) as *mut [u8; 16]);
      v2 = *((a1 as i64 + 0x18) as *mut i64);
      if *((a1 as i64 + 0x18) as *mut i64) != -1 {
        v2 = *((a1 as i64 + 0x48) as *mut i64);
        if v2 != -1 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v1,(a1 as i64 + 0x48) as *mut i64);
          v7 = v9;
          v8 = v10;
          v2 = v1;
        }
      }
      v3 = *((a1 as i64 + 0xb0) as *mut i64);
      *((*a0).field_0x18 as *mut [u8; 16]) = v4;
      *(&mut (*a0).field_0x18[0x10] as *mut [u8; 16]) = v5;
      (*a0).field_0x0 = v2;
      (*a0).field_0x8 = v7;
      (*a0).field_0x10 = v8;
      (*a0).field_0x38 = v3;
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x10364af2c) as *mut *const ()))(); // jump-as-call
  return;
}

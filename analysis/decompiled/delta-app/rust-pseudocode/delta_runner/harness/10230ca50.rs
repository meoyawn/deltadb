// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::harness::HarnessRegistry>::retry_acp_connection
// Address: 0x10230ca50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs9gzNNEMJy83_12delta_runner7harnessNtB5_15HarnessRegistry20retry_acp_connection(mut a0: *mut struct_16, mut a1: u64, mut a2: u64)
{
  let mut v1: *mut i64; // stack - 0x40 | x0 | x22
  let mut v2: *mut i64; // stack - 0x40 | x0 | x22
  let mut v3: i64; // x8
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: i64; // stack - 0x38 | x1
  
  v4 = __RNvMs0_NtCs9gzNNEMJy83_12delta_runner7harnessNtB5_15HarnessRegistry11acp_harness(a2);
  v5 = SUB168(v4,8);
  v2 = SUB168(v4,0);
  if v2 == core::ptr::null_mut__ {
    (*a0).field_0x0 = 1;
    (*a0).field_0x8 = 0;
    return;
  }
  v1 = v2;
  (**((v5 + 0x28) as *mut *mut *const ()))(a0,v2 as i64 + (*((v5 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a1,a2);
  v3 = *v2;
  *v2 = v3 + -1;
  if v3 + -1 != 0 {
    return;
  }
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL1_NtCsd3o7nXBhynO_6thread6ThreadQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBO_6result6ResultNtNtCs9gzNNEMJy83_12delta_runner18interactive_shells27InteractiveShellEnvironmentNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_E9drop_slowB48_(&mut v1);
  return;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::model_registry::opencode_go_api_key_error_report
// Address: 0x103a9edec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common14model_registry32opencode_go_api_key_error_report(mut a0: *mut struct_16, mut a1: *mut struct_53, mut a2: u64)
{
  let mut v1: u8; // w9
  let mut v2: [u8; 296]; // stack - 0x150
  let mut v3: i64; // x10 | x9
  let mut v4: *mut i64; // x10
  let mut v5: u8; // stack - 0x28
  
  if (*a1).field_0x0 == 4 {
    v1 = (*a1).field_0x50;
    v3 = v1 as u64 - 0x17;
    if v1 <= 0x17 {
      v3 = 0;
    }
    if v3 != 0 { // branch-flip
      if v3 != 1 { // branch-flip
        v3 = (*a1).field_0x60;
        v4 = &mut (*a1).field_0x58[2];
      }
      else {
        v4 = (*a1).field_0x58;
        v3 = (*a1).field_0x60;
      }
      if v3 != 0xb {
        /* kuna: unstructured goto to label_103a9ee7c */ panic!("kuna: unstructured goto to label_103a9ee7c");
      }
    }
    else {
      v4 = (*a1).field_0x51 as *mut u8;
      if v1 != 0xb {
        /* kuna: unstructured goto to label_103a9ee7c */ panic!("kuna: unstructured goto to label_103a9ee7c");
      }
    }
    if *v4 == 0x65646f436e65704f && *((v4 as i64 + 3) as *mut i64) == 0x6f472065646f436e {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(v2,_This_OpenCode_account_does_not_have_a_Go_subscription__,0x36,a2);
      v5 = 0;
      memcpy(a0,v2,0x130);
      return;
    }
  }
// label_103a9ee7c:
  (*a0).field_0x0 = 2;
  (*a0).field_0x8 = 0;
  return;
}

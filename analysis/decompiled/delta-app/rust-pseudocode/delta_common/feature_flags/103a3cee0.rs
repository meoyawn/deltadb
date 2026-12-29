// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::feature_flags::FeatureFlags>::acp_available
// Address: 0x103a3cee0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs5yj3heXl1W2_12delta_common13feature_flagsNtB2_12FeatureFlags13acp_available(mut a0: *mut u8) -> u8
{
  let mut v1: u8; // w19 | w9
  let mut v2: i64; // stack - 0x40 | x8
  let mut v3: u8; // w19 | w9
  let mut v4: i64; // stack - 0x38 | x1
  let mut v5: *mut u8; // stack - 0x30 | x0
  let mut v6: i64; // stack - 0x28 | x8
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&mut v2,0x108299b60,0x10);
  if v2 != 1 { // branch-flip
    v3 = *a0;
    if v4 != -1 && v6 == 1 { // branch-flip
      if *v5 == b'1' {
        v3 = 1;
      }
      v1 = 0;
      if *v5 != b'0' {
        v1 = v3;
      }
    }
    else {
      v1 = v3;
      if v4 == -1 {
        return v3 & 1;
      }
    }
    v3 = v1;
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4,1);
      return v3 & 1;
    }
  }
  else {
    if v4 != -1 && v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4,1);
    }
    v3 = *a0;
  }
  return v3 & 1;
}

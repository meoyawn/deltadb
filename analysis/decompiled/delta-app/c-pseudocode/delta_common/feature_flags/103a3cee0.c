// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::feature_flags::FeatureFlags>::acp_available
// Address: 0x103a3cee0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned char __RNvMNtCs5yj3heXl1W2_12delta_common13feature_flagsNtB2_12FeatureFlags13acp_available(unsigned char *a0)
{
  unsigned char v1; // w19 | w9
  long v2; // stack - 0x40 | x8
  unsigned char v3; // w19 | w9
  long v4; // stack - 0x38 | x1
  char *v5; // stack - 0x30 | x0
  long v6; // stack - 0x28 | x8
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&v2,0x108299b60,0x10);
  if (v2 != 1) { // branch-flip
    v3 = *a0;
    if (v4 != -1 && v6 == 1) { // branch-flip
      if (*v5 == '1')
        v3 = 1;
      v1 = 0;
      if (*v5 != '0')
        v1 = v3;
    }
    else {
      v1 = v3;
      if (v4 == -1) {
        return v3 & 1;
      }
    }
    v3 = v1;
    if (v4) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4,1);
      return v3 & 1;
    }
  }
  else {
    if (v4 != -1 && v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4,1);
    v3 = *a0;
  }
  return v3 & 1;
}

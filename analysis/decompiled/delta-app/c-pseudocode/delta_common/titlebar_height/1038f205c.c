// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::titlebar_height
// Address: 0x1038f205c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

float __RNvCs5yj3heXl1W2_12delta_common15titlebar_height(void)
{
  float v1; // s0 | w8
  
  v1 = (float)__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size() * 1.75;
  if ((int)(((union { float from; unsigned int to; }){ .from = v1 }).to ^ (unsigned int)(((union { float from; int to; }){ .from = v1 }).to >> 0x1f) >> 1) <= 0x42080000)
    v1 = 34.0;
  return v1;
}

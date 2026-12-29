// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::top_overlay_max_height
// Address: 0x1038f22fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

float __RNvCs5yj3heXl1W2_12delta_common22top_overlay_max_height(long a0)
{
  float v1; // s0 | s1 | s8 | w8
  
  v1 = *(float *)(a0 + 0x1b3c);
  v1 = v1 + (float)__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size() * -7.5 + -24.0;
  if ((int)(((union { float from; unsigned int to; }){ .from = v1 }).to ^ (unsigned int)(((union { float from; int to; }){ .from = v1 }).to >> 0x1f) >> 1) <= 0)
    v1 = 0.0;
  return v1;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::legacy_font_sizes
// Address: 0x104a5c860; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings17legacy_font_sizes(struct_76 *a0,unsigned char a1,unsigned char a2)
{
  float v1; // s0
  int v2; // s0
  int v3; // d0
  float v4; // s1
  
  v1 = *(float *)(a1 * 4UL + 0x1086b4c90);
  v4 = *(float *)&"fff?33s?"[a2 * 4UL];
  v2 = (int)((float)dat_1086b32a0 * v1);
  v3 = (int)((float)((unsigned long)dat_1086b32a0 >> 0x20) * v1);
  a0->field_0x0 = CONCAT44((int)((union { unsigned int from; float to; }){ .from = v3 }).to,(int)((union { unsigned int from; float to; }){ .from = v2 }).to);
  a0->field_0x8 = (int)(v1 * 15.0 * v4);
  return;
}

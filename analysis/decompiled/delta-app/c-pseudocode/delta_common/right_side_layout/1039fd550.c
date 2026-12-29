// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::right_side_layout::RightSideLayout>::new
// Address: 0x1039fd550; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCs5yj3heXl1W2_12delta_common17right_side_layoutNtB5_15RightSideLayout3new(struct_169 *a0,unsigned int a1,unsigned int a2,char a3,char a4,unsigned int a5)
{
  unsigned int v1; // s0 | s2 | w10 | w9
  
  if ((int)(a1 ^ (unsigned int)((int)a1 >> 0x1f) >> 1) <= 0x43340000)
    a1 = 0x43340000;
  a0->field_0x2c = a3;
  a0->field_0x31 = a4;
  a0->field_0x32 = a4;
  v1 = 0x44160000;
  if ((int)(a1 ^ (unsigned int)((int)a1 >> 0x1f) >> 1) <= 0x44160000)
    v1 = a1;
  a0->field_0x28 = v1;
  a0->field_0x0 = a5;
  a0->field_0x4 = a2;
  a0->field_0x8 = 0;
  a0->field_0x10 = 0;
  *(unsigned int *)a0->field_0x2d = 0;
  a0->field_0x33 = 2;
  a0->field_0x20 = 2;
  a0->field_0x18 = 0;
  return;
}

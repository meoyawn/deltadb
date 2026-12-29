// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::resize_handle::resize_divider
// Address: 0x103b6f6a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common13resize_handle14resize_divider(void *a0,unsigned long a1,unsigned long a2,unsigned long a3,void *a4)
{
  unsigned long v1 [127]; // stack - 0xaa0
  char v2 [1016]; // stack - 0x570
  unsigned long *v3; // sp | x21
  char v4 [16]; // q0
  unsigned long v5; // q0
  long v6; // stack - 0x6a8 | x8
  long v7; // stack - 0x178 | x8
  
  v3 = v1;
  v1[0] = 0;
  __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v2,0x1097684a8);
  *(unsigned long *)(v7 + 0x1e8) = 0x3f80000000000000;
  *(unsigned long *)(v7 + 0x1f0) = 0x3f80000000000002;
  *(unsigned long *)(v7 + 0x150) = 0;
  v5 = *(unsigned long *)((long)a4 + 0x2c);
  *(unsigned long *)(v7 + 0x158) = *(unsigned long *)((long)a4 + 0x24);
  *(unsigned long *)(v7 + 0x160) = v5;
  v4 = ZEXT816(0);
  *(char (*)[16])(v7 + 0x178) = v4;
  *(char (*)[16])(v7 + 0x188) = v4;
  *(char (*)[16])(v7 + 0x168) = v4;
  if (a3 & 1) { // branch-flip
    v3 = (char *)v2;
    memcpy(v1,v2,0x530);
    *(unsigned long *)(v6 + 0x150) = 0;
    v5 = *(unsigned long *)((long)a4 + 0x3c);
    *(unsigned long *)(v6 + 0x158) = *(unsigned long *)((long)a4 + 0x34);
    *(unsigned long *)(v6 + 0x160) = v5;
    *(unsigned long *)(v6 + 0x178) = 0;
    *(unsigned long *)(v6 + 0x180) = 0;
    *(unsigned long *)(v6 + 0x188) = 0;
    *(unsigned long *)(v6 + 400) = 0;
    *(unsigned long *)(v6 + 0x168) = 0;
    *(unsigned long *)(v6 + 0x170) = 0;
  }
  else {
    __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtB5_18InteractiveElement11group_hoverReNCNCNvNtCs5yj3heXl1W2_12delta_common13resize_handle14resize_divider00EB1v_(v1,v2,a1,a2,a4);
  }
  memcpy(a0,v3,0x530);
  return;
}

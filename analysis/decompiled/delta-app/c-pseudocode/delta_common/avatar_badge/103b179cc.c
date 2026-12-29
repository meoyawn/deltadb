// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::avatar_badge::render_avatar_badge
// Address: 0x103b179cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common12avatar_badge19render_avatar_badge(void *a0,float a1,float a2,void *a3,struct_16 *a4,char (*a5)[16],char (*a6)[16])
{
  float v1; // tmp
  unsigned long v2 [152]; // stack - 0x1530
  char v3 [1016]; // stack - 0xad0
  char v4 [1016]; // stack - 0x1000
  char v5 [200]; // stack - 0xc00
  char v6 [200]; // stack - 0x6d0
  char v7 [104]; // stack - 0xb38
  char v8 [1016]; // stack - 0x5a0
  char v9 [304]; // stack - 0x1a0
  char v10 [104]; // stack - 0x608
  long v11; // x26 | x8
  unsigned long v12; // q0
  int v13; // s9 | w8
  unsigned long v14; // stack - 0x1070
  long v15; // stack - 0x6d8 | stack - 0xc08 | x26
  long v16; // stack - 0x1a8 | stack - 0x6d8 | x23 | x26
  long v17; // stack - 0x1a8 | x23
  
  v14 = 0;
  v2[0] = 0;
  v13 = (int)(a1 * 0.6666667);
  v1 = ((union { unsigned int from; float to; }){ .from = v13 }).to;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v3,0x109765e88);
  v11 = (unsigned long)((union { float from; unsigned int to; }){ .from = v1 * 0.875 }).to << 0x20;
  *(long *)(v16 + 0x1e8) = v11;
  *(long *)(v16 + 0x1f0) = v11;
  memcpy(v4,v3,0x3f8);
  memcpy(v5,v6,0x130);
  *(char *)(v16 + 0x27c) = 4;
  *(unsigned long *)(v16 + 0x130) = 0x461c3c0000000000;
  *(unsigned long *)(v16 + 0x138) = 0x461c3c0000000000;
  *(unsigned long *)(v16 + 0x140) = 0x461c3c0000000000;
  *(unsigned long *)(v16 + 0x148) = 0x461c3c0000000000;
  *(unsigned short *)(v16 + 0x270) = 0x202;
  *(unsigned long *)(v16 + 0x150) = 0;
  v12 = a4->field_0x8;
  *(unsigned long *)(v16 + 0x158) = a4->field_0x0;
  *(unsigned long *)(v16 + 0x160) = v12;
  *(unsigned long *)(v16 + 0x168) = 0;
  *(unsigned long *)(v16 + 0x170) = 0;
  *(unsigned long *)(v16 + 0x178) = 0;
  *(unsigned long *)(v16 + 0x180) = 0;
  *(unsigned long *)(v16 + 0x188) = 0;
  *(unsigned long *)(v16 + 400) = 0;
  v15 = v16;
  ((float *)a3)[0x12] = (v1 / a2) * 0.5;
  ((unsigned int *)a3)[8] = 4;
  *(char (*)[16])((long)a3 + 0x24) = *a5;
  __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v3,a3,0x10975f0c8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v7,v3);
  memcpy(v2,v4,0x530);
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v8,0x109765ea0);
  *(char *)(v17 + 0x275) = 1;
  v11 = (unsigned long)((union { float from; unsigned int to; }){ .from = v1 * -0.1875 }).to << 0x20;
  *(long *)(v17 + 0x1d8) = v11;
  memcpy(v3,v8,0x3f8);
  memcpy(v6,v9,0x130);
  *(long *)(v17 + 0x1d0) = v11;
  v11 = (unsigned long)(unsigned int)v13 << 0x20;
  *(long *)(v17 + 0x1e8) = v11;
  *(long *)(v17 + 0x1f0) = v11;
  *(char *)(v17 + 0x27c) = 4;
  *(unsigned long *)(v17 + 0x130) = 0x461c3c0000000000;
  *(unsigned long *)(v17 + 0x138) = 0x461c3c0000000000;
  *(unsigned long *)(v17 + 0x140) = 0x461c3c0000000000;
  *(unsigned long *)(v17 + 0x148) = 0x461c3c0000000000;
  *(unsigned long *)(v17 + 0x150) = 0;
  *(char (*)[16])(v17 + 0x158) = *a6;
  *(unsigned long *)(v17 + 0x168) = 0;
  *(unsigned long *)(v17 + 0x170) = 0;
  *(unsigned long *)(v17 + 0x178) = 0;
  *(unsigned long *)(v17 + 0x180) = 0;
  *(unsigned long *)(v17 + 0x188) = 0;
  *(unsigned long *)(v17 + 400) = 0;
  v16 = v17;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(v4,v2);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v10,v4);
  memcpy(a0,v3,0x530);
  return;
}

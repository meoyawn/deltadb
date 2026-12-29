// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_details::chips
// Address: 0x100f18c5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app14thread_details5chips(unsigned long a0,long a1,long a2) // return-dupe
{
  char v1 [32]; // stack - 0x1060
  char v2 [1016]; // stack - 0x570
  char v3 [104]; // stack - 0xa8
  long v4; // stack - 0xaa0 | x1 | x20
  char v5 [24]; // stack - 0xac0
  unsigned long v6; // stack - 0x1040
  unsigned int v7; // stack - 0xb20
  unsigned int v8; // stack - 0xae0
  char v9; // stack - 0xaa8
  long v10; // stack - 0xa98 | x8
  unsigned long v11; // stack - 0xa90
  long v12; // stack - 0x178 | x8
  
  v6 = 0;
  if (a2) {
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v2,0x109568708);
    *(unsigned long *)(v12 + 0x1e8) = 0x3f80000000000002;
    *(char *)(v12 + 0x276) = 1;
    *(unsigned long *)(v12 + 0x1b8) = 0x3e80000000000001;
    *(unsigned long *)(v12 + 0x1c0) = 0x3e80000000000001;
    v10 = a1 + a2 * 0x18;
    v11 = 0;
    v4 = a1;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_IB3b_INtNtB3f_9enumerate9EnumerateINtNtNtB2f_5slice4iter4IterNtNtCshxvaOLs88l5_5alloc6string6StringEENCNvNtCs8hsSsqM5tuH_9delta_app14thread_details5chips0ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenNtNtNtCsEUXNfmgVVH_2ui10components4chip4ChipB3H_E0ENvMBM_BJ_3newEEB5q_(v3,&v4);
    memcpy(&v4,v2,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(a0,&v4);
    return;
  }
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v1);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,"NoneSome",4);
  v9 = 0;
  v7 = 2;
  v8 = 7;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,v1,0x1095686f0);
  return;
}

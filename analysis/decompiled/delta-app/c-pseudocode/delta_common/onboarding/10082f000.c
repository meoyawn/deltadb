// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::onboarding::ZedOrganization>::new::<alloc::sync::Arc<str>, alloc::sync::Arc<str>, &str>
// Address: 0x10082f000; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs0_NtCs5yj3heXl1W2_12delta_common10onboardingNtB6_15ZedOrganization3newINtNtCshxvaOLs88l5_5alloc4sync3ArceEB1c_ReECs8hsSsqM5tuH_9delta_app(struct_54 *a0,long *a1,unsigned long a2,long *a3,unsigned long a4,unsigned long a5,unsigned long a6,char a7,char a8)
{
  char v1; // stack - 0x78
  undefined7 v2; // stack - 0x70
  long v3; // tmp_ldxn | x8
  unsigned long v4; // stack - 0x68 | x0 | x1 | x10 | x19 | x22 | x23 | x24 | x26 | x3
  unsigned long v5; // x2
  unsigned long v6; // stack - 0x68 | x0 | x1 | x10 | x19 | x22 | x23 | x24 | x26 | x3
  char v7; // w19
  long *v8; // stack - 0x70 | x0 | x19 | x27
  long *v9; // x20 | x24
  char v10; // stack - 0x94 | w26
  unsigned int v11; // stack - 0x88 | w8
  undefined3 v12; // stack - 0x84
  unsigned int v13; // stack - 0x80 | w8
  undefined3 v14; // stack - 0x7c
  unsigned short v15; // stack - 0x77
  unsigned int v16; // stack - 0x75 | stack - 0x7d | stack - 0x85 | w8
  char v17; // stack - 0x71
  char v18; // stack - 0x69
  undefined7 v19; // stack - 0x68
  char v20; // stack - 0x61
  
  if (0x18 <= a2) { // branch-flip
    if (a2 <= 0xa0) {
      v4 = 0;
      v6 = a2;
      if (0x20 <= a2)
        v6 = 0x20;
      do {
        if (((char *)a1)[v4 + 0x10] != '\n') goto label_10082f17c;
        v4 += 1;
      } while (v6 != v4);
      v4 = v6;
label_10082f17c:
      if (a2 - v4 <= 0x80) {
        if (a2 < v4) {
          v4 = __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a2,a2,0x109508dc0); // return-dupe
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a4,a4,0x109508dc0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v6 = v4;
        do {
          if (a2 == v6) {
            v6 = (a2 - v4) + 0x20;
            v5 = -v4 + 0x20;
            if (v6 < v5) goto label_10082f2fc;
            v8 = (long *)&"                                                                                                                                unknowngit_objects_unavailableissue_codefailure_kind"[-v4];
            v10 = 0x18;
            v4 = a2;
            goto label_10082f084;
          }
          v3 = v6 + 0x10;
          v6 += 1;
        } while (((char *)a1)[v3] == ' ');
      }
    }
    v10 = 0x19;
    v8 = a1;
  }
  else {
    v17 = 0;
    v16 = 0;
    v15 = 0;
    v1 = 0;
    v2 = 0;
    v19 = 0;
    v18 = 0;
    memcpy(&v1,&a1[2],a2);
    v12 = (undefined3)((unsigned int)v16 >> 8);
    ((char *)&v11)[3] = (char)v16;
    v11 = CONCAT13(((char *)&v11)[3],CONCAT21(v15,v1));
    v8 = (long *)CONCAT71(v2,v17);
    v10 = (char)a2;
    v4 = CONCAT71(v19,v18);
label_10082f084:
    v18 = (char)((unsigned long)a1 >> 0x38);
    v2 = SUB87(a1,0);
    v20 = (char)(a2 >> 0x38);
    v19 = (undefined7)a2;
    v1 = 0x19;
    v3 = *a1;
    *a1 = v3 + -1;
    LORelease();
    a2 = v4;
    if (v3 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v2);
    }
  }
  if (0x18 <= a4) { // branch-flip
    if (a4 <= 0xa0) {
      v4 = 0;
      v6 = a4;
      if (0x20 <= a4)
        v6 = 0x20;
      do {
        if (((char *)a3)[v4 + 0x10] != '\n') goto label_10082f1f4;
        v4 += 1;
      } while (v6 != v4);
      v4 = v6;
label_10082f1f4:
      if (a4 - v4 <= 0x80) {
        if (a4 < v4) {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a4,a4,0x109508dc0);
        }
        v6 = v4;
        do {
          if (a4 == v6) {
            v6 = (a4 - v4) + 0x20;
            v5 = -v4 + 0x20;
            if (v6 < v5) goto label_10082f2fc;
            v9 = (long *)&"                                                                                                                                unknowngit_objects_unavailableissue_codefailure_kind"[-v4];
            v4 = 0x18;
            v6 = a4;
            goto label_10082f104;
          }
          v3 = v6 + 0x10;
          v6 += 1;
        } while (((char *)a3)[v3] == ' ');
      }
    }
    v7 = 0x19;
  }
  else {
    v17 = 0;
    v16 = 0;
    v15 = 0;
    v1 = 0;
    v2 = 0;
    v19 = 0;
    v18 = 0;
    memcpy(&v1,&a3[2],a4);
    v14 = (undefined3)((unsigned int)v16 >> 8);
    ((char *)&v13)[3] = (char)v16;
    v13 = CONCAT13(((char *)&v13)[3],CONCAT21(v15,v1));
    v9 = (long *)CONCAT71(v2,v17);
    v4 = a4;
    v6 = CONCAT71(v19,v18);
label_10082f104:
    v7 = (char)v4;
    v18 = (char)((unsigned long)a3 >> 0x38);
    v2 = SUB87(a3,0);
    v20 = (char)(a4 >> 0x38);
    v19 = (undefined7)a4;
    v1 = 0x19;
    v3 = *a3;
    *a3 = v3 + -1;
    LORelease();
    if (v3 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v2);
    }
    a3 = v9;
    a4 = v6;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0->field_0x30,a5,a6);
  a0->field_0x0 = v10;
  *(unsigned int *)a0->field_0x1 = v11;
  ((char *)&v11)[3] = (char)((unsigned int)v11 >> 0x18);
  a0->field_0x4 = CONCAT31(v12,((char *)&v11)[3]);
  a0->field_0x8 = v8;
  a0->field_0x10 = a2;
  a0->field_0x18 = v7;
  *(unsigned int *)a0->field_0x19 = v13;
  a0->field_0x1c = CONCAT31(v14,((char *)&v13)[3]);
  a0->field_0x20 = a3;
  a0->field_0x28 = a4;
  a0->field_0x48 = a7;
  a0->field_0x49 = a8;
  return;
label_10082f2fc:
  v4 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail("\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n                                                                                                                                unknowngit_objects_unavailableissue_codefailure_kind",0xa0,v5,v6,0x109508da8);
  v4 = __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a2,a2,0x109508dc0);
  __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a4,a4,0x109508dc0);
}

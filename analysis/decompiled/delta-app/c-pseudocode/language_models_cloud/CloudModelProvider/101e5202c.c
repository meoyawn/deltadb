// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <language_models_cloud::CloudModelProvider<delta_app::cloud_session::LlmTokenProvider>>::config
// Address: 0x101e5202c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE6configB19_(struct_16 *a0,unsigned long *a1,long a2,void *a3)
{
  void *v1; // x22
  unsigned long v2; // x23
  unsigned char v3; // w22
  long v4; // tmp_ldxn | x8
  unsigned long v5; // x8
  unsigned long *v6; // x1 | x21 | x23 | x26
  long *v7; // x25
  unsigned long *v8; // x21 | x23 | x26
  
  if (a2) {
    a2 <<= 3;
    v3 = ((unsigned char *)a3)[0x38];
    v4 = v3 - 0x17UL;
    if (v3 <= 0x17)
      v4 = 0;
    if (v4) { // branch-flip
      v1 = ((void **)a3)[8];
      v2 = ((unsigned long *)a3)[9];
      v6 = a1;
      if (v4 != 1) { // branch-flip
        do {
          v8 = &v6[1];
          v7 = (long *)*v6;
          if ((v7[0xe] == v2) && (v4 = v7[0xd], !memcmp((void *)(v4 + 0x10),(void *)((long)v1 + 0x10),v2))) {
label_101e5212c:
            v4 = *v7;
            *v7 = v4 + 1;
            if (v4 <= -1) {
              (*(void *)SoftwareBreakpoint(1,0x101e52180))(); // jump-as-call
              return;
            }
            v5 = *a1;
            a0->field_0x0 = 0xffffffffffffffff;
            a0->field_0x8 = v5;
            return;
          }
          a2 -= 8;
          a1 = v8;
          v6 = v8;
        } while (a2);
      }
      else {
        do {
          v8 = &v6[1];
          v7 = (long *)*v6;
          if ((v7[0xe] == v2) && (v4 = v7[0xd], !memcmp((void *)(v4 + 0x10),v1,v2))) goto label_101e5212c;
          a2 -= 8;
          a1 = v8;
          v6 = v8;
        } while (a2);
      }
    }
    else {
      v6 = a1;
      do {
        v8 = &v6[1];
        v7 = (long *)*v6;
        if ((v7[0xe] == (unsigned long)v3) && (v4 = v7[0xd], !memcmp((void *)(v4 + 0x10),(void *)((long)a3 + 0x39),v3))) goto label_101e5212c;
        a2 -= 8;
        a1 = v8;
        v6 = v8;
      } while (a2);
    }
  }
  __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a3); // tail-call
  return;
}

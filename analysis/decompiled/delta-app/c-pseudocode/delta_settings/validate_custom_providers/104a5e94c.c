// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::validate_custom_providers
// Address: 0x104a5e94c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void * __RNvCse8sEpx4w0MC_14delta_settings25validate_custom_providers(void *a0,long a1)
{
  void *v1; // x20
  unsigned long ***v2; // stack - 0x38 | x8
  unsigned long ***v3; // stack - 0x38 | stack - 0x50 | x1 | x8
  unsigned long v4 [2]; // stack - 0x68
  void *v5; // stack - 0x30 | x0 | x19
  unsigned long v6; // stack - 0x58
  void *v7; // stack - 0x30 | stack - 0x48 | x0 | x8
  unsigned long v8; // stack - 0x28 | stack - 0x40 | x9
  void *v9; // stack - 0x30 | x0
  unsigned long v10; // stack - 0x28 | x9
  
  v4[0] = 0;
  v6 = 0;
  if (a1) {
    v1 = &((char *)a0)[a1 * 0x80];
    do {
      v5 = (void *)__RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings8validate(a0);
      if (v5) {
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4); // return-dupe
        return v5;
      }
      __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(&v2,((unsigned long *)a0)[4],((unsigned long *)a0)[5]);
      v5 = v9;
      if (v2 == (unsigned long ***)0xffffffffffffffff) {
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
        return v5;
      }
      v3 = v2;
      v7 = v9;
      v8 = v10;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v2,&v3);
      if (__RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtB7_7set_val9SetValZSTE6insertCse8sEpx4w0MC_14delta_settings(v4,&v2)) {
        v2 = (unsigned long ***)&v3;
        v9 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v5 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093edd30,&v2);
        if (v3)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
        return v5;
      }
      if (v3)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
      a0 = &((char *)a0)[0x80];
    } while (a0 != v1);
  }
  v5 = NULL;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
  return v5;
}

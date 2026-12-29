// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::replicate::TypeRegistry>::register::<thread::ThreadData>
// Address: 0x103b271d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB6_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataECs5yj3heXl1W2_12delta_common(long *a0,void *a1,unsigned long a2) // return-dupe
{
  long v1; // x8
  long *v2; // tmp
  long v3; // x22
  char *v4; // stack - 0x90 | x1 | x21
  char **v5; // sp | stack - 0x70 | x8
  char *v6; // stack - 0x80
  void *v7; // x0
  unsigned long *v8; // x8
  long v9; // x23
  long *v10; // x26
  long *v11; // x26
  long v12; // x27
  unsigned long v13; // stack - 0x88 | x2 | x20
  unsigned long v14; // stack - 0x78
  void *v15; // stack - 0x68
  
  v9 = a0[1];
  v3 = a0[2];
  v12 = v3 * 0x48;
  v11 = (long *)(v9 + 0x38);
  v4 = a1;
  v13 = a2;
  while( true ) {
    if (!v12) {
label_103b272ac:
      if (v3 == *a0) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb9replicate14RegisteredTypeE8grow_oneCs8Xwf1g8Uyxg_8tools_ui(a0);
        v9 = a0[1];
      }
      v8 = (unsigned long *)(v9 + v3 * 0x48);
      *v8 = (unsigned long)a1;
      v8[1] = a2;
      v8[2] = (unsigned long)0x1082a1408;
      v8[3] = 0x12;
      v8[4] = (unsigned long)__RNvYNCINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtBb_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRDNtNtB1T_3any3AnyEL_RNtNtBd_15replica_context14ReplicaContextEE9call_onceCs5yj3heXl1W2_12delta_common;
      v8[5] = (unsigned long)__RNvYNCINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtBb_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesQNtNtBd_15replica_context14ReplicaContextEE9call_onceCs5yj3heXl1W2_12delta_common;
      v8[6] = (unsigned long)__RNvYNCINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtBb_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceCs5yj3heXl1W2_12delta_common;
      v8[7] = dat_1082a13f8;
      v8[8] = dat_1082a1400;
      a0[2] = v3 + 1;
      return;
    }
    if ((v11[-6] == a2) && (v7 = (void *)v11[-7], !memcmp(v7,a1,a2))) {
      if (v11[1] == 0x359d1b76e67df791 && *v11 == -0x289f5ae76389e3cc)
        return;
      v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v5 = &v4;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093ba48a,&v5,0x109766c98);
      goto label_103b272ac;
    }
    v10 = &v11[9];
    v1 = *v11;
    v2 = &v11[1];
    v12 -= 0x48;
    v11 = v10;
    if (*v2 == 0x359d1b76e67df791 && v1 == -0x289f5ae76389e3cc) {
      v6 = "thread::ThreadData";
      v14 = 0x12;
      v5 = &v6;
      v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093ba438,&v5,0x109766c80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
}

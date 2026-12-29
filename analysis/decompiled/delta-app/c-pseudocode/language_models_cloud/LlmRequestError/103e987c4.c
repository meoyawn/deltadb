// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <language_models_cloud::LlmRequestError>::into_completion_error
// Address: 0x103e987c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMCsdzX1M7stki_21language_models_cloudNtB2_15LlmRequestError21into_completion_error(struct_77 *a0,struct_78 *a1,char (*a2)[16],unsigned long a3,unsigned long a4)
{
  char *v1; // x0
  struct_16 *v2; // x0
  unsigned long v3; // q0 | ram 0x1097813e8 | x0
  long v4; // x1 | x8
  unsigned long v5; // x8
  unsigned long v6; // x0 | x22 | x8
  bool v7; // w23
  char v8 [16]; // q0 | ram 0x1082c3200 | ram 0x1082c3210
  
  v6 = a1->field_0x0;
  v4 = 0;
  if (0x8000000000000005 <= v6)
    v4 = v6 + 0x7ffffffffffffffb;
  if (v4) { // branch-flip
    if (v4 != 2) {
label_103e98a64:
      v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsdzX1M7stki_21language_models_cloud15LlmRequestErrorE4fromB1l_(a1);
      a0->field_0x0 = 0x19;
      *(unsigned long *)a0->field_0x8 = v3;
      if (!*(long *)*a2)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*a2)[1],*(long *)*a2,1); // tail-call
      return;
    }
    v6 = a1->field_0x8;
    v3 = ((unsigned long *)*a2)[1];
    *(unsigned long *)a0->field_0x8 = *(unsigned long *)*a2;
    a0->field_0x10 = v3;
    a0->field_0x18 = *(unsigned long *)a2[1];
    v3 = dat_1097813e8;
    *(unsigned long *)a0->field_0x20 = dat_1097813e0;
    a0->field_0x28 = v3;
    a0->field_0x30 = dat_1097813f0;
    a0->field_0x38 = v6;
label_103e98830:
    a0->field_0x0 = 0x15;
  }
  else {
    v5 = v6 ^ 0x8000000000000000;
    if (0 <= (long)v6)
      v5 = 3;
    if (2 <= (long)v5) { // branch-flip
      if (v5 != 3) {
        if (v5 - 4 <= 1) goto label_103e98a64;
        *(char (*)[16])a0->field_0x8 = *a2;
        a0->field_0x18 = *(unsigned long *)a2[1];
        v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorE4fromCsdzX1M7stki_21language_models_cloud(a1);
        v3 = dat_1097813e8;
        *(unsigned long *)a0->field_0x20 = dat_1097813e0;
        a0->field_0x28 = v3;
        a0->field_0x30 = dat_1097813f0;
        a0->field_0x38 = v6;
        goto label_103e98830;
      }
      if (a1->field_0x30 != 0x192) { // branch-flip
        __RNvMs0_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionError16from_http_status(a0,0x1097813e0,(unsigned short)a1->field_0x30,&a1->field_0x18,a4,0xffffffff);
        v7 = 0;
        v4 = *(long *)*a2;
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,1);
        if (!v1) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(unsigned long *)&v1[0x20] = *(unsigned long *)&s_1082c3220[0x69];
        *(unsigned long *)&v1[0x28] = *(unsigned long *)&s_1082c3220[0x71];
        *(unsigned long *)&v1[0x30] = *(unsigned long *)&s_1082c3220[0x79];
        *(unsigned long *)&v1[0x38] = *(unsigned long *)&s_1082c3220[0x81];
        *(unsigned long *)&v1[0x40] = *(unsigned long *)&s_1082c3220[0x89];
        *(unsigned long *)v1 = *(unsigned long *)&s_1082c3220[0x49];
        *(unsigned long *)&v1[8] = *(unsigned long *)&s_1082c3220[0x51];
        *(unsigned long *)&v1[0x10] = *(unsigned long *)&s_1082c3220[0x59];
        *(unsigned long *)&v1[0x18] = *(unsigned long *)&s_1082c3220[0x61];
        v3 = dat_1097813e8;
        a0->field_0x50 = dat_1097813e0;
        a0->field_0x58 = v3;
        a0->field_0x60 = dat_1097813f0;
        a0->field_0x68 = 0x192;
        a0->field_0x10 = 0x48;
        a0->field_0x18 = (unsigned long)v1;
        a0->field_0x20[0] = dat_1082c31f0;
        a0->field_0x20[1] = dat_1082c31f1;
        a0->field_0x20[2] = dat_1082c31f2;
        a0->field_0x20[3] = dat_1082c31f3;
        a0->field_0x20[4] = dat_1082c31f4;
        a0->field_0x20[5] = dat_1082c31f5;
        a0->field_0x20[6] = dat_1082c31f6;
        a0->field_0x20[7] = dat_1082c31f7;
        a0->field_0x28 = dat_1082c31f8;
        a0->field_0x48 = 0xffffffff;
        v7 = 1;
        a0->field_0x0 = 7;
        v4 = *(long *)*a2;
      }
    }
    else {
      if (v5) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v2 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1);
        if (!v2) goto label_103e98aec;
        v2->field_0x0 = *(unsigned long *)&s_1082c3220[0xe6];
        v2->field_0x8 = CONCAT35(s_1082c3220._243_3_,s_1082c3220._238_5_);
        *(unsigned long *)((long)&v2->field_0x8 + 5) = CONCAT53(s_1082c3220._246_5_,s_1082c3220._243_3_);
        v3 = dat_1097813e8;
        a0->field_0x50 = dat_1097813e0;
        a0->field_0x58 = v3;
        a0->field_0x60 = dat_1097813f0;
        a0->field_0x68 = 0;
        a0->field_0x10 = 0x15;
        a0->field_0x18 = (unsigned long)v2;
        v8 = dat_1082c3200;
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e,1);
        if (!v1) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2e);
label_103e98aec:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48);
        }
        *(unsigned long *)v1 = *(unsigned long *)&s_1082c3220[0xb8];
        *(unsigned long *)&v1[8] = *(unsigned long *)&s_1082c3220[0xc0];
        *(unsigned long *)&v1[0x10] = *(unsigned long *)&s_1082c3220[200];
        *(unsigned long *)&v1[0x18] = CONCAT26(*(unsigned short *)&s_1082c3220[0xd6],s_1082c3220._208_6_);
        *(unsigned long *)&v1[0x1e] = CONCAT62(s_1082c3220._216_6_,*(unsigned short *)&s_1082c3220[0xd6]);
        *(unsigned long *)&v1[0x26] = *(unsigned long *)&s_1082c3220[0xde];
        v3 = dat_1097813e8;
        a0->field_0x50 = dat_1097813e0;
        a0->field_0x58 = v3;
        a0->field_0x60 = dat_1097813f0;
        a0->field_0x68 = 0x191;
        a0->field_0x10 = 0x2e;
        a0->field_0x18 = (unsigned long)v1;
        v8 = dat_1082c3210;
      }
      a0->field_0x20[0] = SUB161(v8,0);
      a0->field_0x20[1] = SUB161(v8,1);
      a0->field_0x20[2] = SUB161(v8,2);
      a0->field_0x20[3] = SUB161(v8,3);
      a0->field_0x20[4] = SUB161(v8,4);
      a0->field_0x20[5] = SUB161(v8,5);
      a0->field_0x20[6] = SUB161(v8,6);
      a0->field_0x20[7] = SUB161(v8,7);
      a0->field_0x28 = SUB168(v8,8);
      a0->field_0x48 = 0xffffffff;
      v7 = 1;
      a0->field_0x0 = 3;
      v4 = *(long *)*a2;
    }
    if (v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*a2)[1],v4,1);
    if ((long)v6 < 0) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorECsdzX1M7stki_21language_models_cloud(a1); // tail-call
      return;
    }
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x8,v6,1);
    if ((v7) && (a1->field_0x18)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x20,a1->field_0x18,1); // tail-call
      return;
    }
  }
  return;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_ai::OpenAiModelProvider, openai_subscribed::ChatGptModel>>::config
// Address: 0x102d29448; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE6configB4_(unsigned long *a0,long a1,unsigned long *a2)
{
  char v1; // stack - 0x68 | w27
  char v2; // stack - 0x66 | w28
  char v3; // stack - 0x67 | w8
  unsigned long v4; // d0 | stack - 0xb8
  unsigned long v5; // q1 | stack - 0xa0
  struct_3 *v6; // x0
  long v7; // x21
  long v8; // stack - 0x78 | stack - 0x88 | x22
  void *v9; // x23
  unsigned long v10; // x24
  long v11; // x25
  unsigned long v12; // q0 | stack - 0x70 | x26
  unsigned long v13; // q0 | stack - 0xb0
  unsigned long v14; // d1 | stack - 0xa8
  unsigned long v15; // d0 | stack - 0x98
  unsigned long v16; // q0 | stack - 0x90
  unsigned long v17; // d1 | stack - 0x78 | stack - 0x88 | x22
  void *v18; // q1 | stack - 0x80 | x0
  unsigned long v19; // d0 | stack - 0x78 | stack - 0x88 | x22
  undefined5 v20; // stack - 0x65
  
  v6 = (struct_3 *)__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE3getBO_ECshdRJxU4jLHg_21delta_model_providers(a1 + 0x18,&a2[7]);
  if (!v6) {
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2); // return-dupe, tail-call
    return;
  }
  v11 = v6->field_0x0;
  if (v11 != 6) goto label_102d29590;
  v7 = v6->field_0x8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  a2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8);
  if (!a2)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v4,v7);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v7 + 0x18);
  v8 = *(unsigned long *)(v7 + 0x40);
  if (v8 <= -1) {
    v10 = 0;
label_102d294d0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v8);
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2);
    return;
  }
  v12 = *(unsigned long *)(v7 + 0x48);
  v1 = *(char *)(v7 + 0x50);
  v2 = *(char *)(v7 + 0x52);
  if (v8) { // branch-flip
    v9 = *(void **)(v7 + 0x38);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 1;
    v18 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1);
    if (!v18) goto label_102d294d0;
    v17 = v8;
    memcpy(v18,v9,v8);
    v19 = v8;
  }
  else {
    v17 = 0;
    v18 = (void *)0x1;
    v19 = 0;
  }
  v3 = *(char *)(v7 + 0x51);
  a2[4] = v15;
  a2[5] = v16;
  a2[6] = v17;
  a2[7] = (unsigned long)v18;
  *a2 = v4;
  a2[1] = v13;
  a2[2] = v14;
  a2[3] = v5;
  a2[8] = v19;
  a2[9] = v12;
  a2[10] = CONCAT53(v20,CONCAT12(v2,CONCAT11(v3,v1)));
label_102d29590:
  a0[1] = v11;
  a0[2] = (unsigned long)a2;
  *a0 = 0xffffffffffffffff;
  return;
}

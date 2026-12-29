// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::model_registry::LanguageModelRegistry>::register_provider::<delta_app::model_providers::ModelProviderHandle<delta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProvider>>
// Address: 0x101ead5d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1E_18open_ai_subscribed29OpenAiSubscribedModelProviderEEB1G_(unsigned long a0,char (*a1)[16],struct_20 *a2)
{
  bool v1; // tmp
  undefined8 v2; // stack - 0xa0 | x20
  undefined8 v3; // stack - 0x98 | x21
  char v4 [16]; // q0 | ram 0x1095fc900 | stack - 0xd0
  char v5 [8]; // stack - 0x68
  char (*v6)[16]; // stack - 0x88 | x0
  char v7 [16]; // q0 | stack - 0x60 | stack - 0xb0 | x8
  char v8 [24]; // q1 | stack - 0x50 | stack - 0xa0 | x20 | x21
  long v9; // tmp_ldxn | x8
  char v10 [16]; // d0 | q0
  char v11 [16]; // q1
  char v12 [16]; // q2
  unsigned __int128 v13; // x1:x0
  unsigned long v14; // ram 0x1095fc910 | stack - 0xc0 | x8
  unsigned long v15; // stack - 0x80
  unsigned long v16; // stack - 0x78 | x0 | x22
  unsigned long v17; // stack - 0x70 | x1 | x23
  char v18 [16]; // q0 | stack - 0x60 | stack - 0xb0
  char v19 [16]; // q1 | stack - 0x50
  
  memcpy(&v4,&dat_1095fc900,0x10);
  v14 = dat_1095fc910;
  v13 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common14model_registry21LanguageModelRegistryE7observeNtNtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribed29OpenAiSubscribedModelProviderNCNvXs0_B2d_INtB2f_19ModelProviderHandleB2b_ENtBV_21LanguageModelProvider7observe0EB2h_(a2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
  if (v6) {
    *(unsigned long *)&v10[8] = 1;
    *(unsigned long *)v10 = 1;
    v11 = *a1;
    v12 = a1[1];
    *v6 = *(unsigned __int128 *)v10;
    v6[1] = v11;
    v6[2] = v12;
    v15 = 0x1095fae30;
    v16 = SUB168(v13,0);
    v17 = SUB168(v13,8);
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdNtNtCs5yj3heXl1W2_12delta_common14model_registry18RegisteredProviderE11insert_fullCsf6Ugp14WWaS_9delta_app(v5,a0,v4,&v6);
    memcpy(&v7,&v18,0x10);
    memcpy(&v8,&v19,0x10);
    *(unsigned long *)v7 = SUB168(*(unsigned __int128 *)v18,0);
    v1 = (long *)*(unsigned long *)v7 != NULL;
    if (v1) {
      v9 = *(long *)*(unsigned long *)v7;
      *(long *)*(unsigned long *)v7 = v9 + -1;
      LORelease();
      if (v9 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCseVDtDuS7p7U_14language_model19LanguageModelClientEL_E9drop_slowCs5yj3heXl1W2_12delta_common(v7);
      }
      __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v8);
      v2 = *(unsigned long *)v8;
      if (*(unsigned long *)v8) {
        v3 = *(unsigned long *)&v8[8];
        if (*(void **)*(unsigned long *)&v8[8])
          (**(void **)*(unsigned long *)&v8[8])(*(unsigned long *)v8);
        if (*(long *)(v3 + 8))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,*(long *)(v3 + 8),*(unsigned long *)(v3 + 0x10));
      }
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(a2->field_0x0,a2->field_0x8,a2->field_0xc);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

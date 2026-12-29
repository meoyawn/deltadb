// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::model_registry::LanguageModelRegistry>::register_provider::<delta_app::model_providers::ModelProviderHandle<delta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProvider>>
// Address: 0x101ead5d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1E_18open_ai_subscribed29OpenAiSubscribedModelProviderEEB1G_(mut a0: u64, mut a1: *mut [u8; 16], mut a2: *mut struct_20)
{
  let mut v1: bool; // tmp
  let mut v2: u64; // stack - 0xa0 | x20
  let mut v3: u64; // stack - 0x98 | x21
  let mut v4: [u8; 16]; // q0 | ram 0x1095fc900 | stack - 0xd0
  let mut v5: [u8; 8]; // stack - 0x68
  let mut v6: *mut [u8; 16]; // stack - 0x88 | x0
  let mut v7: [u8; 16]; // q0 | stack - 0x60 | stack - 0xb0 | x8
  let mut v8: [u8; 24]; // q1 | stack - 0x50 | stack - 0xa0 | x20 | x21
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: [u8; 16]; // d0 | q0
  let mut v11: [u8; 16]; // q1
  let mut v12: [u8; 16]; // q2
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: u64; // ram 0x1095fc910 | stack - 0xc0 | x8
  let mut v15: u64; // stack - 0x80
  let mut v16: u64; // stack - 0x78 | x0 | x22
  let mut v17: u64; // stack - 0x70 | x1 | x23
  let mut v18: [u8; 16]; // q0 | stack - 0x60 | stack - 0xb0
  let mut v19: [u8; 16]; // q1 | stack - 0x50
  
  v4._0_16_ = dat_1095fc900;
  v14 = dat_1095fc910;
  v13 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common14model_registry21LanguageModelRegistryE7observeNtNtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribed29OpenAiSubscribedModelProviderNCNvXs0_B2d_INtB2f_19ModelProviderHandleB2b_ENtBV_21LanguageModelProvider7observe0EB2h_(a2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
  if v6 != core::ptr::null_mut__ {
    v10._8_8_ = 1;
    v10._0_8_ = 1;
    v11 = *a1;
    v12 = a1[1];
    *v6 = v10._0_16_;
    v6[1] = v11;
    v6[2] = v12;
    v15 = 0x1095fae30;
    v16 = SUB168(v13,0);
    v17 = SUB168(v13,8);
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdNtNtCs5yj3heXl1W2_12delta_common14model_registry18RegisteredProviderE11insert_fullCsf6Ugp14WWaS_9delta_app(v5,a0,v4,&mut v6);
    v7._0_16_ = v18._0_16_;
    v8._0_16_ = v19._0_16_;
    v7._0_8_ = SUB168(v18._0_16_,0);
    v1 = v7._0_8_ as *mut i64 != core::ptr::null_mut__;
    if v1 {
      v9 = *(v7._0_8_ as *mut i64);
      *(v7._0_8_ as *mut i64) = v9 + -1;
      LORelease();
      if v9 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCseVDtDuS7p7U_14language_model19LanguageModelClientEL_E9drop_slowCs5yj3heXl1W2_12delta_common(v7);
      }
      __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v8);
      v2 = v8._0_8_;
      if v8._0_8_ != 0 {
        v3 = v8._8_8_;
        if *(v8._8_8_ as *mut *mut *const ()) != core::ptr::null_mut__ {
          (**(v8._8_8_ as *mut *mut *const ()))(v8._0_8_);
        }
        if *((v3 + 8) as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,*((v3 + 8) as *mut i64),*((v3 + 0x10) as *mut u64));
        }
      }
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify((*a2).field_0x0,(*a2).field_0x8,(*a2).field_0xc);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

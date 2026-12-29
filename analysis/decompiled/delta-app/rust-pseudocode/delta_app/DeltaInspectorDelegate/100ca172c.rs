// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::DeltaInspectorDelegate>::new
// Address: 0x100ca172c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsh_Cs8hsSsqM5tuH_9delta_appNtB5_22DeltaInspectorDelegate3new(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u64, mut a3: *mut u64, mut a4: *mut [u8; 16], mut a5: *mut [u8; 16], mut a6: u64) -> *mut ()
{
  let mut v1: [u8; 16]; // stack - 0x128
  let mut v2: [u8; 16]; // stack - 0x118
  let mut v3: [u8; 16]; // stack - 0x108
  let mut v4: [u8; 1256]; // stack - 0x1548
  let mut v5: *mut (); // x0 | x19
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: u64; // stack - 0x1060
  let mut v8: [u8; 16]; // q0 | stack - 0xf8
  let mut v9: u64; // stack - 0xe8 | x8
  let mut v10: u64; // d0 | stack - 0xe0
  let mut v11: u64; // q0 | stack - 0xd8
  let mut v12: u64; // d1 | stack - 0xd0
  let mut v13: u64; // q1 | stack - 0xc8
  let mut v14: u64; // d0 | stack - 0xc0
  let mut v15: u64; // q0 | stack - 0xb8
  let mut v16: u64; // d1 | stack - 0xb0
  let mut v17: u64; // q1 | stack - 0xa8
  let mut v18: u64; // d0 | stack - 0xa0
  let mut v19: u64; // q0 | stack - 0x98
  let mut v20: u64; // d1 | stack - 0x90
  let mut v21: u64; // q1 | stack - 0x88
  let mut v22: [u8; 16]; // q1 | stack - 0x80
  let mut v23: u64; // d0 | stack - 0x70
  let mut v24: u64; // q0 | stack - 0x68
  
  v7 = 0;
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCsd3o7nXBhynO_6thread11actor_cache10ActorCacheNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2N_22DeltaInspectorDelegate3new0EB2N_(a6,a0);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCs5yj3heXl1W2_12delta_common14model_registry21LanguageModelRegistryNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB38_22DeltaInspectorDelegate3news_0EB38_(a6,a2);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCsf6Ugp14WWaS_9delta_app16repository_store15RepositoryStoreNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB30_22DeltaInspectorDelegate3news0_0EB30_(a6,a3);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2U_22DeltaInspectorDelegate3news1_0EB2U_(a6,a4);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB32_22DeltaInspectorDelegate3news3_0EB32_(v1,a6,__RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2u_22DeltaInspectorDelegate3news2_0EB2u_(a1 as i64 + 0x10));
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB32_22DeltaInspectorDelegate3news5_0EB32_(v2,a6,__RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2u_22DeltaInspectorDelegate3news4_0EB2u_(a1 as i64 + 0x10));
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB32_22DeltaInspectorDelegate3news7_0EB32_(v3,a6,__RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2u_22DeltaInspectorDelegate3news6_0EB2u_(a1 as i64 + 0x10));
  memcpy(v4,a1,0x1420);
  v10 = *a0;
  v11 = a0[1];
  v12 = a0[2];
  v13 = a0[3];
  v14 = *a2;
  v15 = a2[1];
  v16 = a2[2];
  v17 = a2[3];
  v18 = *a3;
  v19 = a3[1];
  v20 = a3[2];
  v21 = a3[3];
  v22._0_16_ = *a4;
  v23 = *(a4[1] as *mut u64);
  v24 = *(&mut a4[1][8] as *mut u64);
  v8._0_16_ = *a5;
  v9 = *(a5[1] as *mut u64);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14e8,8) as *mut ();
  if v5 != core::ptr::null_mut__ {
    memcpy(v5,v4,0x14e8);
    return v5;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x14e8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::DeltaInspectorDelegate>::new
// Address: 0x100ca172c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void * __RNvMsh_Cs8hsSsqM5tuH_9delta_appNtB5_22DeltaInspectorDelegate3new(unsigned long *a0,void *a1,unsigned long *a2,unsigned long *a3,char (*a4)[16],char (*a5)[16],unsigned long a6)
{
  char v1 [16]; // stack - 0x128
  char v2 [16]; // stack - 0x118
  char v3 [16]; // stack - 0x108
  char v4 [1256]; // stack - 0x1548
  void *v5; // x0 | x19
  unsigned __int128 v6; // x1:x0
  unsigned long v7; // stack - 0x1060
  char v8 [16]; // q0 | stack - 0xf8
  unsigned long v9; // stack - 0xe8 | x8
  unsigned long v10; // d0 | stack - 0xe0
  unsigned long v11; // q0 | stack - 0xd8
  unsigned long v12; // d1 | stack - 0xd0
  unsigned long v13; // q1 | stack - 0xc8
  unsigned long v14; // d0 | stack - 0xc0
  unsigned long v15; // q0 | stack - 0xb8
  unsigned long v16; // d1 | stack - 0xb0
  unsigned long v17; // q1 | stack - 0xa8
  unsigned long v18; // d0 | stack - 0xa0
  unsigned long v19; // q0 | stack - 0x98
  unsigned long v20; // d1 | stack - 0x90
  unsigned long v21; // q1 | stack - 0x88
  char v22 [16]; // q1 | stack - 0x80
  unsigned long v23; // d0 | stack - 0x70
  unsigned long v24; // q0 | stack - 0x68
  
  v7 = 0;
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCsd3o7nXBhynO_6thread11actor_cache10ActorCacheNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2N_22DeltaInspectorDelegate3new0EB2N_(a6,a0);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCs5yj3heXl1W2_12delta_common14model_registry21LanguageModelRegistryNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB38_22DeltaInspectorDelegate3news_0EB38_(a6,a2);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCsf6Ugp14WWaS_9delta_app16repository_store15RepositoryStoreNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB30_22DeltaInspectorDelegate3news0_0EB30_(a6,a3);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  v6 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2U_22DeltaInspectorDelegate3news1_0EB2U_(a6,a4);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6,0),SUB168(v6,8));
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB32_22DeltaInspectorDelegate3news3_0EB32_(v1,a6,__RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2u_22DeltaInspectorDelegate3news2_0EB2u_((long)a1 + 0x10));
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB32_22DeltaInspectorDelegate3news5_0EB32_(v2,a6,__RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2u_22DeltaInspectorDelegate3news4_0EB2u_((long)a1 + 0x10));
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtCscrMt0NIIM4u_9inspector23InspectorDelegateHandleEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB32_22DeltaInspectorDelegate3news7_0EB32_(v3,a6,__RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNvMsh_Cs8hsSsqM5tuH_9delta_appNtB2u_22DeltaInspectorDelegate3news6_0EB2u_((long)a1 + 0x10));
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
  *(unsigned __int128 *)v22 = *a4;
  v23 = *(unsigned long *)a4[1];
  v24 = *(unsigned long *)&a4[1][8];
  *(unsigned __int128 *)v8 = *a5;
  v9 = *(unsigned long *)a5[1];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14e8,8);
  if (v5) {
    memcpy(v5,v4,0x14e8);
    return v5;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x14e8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

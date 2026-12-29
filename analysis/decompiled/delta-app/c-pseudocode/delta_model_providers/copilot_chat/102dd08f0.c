// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::copilot_chat::CopilotChatModelProvider>::new
// Address: 0x102dd08f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider3new(struct_66 *a0,long *a1,unsigned long a2,long *a3)
{
  char v1 [16]; // q1 | stack - 0x1c0
  char v2 [32]; // stack - 0x1e0
  unsigned long v3; // d1 | stack - 0xa0
  char v4 [16]; // d1 | q0 | q1 | ram 0x107e5c7b0 | stack - 0xd8 | x0
  unsigned long v5 [4]; // stack - 0x80
  long v6; // d0 | stack - 0xe0 | x25
  char (*v7)[16]; // x0 | x22
  long v8; // tmp_ldxn | x0 | x8
  void *v9; // x0
  long v10; // x23
  long v11; // stack - 0xe0 | x25
  void *v12; // x27
  unsigned long v13; // q1 | ram 0x109673bb8 | stack - 0x1e8 | x28 | x8
  char v14 [16]; // d0 | q0 | x1:x0
  unsigned __int128 v15; // x1:x0
  void *v16; // stack - 0x210 | x0 | x8
  undefined7 v17; // stack - 0x207
  char v18; // stack - 0x200
  undefined7 v19; // stack - 0x1ff
  char v20; // stack - 0x1f8
  undefined7 v21; // stack - 0x1f7
  char v22; // stack - 0x1f0
  undefined7 v23; // stack - 0x1ef
  char v24; // stack - 0x1e8
  char v25 [16]; // q2 | stack - 0x1b0
  unsigned long v26; // d0 | q1 | stack - 0xc8
  unsigned long v27; // d1 | stack - 0xa0 | stack - 0xc0
  unsigned long v28; // q1 | stack - 0x98 | stack - 0xb8
  char v29 [16]; // q2 | stack - 0x90 | stack - 0xb0
  unsigned long v30; // q1 | stack - 0x98
  char v31 [16]; // q2 | stack - 0x90
  
  v11 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(v1,v11);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
  if (!v7) {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
    (*(void *)SoftwareBreakpoint(1,0x102dd0bb4))(); // jump-as-call, return-dupe
    return;
  }
  *(unsigned long *)&v14[8] = 1;
  *(unsigned long *)v14 = 1;
  *v7 = *(unsigned __int128 *)v14;
  v7[1] = *(unsigned __int128 *)v1;
  v7[2] = *(unsigned __int128 *)v25;
  v8 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(__RNvCse8sEpx4w0MC_14delta_settings7current(v11) + 0x1e0,"copilot_chatgpt-5.6-soloffBasetenOpenAI returned an invalid response.The custom provider returned an invalid response.chatgpt.comOpenAICustom provider is not configuredSettings account was detachedCustom provider is no longer configuredhttps://generativelanguage.googleapis.comGoogle AIopenaigpt-6-astra",0xc);
  if (v8) { // branch-flip
    v10 = *(unsigned long *)(v8 + 0x10);
    if (v10 <= -1) {
      v13 = 0;
label_102dd0988:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,v10);
      goto label_102dd0994;
    }
    if (v10) { // branch-flip
      v12 = *(void **)(v8 + 8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = 1;
      v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1);
      if (!v9) goto label_102dd0988;
      v16 = v9;
      memcpy(v9,v12,v10);
    }
    else {
      v16 = (void *)0x1;
    }
  }
  else {
label_102dd0994:
    v10 = 0xffffffffffffffff;
  }
  *(long *)(v11 + 0x568) = *(long *)(v11 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs93yGRFB9diq_12copilot_chat11CopilotChatECshdRJxU4jLHg_21delta_model_providers(v2,v11 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v3,v2);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v4,v2);
  v8 = *a1;
  *a1 = v8 + 1;
  v6 = v11;
  if ((0 <= v8) && (v8 = *(long *)*v7, *(long *)*v7 = v8 + 1, 0 <= v8)) {
    v5[0] = 0xffffffffffffffff;
    __RNvMs5_Cs93yGRFB9diq_12copilot_chatNtB5_11CopilotChat3new(v1,a1,a2,v7,0x109674038,v5,&v6);
    if (*(unsigned long *)&v4[8] != -1) {
      v8 = *(long *)(*(unsigned long *)&v4[8] + 8);
      *(long *)(*(unsigned long *)&v4[8] + 8) = v8 + -1;
      LORelease();
      if (v8 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v4[8],0x50,8);
      }
    }
    if (*(long *)(v11 + 0x148)) // branch-flip
      v26 = *(unsigned long *)(*(long *)(v11 + 0x140) + *(long *)(v11 + 0x148) * 8 + -8);
    else {
      v26 = 0;
    }
    v27 = v3;
    v28 = v30;
    memcpy(&v29,&v31,0x10);
    memcpy(&v4,&dat_107e5c7b0,0x10);
    v6 = CONCAT44(((unsigned int *)&v6)[1],5);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v11,&v6);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs93yGRFB9diq_12copilot_chat11CopilotChatECshdRJxU4jLHg_21delta_model_providers(&v6,v11 + 0x28,v2,v1);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v11);
    *(unsigned __int128 *)v14 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderE7observeNtCs93yGRFB9diq_12copilot_chat11CopilotChatNCNvMs0_BV_BT_13observe_state0EBX_(a3,&v6);
    v15 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMs0_BV_BT_3news0_0EBX_(a3);
    v13 = dat_109673bb8;
    v19 = (undefined7)((unsigned long)dat_109673ba0 >> 8);
    v18 = (char)dat_109673ba0;
    v21 = (undefined7)((unsigned long)dat_109673ba8 >> 8);
    v20 = (char)dat_109673ba8;
    v23 = (undefined7)((unsigned long)dat_109673bb0 >> 8);
    v22 = (char)dat_109673bb0;
    v24 = (char)dat_109673bb8;
    a0->field_0xa0 = v6;
    a0->field_0xa8 = *(unsigned long *)v4;
    a0->field_0xb0 = *(unsigned long *)&v4[8];
    a0->field_0xb8 = v26;
    a0->field_0x108 = v13;
    a0->field_0x110 = 0x10;
    *(unsigned long *)&a0->field_0xe9[0x10] = CONCAT17(v22,v21);
    *(unsigned long *)&a0->field_0xe9[0x18] = CONCAT17(v24,v23);
    a0->field_0x138 = 0;
    a0->field_0xc0 = a1;
    a0->field_0xc8 = a2;
    a0->field_0xd0 = v7;
    a0->field_0xd8 = 0x109674038;
    a0->field_0x0 = 0xffffffffffffffff;
    a0->field_0x58 = 0xfe;
    a0->field_0x40 = 0xff;
    a0->field_0x30 = 0xff;
    a0->field_0xe0 = 0;
    a0->field_0xe8 = 0;
    *(unsigned long *)a0->field_0xe9 = CONCAT17(v18,v17);
    *(unsigned long *)&a0->field_0xe9[8] = CONCAT17(v20,v19);
    a0->field_0x118 = SUB168(*(unsigned __int128 *)v14,0);
    a0->field_0x120 = SUB168(*(unsigned __int128 *)v14,8);
    a0->field_0x128 = SUB168(v15,0);
    a0->field_0x130 = SUB168(v15,8);
    a0->field_0x18 = v10;
    a0->field_0x20 = v16;
    a0->field_0x28 = v10;
    return;
  }
  (*(void *)SoftwareBreakpoint(1,0x102dd0bb4))();
  return;
}

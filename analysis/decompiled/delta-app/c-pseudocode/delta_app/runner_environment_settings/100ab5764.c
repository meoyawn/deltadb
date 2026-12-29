// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::runner_environment_settings::RunnerEnvironmentSettingsPage>::new
// Address: 0x100ab5764; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app27runner_environment_settingsNtB2_29RunnerEnvironmentSettingsPage3new(char *a0,unsigned long a1,unsigned long a2,long *a3) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x1b8 | stack - 0x1c0 | x1:x0
  char v2 [16]; // q1 | stack - 0x1a8 | stack - 0x1b0
  unsigned long v3; // stack - 0x168
  unsigned char v4 [32]; // stack - 0x2f8 | w8
  long *v5; // d1 | stack - 0x198 | x25 | x8
  unsigned long v6; // stack - 0x1b8
  long v7; // d0 | stack - 0x174 | stack - 0x178
  long v8; // stack - 0x1c0 | x23
  long **v9; // d0 | stack - 0x2d8 | x25
  long *v10; // q0 | stack - 0x2d0 | stack - 0xe8 | x8
  long v11; // d0 | stack - 0x318
  long v12; // stack - 0x170 | tmp_ldxn | x8
  long v13; // d0 | stack - 0x178 | tmp_ldxn | x8
  long v14; // tmp_ldxn | x9
  long v15; // stack - 0x1c0 | tmp_ldxn | x23 | x8
  unsigned long v16; // q0 | stack - 0x310
  unsigned long v17; // d1 | stack - 0x308
  unsigned long v18; // q1 | stack - 0x300
  long *v19; // q0 | stack - 0x2d0 | x8
  unsigned char *v20; // stack - 0x2c8 | x26 | x8
  long v21; // stack - 0x1b0 | x0
  unsigned long v22; // stack - 0x1a8
  unsigned long v23; // q1 | stack - 0x190
  char v24 [16]; // q2 | stack - 0x188
  long v25; // stack - 0x170 | x0 | x8
  unsigned long v26; // stack - 0x168
  unsigned long v27; // d0 | stack - 0x160
  long *v28; // d1 | stack - 0x158 | stack - 0x198
  unsigned long v29; // q1 | stack - 0x150 | stack - 0x190
  char v30 [16]; // q2 | stack - 0x148 | stack - 0x188
  long **v31; // d0 | stack - 0x2d8 | stack - 0xf0 | w8
  unsigned char *v32; // stack - 0x2c8 | stack - 0xe0 | x8
  
  v15 = *a3;
  *(long *)(v15 + 0x568) = *(long *)(v15 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v4,v15 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v6,v4);
  v8 = v15;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v7,&v8);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v9,0x107803821,0xc);
  if (0x19 <= (unsigned char)v31) {
    v12 = *v10;
    *v10 = v12 + -1;
    LORelease();
    if (v12 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v10);
    }
  }
  v31 = v9;
  v10 = v19;
  v32 = v20;
  memcpy(&v9,&v7,0x118);
  if (v21 != -1) {
    v12 = *(long *)(v21 + 8);
    *(long *)(v21 + 8) = v12 + -1;
    LORelease();
    if (v12 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if (*(long *)(v15 + 0x148)) // branch-flip
    v27 = *(unsigned long *)(*(long *)(v15 + 0x140) + *(long *)(v15 + 0x148) * 8 + -8);
  else {
    v27 = 0;
  }
  v28 = v5;
  v29 = v23;
  memcpy(&v30,&v24,0x10);
  v26 = SUB168(dat_106fed610,8);
  v3 = v26;
  v25 = SUB168(dat_106fed610,0);
  v12 = v25;
  v7 = CONCAT44(((unsigned int *)&v7)[1],5);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v15,&v7);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&v11,v15 + 0x28,v4,&v9);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v15);
  *(long *)(v15 + 0x568) = *(long *)(v15 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v4,v15 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v6,v4);
  v8 = v15;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v7,&v8);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v9,0x10780382d,5);
  if (0x19 <= (unsigned char)v31) {
    v13 = *v10;
    *v10 = v13 + -1;
    LORelease();
    if (v13 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v10);
    }
  }
  v31 = v9;
  v10 = v19;
  v32 = v20;
  memcpy(&v9,&v7,0x118);
  if (v21 != -1) {
    v13 = *(long *)(v21 + 8);
    *(long *)(v21 + 8) = v13 + -1;
    LORelease();
    if (v13 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if (*(long *)(v15 + 0x148)) // branch-flip
    v27 = *(unsigned long *)(*(long *)(v15 + 0x140) + *(long *)(v15 + 0x148) * 8 + -8);
  else {
    v27 = 0;
  }
  v28 = v5;
  v29 = v23;
  memcpy(&v30,&v24,0x10);
  v7 = CONCAT44(((unsigned int *)&v7)[1],5);
  v25 = v12;
  v26 = v3;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v15,&v7);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&v8,v15 + 0x28,v4,&v9);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v15);
  v13 = a3[1];
  v12 = a3[2];
  if ((v12 == -1) || (v14 = *(long *)(v12 + 8), *(long *)(v12 + 8) = v14 + 1, 0 <= v14)) {
    v27 = SUB168(*(char (*)[16])&a3[3],8);
    v26 = SUB168(*(char (*)[16])&a3[3],0);
    v4[0] = 0;
    v19 = &v11;
    v9 = &v5;
    v20 = v4;
    v5 = &v7;
    v7 = v13;
    v25 = v12;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&v11,"text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",0x15,&v9,0x109541250);
    if (v4[0] & 1) {
      v5 = &v7;
      v4[0] = 0;
      v19 = &v8;
      v20 = v4;
      v9 = &v5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&v8,"text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",0x15,&v9,0x109541278);
      if (v4[0] & 1) {
        *(unsigned __int128 *)v1 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app27runner_environment_settings29RunnerEnvironmentSettingsPageE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news2_0EBX_(a3);
        __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(*(unsigned __int128 *)v1,0),SUB168(*(unsigned __int128 *)v1,8));
        *(unsigned long *)&a0[0x40] = a1;
        *(unsigned long *)&a0[0x48] = a2;
        *(long *)&a0[0x50] = v11;
        *(unsigned long *)&a0[0x58] = v16;
        *(unsigned long *)&a0[0x60] = v17;
        *(unsigned long *)&a0[0x68] = v18;
        *(unsigned long *)&v1[8] = v6;
        *(unsigned long *)v1 = v8;
        *(unsigned long *)&v2[8] = v22;
        *(unsigned long *)v2 = v21;
        *(char (*)[16])&a0[0x70] = *(unsigned __int128 *)v1;
        *(char (*)[16])&a0[0x80] = *(unsigned __int128 *)v2;
        a0[0xb0] = 0;
        a0[0x10] = 0xff;
        *(unsigned int *)&a0[0x90] = 0;
        a0[0x28] = 0xff;
        *a0 = 0xff;
        if (v25 == -1)
          return;
        v15 = *(long *)(v25 + 8);
        *(long *)(v25 + 8) = v15 + -1;
        LORelease();
        if (v15 != 1)
          return;
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,0x50,8);
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109540f68);
  }
  (*(void *)SoftwareBreakpoint(1,0x100ab5ba8))(); // jump-as-call
  return;
}

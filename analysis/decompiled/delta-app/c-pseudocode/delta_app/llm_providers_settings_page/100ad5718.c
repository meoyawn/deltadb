// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::llm_providers_settings_page::LlmProvidersSettingsPage>::save_open_router_providers
// Address: 0x100ad5718; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_pageNtB4_24LlmProvidersSettingsPage26save_open_router_providers(void *a0,unsigned long a1,unsigned long a2,long *a3)
{
  long v1; // x0 | x28
  char v2 [16]; // q0
  char v3 [16]; // q0 | stack - 0xcc | stack - 0xd0 | x1:x0
  char v4 [16]; // q1 | stack - 0xb8
  unsigned char *v5; // d1 | stack - 0x88 | x1 | x22
  unsigned int v6; // stack - 0xd0
  unsigned char **v7; // stack - 0x210 | x23 | x8
  unsigned char v8 [32]; // stack - 0x230 | w8
  char v9 [296]; // stack - 0x360
  unsigned char *v10; // stack - 0x80 | stack - 0xc8 | x22 | x23
  long v11; // tmp_ldxn | x0 | x1 | x25 | x27 | x8
  long v12; // tmp_ldxn | x0 | x23 | x28 | x8
  unsigned char **v13; // x0 | x23
  unsigned char *v14; // x0 | x25
  long v15; // x0 | x22
  unsigned char *v16; // stack - 0x200 | stack - 0x80 | stack - 0xc0 | x2 | x21 | x24
  long v17; // stack - 0xd0 | x0 | x21
  unsigned char *v18; // stack - 0x208 | stack - 0x88 | stack - 0xc8 | x22 | x23
  char (*v19)[16]; // x22
  unsigned char **v20; // stack - 0x210 | x0 | x23
  bool v21; // w24
  unsigned char *v22; // stack - 0xc0 | x21 | x24
  long v23; // x26
  unsigned long *v24; // x26
  long v25; // x25 | x27
  char v26; // stack - 0x238
  unsigned char *v27; // stack - 0x208 | stack - 0xc8 | x22 | x23 | x9
  unsigned char *v28; // stack - 0x200 | stack - 0xc0 | x21 | x24 | x8
  unsigned long v29; // stack - 0x1f8 | x1 | x22
  unsigned long v30; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | x2 | x21
  unsigned long v31; // stack - 0x1e8
  unsigned long v32; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | x2 | x21
  unsigned long v33; // stack - 0x1d8
  char v34; // stack - 0x1d0
  unsigned short v35; // stack - 0x1c8
  unsigned int v36; // stack - 0xcc
  unsigned char *v37; // stack - 0x78 | stack - 0xc0 | x0 | x21 | x24 | x8
  unsigned long v38; // d0 | stack - 0xb8
  unsigned char *v39; // d1 | stack - 0x88 | stack - 0xb0
  unsigned char *v40; // q1 | stack - 0x80 | stack - 0xa8
  unsigned char *v41; // q1 | stack - 0x80 | x21
  unsigned char *v42; // stack - 0x78 | x8
  
  if (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2),8)) { // branch-flip
    v5 = NULL;
    v7 = &v5;
    v27 = NULL;
    v31 = 0;
    v33 = 0x2c0000002c;
    v34 = 1;
    v35 = 1;
    v28 = (unsigned char *)a2;
    v29 = a1;
    v30 = a2;
    v32 = a2;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1G_3map3MapINtNtNtB1K_3str4iter5SplitcENCNvNtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_page27parse_open_router_providers0EINtNtB1K_6result6ResultNtNtB1K_7convert10InfallibleReEEE9from_iterB3k_(&v6,&v7);
    v18 = v5;
    if (v5) {
      v16 = v41;
      if (v37) {
        v14 = &v10[8];
        v22 = v37;
        do {
          if (*(long *)&v14[-8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v14,*(long *)&v14[-8],1);
          v14 = &v14[0x18];
          v22 = &v22[-1];
        } while (v22);
      }
      if (CONCAT44(v36,v6))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,CONCAT44(v36,v6) * 0x18,8);
label_100ad5a00:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v9,v18,v16,0x109544048);
      v26 = 0;
      v17 = *a3;
      *(long *)(v17 + 0x568) = *(long *)(v17 + 0x568) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(v8,v17 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v8);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v10,v8);
      v36 = (unsigned int)((unsigned long)v17 >> 0x20);
      v6 = (unsigned int)v17;
      __RNvMs3_NtCs5yj3heXl1W2_12delta_common12error_bannerNtB5_11InlineError3new(&v7,v9,&v6);
      if (v37 != (unsigned char *)0xffffffffffffffff) {
        v11 = *(long *)&v37[8];
        *(long *)&v37[8] = v11 + -1;
        LORelease();
        if (v11 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,0x50,8);
        }
      }
      if (*(long *)(v17 + 0x148)) // branch-flip
        v38 = *(unsigned long *)(*(long *)(v17 + 0x140) + *(long *)(v17 + 0x148) * 8 + -8);
      else {
        v38 = 0;
      }
      v39 = v5;
      v40 = v41;
      v37 = SUB168(dat_1078033f0,8);
      v10 = SUB168(dat_1078033f0,0);
      v6 = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v17,&v6);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(&v6,v17 + 0x28,v8,&v7);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v17);
      v19 = (char (*)[16])((long)a0 + 0xc0);
      if (*(int *)*v19) {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v19);
        v11 = ((long *)a0)[0x19];
        if (v11 != -1) {
          v12 = *(long *)(v11 + 8);
          *(long *)(v11 + 8) = v12 + -1;
          LORelease();
          if (v12 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x50,8);
          }
        }
      }
      *(unsigned int *)&v3[4] = v36;
      *(unsigned int *)v3 = v6;
      *(unsigned long *)&v3[8] = (unsigned long)v10;
      *(unsigned long *)&v4[8] = v38;
      *(unsigned long *)v4 = (unsigned long)v37;
      *v19 = *(unsigned __int128 *)v3;
      *(char (*)[16])((long)a0 + 0xd0) = *(unsigned __int128 *)v4;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v17,*(unsigned int *)&a3[1],((unsigned int *)a3)[3]);
      return;
    }
    v20 = (unsigned char **)CONCAT44(v36,v6);
    v16 = v37;
    v18 = v10;
    if (v20 == (unsigned char **)0xffffffffffffffff) goto label_100ad5a00;
  }
  else {
    v16 = NULL;
    v20 = NULL;
    v18 = (unsigned char *)0x8;
  }
  if (*(int *)((long)a0 + 0xc0)) {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((int *)((long)a0 + 0xc0));
    v17 = ((long *)a0)[0x19];
    if (v17 != -1) {
      v11 = *(long *)(v17 + 8);
      *(long *)(v17 + 8) = v11 + -1;
      LORelease();
      if (v11 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
      }
    }
  }
  ((unsigned int *)a0)[0x30] = 0;
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(&v5,v18,v16,0x107803d10,2);
  v17 = *a3;
  v7 = v20;
  v27 = v18;
  v28 = v16;
  __RINvCse8sEpx4w0MC_14delta_settings6updateNCNvMs_NtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_pageNtBK_24LlmProvidersSettingsPage26save_open_router_providerss_0EBM_(&v7,v17);
  v18 = &((unsigned char *)a0)[0x20];
  *(unsigned __int128 *)v3 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v17 + 0x28,*(unsigned int *)v18,((unsigned int *)a0)[9]);
  v13 = SUB168(*(unsigned __int128 *)v3,0);
  if ((v13) && ((**(void **)(SUB168(*(unsigned __int128 *)v3,8) + 0x18))(&v7), v20 = v13, v27 == (unsigned char *)0x9795f14247cbf45f && v7 == (unsigned char **)0xe9c9a6241307bfab)) {
    v16 = v13[0xc];
    if ((v16 != v42) || (v14 = v13[0xb], memcmp(v14,v41,(unsigned long)v16))) {
      v10 = v41;
      v36 = (unsigned int)((unsigned long)v5 >> 0x20);
      v6 = SUB84(v5,0);
      v37 = v42;
      v8[0] = 0;
      v7 = (unsigned char **)&v6;
      v28 = v8;
      v27 = v18;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v17,v18,"text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",0x15,&v7,0x109541408);
      if (!(v8[0] & 1)) {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109540f68);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readpicker::Picker<delta_app::mcp_settings::McpProviderPickerDelegate>picker::Picker<delta_app::command_palette::CommandPaletteDelegate>pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",4,"text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",0x15,0x10953dbc8); // return-dupe
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v11 = CONCAT44(v36,v6);
      if ((v11 != -1) && (v11))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v11,1);
      v21 = 0;
      v12 = __RNvCse8sEpx4w0MC_14delta_settings7current(v17);
      v11 = *(long *)(v12 + 0x88);
    }
    else {
      v21 = 1;
      v12 = __RNvCse8sEpx4w0MC_14delta_settings7current(v17);
      v11 = *(long *)(v12 + 0x88);
    }
    if (v11) { // branch-flip
      v12 = *(long *)(v12 + 0x80);
      v20 = (unsigned char **)(v11 * 0x18);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
      if (!v15) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
      }
      v23 = 0;
      v25 = v11;
      do {
        if (!((long)v20 - v23)) break;
        v25 -= 1;
        v1 = v12 + 0x18;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v7,v12);
        *(unsigned long *)&v2[8] = (unsigned long)v27;
        *(unsigned long *)v2 = (unsigned long)v7;
        *(char (*)[16])(v15 + v23) = *(unsigned __int128 *)v2;
        *(unsigned char **)((char (*)[16])(v15 + v23))[1] = v28;
        v23 += 0x18;
        v12 = v1;
      } while (v25);
      v12 = ((long *)a0)[0x29];
    }
    else {
      v15 = 8;
      v12 = ((long *)a0)[0x29];
    }
    if (v12) {
      v24 = (unsigned long *)(((long *)a0)[0x28] + 8);
      do {
        if (v24[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v24,v24[-1],1);
        v24 = &v24[3];
        v12 -= 1;
      } while (v12);
    }
    if (((long *)a0)[0x27])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)a0)[0x28],((long *)a0)[0x27] * 0x18,8);
    ((long *)a0)[0x27] = v11;
    ((long *)a0)[0x28] = v15;
    ((long *)a0)[0x29] = v11;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v17,*(unsigned int *)&a3[1],((unsigned int *)a3)[3]);
    if ((v21) && (v5))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v5,1);
    return;
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readpicker::Picker<delta_app::mcp_settings::McpProviderPickerDelegate>picker::Picker<delta_app::command_palette::CommandPaletteDelegate>pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",4,"text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",0x15,0x10953dbc8);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
}

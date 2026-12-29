// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::llm_providers_settings_page::LlmProvidersSettingsPage>::sync_open_router_providers
// Address: 0x100ad5c54; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_pageNtB4_24LlmProvidersSettingsPage26sync_open_router_providers(void *a0,long *a1) // return-dupe
{
  long v1; // x0 | x21
  char v2 [16]; // q0 | x1:x0
  char v3 [16]; // q0
  char v4 [16]; // q0
  long **v5; // stack - 0x80 | x8
  long v6; // stack - 0xa8 | x1
  long v7; // stack - 0xb0 | stack - 0xc0 | x20 | x25 | x8
  long *v8; // stack - 0x90 | x8
  unsigned char v9; // stack - 0x81 | w8
  int v10; // stack - 0xd4 | w0 | w21
  long v11; // stack - 0xb0 | stack - 0xc0 | tmp_ldxn | x0 | x20 | x24 | x25 | x8
  long v12; // stack - 0xb8 | x0 | x21 | x23 | x25 | x27
  char (*v13)[16]; // x0 | x21 | x26
  void *v14; // x0
  void *v15; // x1
  unsigned long v16; // x2
  unsigned long *v17; // x19 | x23
  long v18; // stack - 0xb0 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x27
  int *v19; // x20
  long v20; // x22
  unsigned int *v21; // stack - 0x78 | x23
  long v22; // stack - 0xb0 | stack - 0xb8 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26
  char (*v23)[16]; // x0 | x26
  long v24; // stack - 0xd0 | x25 | x27
  long v25; // stack - 0xb0 | x0 | x24 | x27
  long v26; // stack - 0xb0 | stack - 0xc0 | x20 | x24 | x25 | x26 | x28
  long v27; // stack - 0xb8 | x0 | x21 | x23 | x27
  long v28; // stack - 0xb0 | stack - 0xc0 | x20 | x24 | x25 | x26 | x27
  void *v29; // stack - 0xa0
  unsigned long v30; // stack - 0x98 | x8
  unsigned int *v31; // stack - 0x78 | x23 | x9
  unsigned char *v32; // stack - 0x70 | x8
  
  v24 = *a1;
  v11 = __RNvCse8sEpx4w0MC_14delta_settings7current(v24);
  v18 = *(long *)(v11 + 0x88);
  if (v18) { // branch-flip
    v23 = *(char (**)[16])(v11 + 0x80);
    v20 = v18 * 0x18;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
    if (!v12) goto label_100ad60f8;
    v11 = 0;
    v13 = v23;
    v22 = v18;
    do {
      if (!(v20 - v11)) break;
      v22 -= 1;
      v23 = (char (*)[16])(v12 + v11);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v13);
      *(unsigned long *)&v2[8] = (unsigned long)v31;
      *(unsigned long *)v2 = (unsigned long)v5;
      *v23 = *(unsigned __int128 *)v2;
      *(unsigned char **)v23[1] = v32;
      v11 += 0x18;
      v13 = (char (*)[16])&v13[1][8];
    } while (v22);
    v27 = v12;
    v20 = ((long *)a0)[0x28];
    v11 = ((long *)a0)[0x29];
    v7 = v18;
    v28 = v18;
    if (v18 != v11) goto label_100ad5d68;
    v22 = 0;
    v26 = v18;
    do {
      v16 = *(unsigned long *)(v12 + v22 + 0x10);
      v11 = v18;
      if (v16 != *(unsigned long *)(v20 + v22 + 0x10)) goto label_100ad5d68;
      v15 = *(void **)(v20 + v22 + 8);
      v14 = *(void **)(v12 + v22 + 8);
      if (memcmp(v14,v15,v16)) goto label_100ad5d68;
      v22 += 0x18;
      v26 -= 1;
    } while (v26);
  }
  else {
    v7 = 0;
    v27 = 8;
    v28 = 0;
    v11 = ((long *)a0)[0x29];
    if (!v11) goto label_100ad608c;
    v20 = ((long *)a0)[0x28];
label_100ad5d68:
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(&v6,v20,v11,0x107803d10,2);
    v21 = &((unsigned int *)a0)[8];
    *(unsigned __int128 *)v2 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v24 + 0x28,*v21,((unsigned int *)a0)[9]);
    v18 = SUB168(*(unsigned __int128 *)v2,0);
    if ((!v18) || ((**(void **)(SUB168(*(unsigned __int128 *)v2,8) + 0x18))(&v5), v31 != (unsigned int *)0x9795f14247cbf45f || v5 != (long **)0xe9c9a6241307bfab)) {
label_100ad60d4:
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readpicker::Picker<delta_app::mcp_settings::McpProviderPickerDelegate>picker::Picker<delta_app::command_palette::CommandPaletteDelegate>pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",4,"text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",0x15,0x10953dbc8);
label_100ad60f8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
label_100ad6104:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v23);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v21); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v22 = v28;
    v12 = v27;
    if (*(unsigned long *)(v18 + 0x60) != v30) { // branch-flip
      if (v28) { // branch-flip
        v21 = (unsigned int *)(v28 * 0x18);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,8);
        if (!v18) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v21);
        }
        v24 = 0;
        v26 = v22;
        do {
          if (!((long)v21 - v24)) break;
          v26 -= 1;
          v25 = v12 + 0x18;
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v12);
          *(unsigned long *)&v4[8] = (unsigned long)v31;
          *(unsigned long *)v4 = (unsigned long)v5;
          *(char (*)[16])(v18 + v24) = *(unsigned __int128 *)v4;
          *(unsigned char **)((char (*)[16])(v18 + v24))[1] = v32;
          v24 += 0x18;
          v12 = v25;
        } while (v26);
      }
      else {
        v18 = 8;
      }
      if (v11) {
        v17 = (unsigned long *)(v20 + 8);
        do {
          if (v17[-1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v17,v17[-1],1);
          v17 = &v17[3];
          v11 -= 1;
        } while (v11);
      }
      if (((long *)a0)[0x27])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,((long *)a0)[0x27] * 0x18,8);
      ((long *)a0)[0x27] = v22;
      ((long *)a0)[0x28] = v18;
      ((long *)a0)[0x29] = v22;
    }
    else {
      v10 = memcmp(*(void **)(v18 + 0x58),v29,*(unsigned long *)(v18 + 0x60));
      v18 = v28;
      if (v28) {
        v22 = v27;
        v23 = (char (*)[16])(v28 * 0x18);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v23,8);
        if (v12) {
          v26 = 0;
          v25 = v18;
          do {
            if (!((long)v23 - v26)) break;
            v25 -= 1;
            v1 = v22 + 0x18;
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v22);
            *(unsigned long *)&v3[8] = (unsigned long)v31;
            *(unsigned long *)v3 = (unsigned long)v5;
            *(char (*)[16])(v12 + v26) = *(unsigned __int128 *)v3;
            *(unsigned char **)((char (*)[16])(v12 + v26))[1] = v32;
            v26 += 0x18;
            v22 = v1;
          } while (v25);
          goto label_100ad5efc;
        }
        goto label_100ad6104;
      }
      v12 = 8;
label_100ad5efc:
      if (v11) {
        v23 = (char (*)[16])(v20 + 8);
        do {
          if (*(long *)&v23[-1][8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)*v23,*(long *)&v23[-1][8],1);
          v23 = (char (*)[16])&v23[1][8];
          v11 -= 1;
        } while (v11);
      }
      if (((long *)a0)[0x27])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,((long *)a0)[0x27] * 0x18,8);
      ((long *)a0)[0x27] = v18;
      ((long *)a0)[0x28] = v12;
      ((long *)a0)[0x29] = v18;
      if (!v10) {
        v8 = &v7;
        v9 = 0;
        v5 = &v8;
        v32 = &v9;
        v31 = v21;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v24,v21,"text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant call to with_element_state for the same state type and element identity releasedentity has no current windowprose-width-guideYou are the in-app assistant for Delta, an AI coding assistant desktop application.\nThe user asked a question from Delta\'s command palette.\nAnswer how to accomplish what they want using Delta\'s features.\n\nThese are the commands currently available, with their ids and keybindings:\n\n{COMMAND_MANIFEST}\n\nHere\'s a basic introduction about Delta:\n\n{DELTA_101}\n\nReply with one to three short sentences of plain text (no markdown). Mention keybindings when they exist.\nThen, on a final separate line, write `COMMANDS:` followed by a comma-separated list of up to three command ids from the list above that accomplish or are most relevant to the user\'s request, or `COMMANDS: NONE` if none apply.\n{COMMAND_MANIFEST}",0x15,&v5,0x109541430);
        if (!(v9 & 1)) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109540f68);
          goto label_100ad60d4;
        }
        v19 = &((int *)a0)[0x30];
        if (*v19) {
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v19);
          v18 = ((long *)a0)[0x19];
          if (v18 != -1) {
            v11 = *(long *)(v18 + 8);
            *(long *)(v18 + 8) = v11 + -1;
            LORelease();
            if (v11 == 1) {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
            }
          }
        }
        *v19 = 0;
      }
    }
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v6,1);
    if (!v28) goto label_100ad608c;
    v18 = v28;
    v12 = v27;
  }
  v17 = (unsigned long *)(v12 + 8);
  do {
    if (v17[-1])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v17,v17[-1],1);
    v17 = &v17[3];
    v18 -= 1;
  } while (v18);
label_100ad608c:
  if (v7) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v7 * 0x18,8);
    return;
  }
  return;
}

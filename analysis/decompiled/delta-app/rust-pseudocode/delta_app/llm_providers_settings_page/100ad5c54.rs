// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::llm_providers_settings_page::LlmProvidersSettingsPage>::sync_open_router_providers
// Address: 0x100ad5c54; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_pageNtB4_24LlmProvidersSettingsPage26sync_open_router_providers(mut a0: *mut (), mut a1: *mut i64) // return-dupe
{
  let mut v1: i64; // x0 | x21
  let mut v2: [u8; 16]; // q0 | x1:x0
  let mut v3: [u8; 16]; // q0
  let mut v4: [u8; 16]; // q0
  let mut v5: *mut *mut i64; // stack - 0x80 | x8
  let mut v6: i64; // stack - 0xa8 | x1
  let mut v7: i64; // stack - 0xb0 | stack - 0xc0 | x20 | x25 | x8
  let mut v8: *mut i64; // stack - 0x90 | x8
  let mut v9: u8; // stack - 0x81 | w8
  let mut v10: i32; // stack - 0xd4 | w0 | w21
  let mut v11: i64; // stack - 0xb0 | stack - 0xc0 | tmp_ldxn | x0 | x20 | x24 | x25 | x8
  let mut v12: i64; // stack - 0xb8 | x0 | x21 | x23 | x25 | x27
  let mut v13: *mut [u8; 16]; // x0 | x21 | x26
  let mut v14: *mut (); // x0
  let mut v15: *mut (); // x1
  let mut v16: u64; // x2
  let mut v17: *mut u64; // x19 | x23
  let mut v18: i64; // stack - 0xb0 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x27
  let mut v19: *mut i32; // x20
  let mut v20: i64; // x22
  let mut v21: *mut u32; // stack - 0x78 | x23
  let mut v22: i64; // stack - 0xb0 | stack - 0xb8 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26
  let mut v23: *mut [u8; 16]; // x0 | x26
  let mut v24: i64; // stack - 0xd0 | x25 | x27
  let mut v25: i64; // stack - 0xb0 | x0 | x24 | x27
  let mut v26: i64; // stack - 0xb0 | stack - 0xc0 | x20 | x24 | x25 | x26 | x28
  let mut v27: i64; // stack - 0xb8 | x0 | x21 | x23 | x27
  let mut v28: i64; // stack - 0xb0 | stack - 0xc0 | x20 | x24 | x25 | x26 | x27
  let mut v29: *mut (); // stack - 0xa0
  let mut v30: u64; // stack - 0x98 | x8
  let mut v31: *mut u32; // stack - 0x78 | x23 | x9
  let mut v32: *mut u8; // stack - 0x70 | x8
  
  v24 = *a1;
  v11 = __RNvCse8sEpx4w0MC_14delta_settings7current(v24);
  v18 = *((v11 + 0x88) as *mut i64);
  if v18 != 0 { // branch-flip
    v23 = *((v11 + 0x80) as *mut *mut [u8; 16]);
    v20 = v18 * 0x18;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
    if v12 == 0 {
      /* kuna: unstructured goto to label_100ad60f8 */ panic!("kuna: unstructured goto to label_100ad60f8");
    }
    v11 = 0;
    v13 = v23;
    v22 = v18;
    loop {
      if v20 - v11 == 0 {
        break;
      }
      v22 -= 1;
      v23 = (v12 + v11) as *mut [u8; 16];
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v13);
      v2._8_8_ = v31 as u64;
      v2._0_8_ = v5 as u64;
      *v23 = v2._0_16_;
      *(v23[1] as *mut *mut u8) = v32;
      v11 += 0x18;
      v13 = &mut v13[1][8] as *mut [u8; 16];
      if !(v22 != 0) {
        break;
      }
    }
    v27 = v12;
    v20 = *((a0 as i64 + 0x140) as *mut i64);
    v11 = *((a0 as i64 + 0x148) as *mut i64);
    v7 = v18;
    v28 = v18;
    if v18 != v11 {
      /* kuna: unstructured goto to label_100ad5d68 */ panic!("kuna: unstructured goto to label_100ad5d68");
    }
    v22 = 0;
    v26 = v18;
    loop {
      v16 = *((v12 + v22 + 0x10) as *mut u64);
      v11 = v18;
      if v16 != *((v20 + v22 + 0x10) as *mut u64) {
        /* kuna: unstructured goto to label_100ad5d68 */ panic!("kuna: unstructured goto to label_100ad5d68");
      }
      v15 = *((v20 + v22 + 8) as *mut *mut ());
      v14 = *((v12 + v22 + 8) as *mut *mut ());
      if memcmp(v14,v15,v16) != 0 {
        /* kuna: unstructured goto to label_100ad5d68 */ panic!("kuna: unstructured goto to label_100ad5d68");
      }
      v22 += 0x18;
      v26 -= 1;
      if !(v26 != 0) {
        break;
      }
    }
  }
  else {
    v7 = 0;
    v27 = 8;
    v28 = 0;
    v11 = *((a0 as i64 + 0x148) as *mut i64);
    if v11 == 0 {
      /* kuna: unstructured goto to label_100ad608c */ panic!("kuna: unstructured goto to label_100ad608c");
    }
    v20 = *((a0 as i64 + 0x140) as *mut i64);
// label_100ad5d68:
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v6,v20,v11,0x107803d10,2);
    v21 = (a0 as i64 + 0x20) as *mut u32;
    v2._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v24 + 0x28,*v21,*((a0 as i64 + 0x24) as *mut u32));
    v18 = SUB168(v2._0_16_,0);
    if (v18 == 0 || ((**((SUB168(v2._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v5), v31 != 0x9795f14247cbf45f as *mut u32 || v5 != 0xe9c9a6241307bfab as *mut *mut i64)) {
// label_100ad60d4:
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::mcp_settings::McpProviderPickerDelegate_picker::Picker_delta_app::command_palette::CommandPaletteDelegate_pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,4,_text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x15,0x10953dbc8);
// label_100ad60f8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
// label_100ad6104:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v23);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v21); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v22 = v28;
    v12 = v27;
    if *((v18 + 0x60) as *mut u64) != v30 { // branch-flip
      if v28 != 0 { // branch-flip
        v21 = (v28 * 0x18) as *mut u32;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,8);
        if v18 == 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v21);
        }
        v24 = 0;
        v26 = v22;
        loop {
          if v21 as i64 - v24 == 0 {
            break;
          }
          v26 -= 1;
          v25 = v12 + 0x18;
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v12);
          v4._8_8_ = v31 as u64;
          v4._0_8_ = v5 as u64;
          *((v18 + v24) as *mut [u8; 16]) = v4._0_16_;
          *(((v18 + v24) as *mut [u8; 16])[1] as *mut *mut u8) = v32;
          v24 += 0x18;
          v12 = v25;
          if !(v26 != 0) {
            break;
          }
        }
      }
      else {
        v18 = 8;
      }
      if v11 != 0 {
        v17 = (v20 + 8) as *mut u64;
        loop {
          if v17[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v17,v17[-1],1);
          }
          v17 = &mut v17[3];
          v11 -= 1;
          if !(v11 != 0) {
            break;
          }
        }
      }
      if *((a0 as i64 + 0x138) as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,*((a0 as i64 + 0x138) as *mut i64) * 0x18,8);
      }
      *((a0 as i64 + 0x138) as *mut i64) = v22;
      *((a0 as i64 + 0x140) as *mut i64) = v18;
      *((a0 as i64 + 0x148) as *mut i64) = v22;
    }
    else {
      v10 = memcmp(*((v18 + 0x58) as *mut *mut ()),v29,*((v18 + 0x60) as *mut u64));
      v18 = v28;
      if v28 != 0 {
        v22 = v27;
        v23 = (v28 * 0x18) as *mut [u8; 16];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v23,8);
        if v12 != 0 {
          v26 = 0;
          v25 = v18;
          loop {
            if v23 as i64 - v26 == 0 {
              break;
            }
            v25 -= 1;
            v1 = v22 + 0x18;
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v22);
            v3._8_8_ = v31 as u64;
            v3._0_8_ = v5 as u64;
            *((v12 + v26) as *mut [u8; 16]) = v3._0_16_;
            *(((v12 + v26) as *mut [u8; 16])[1] as *mut *mut u8) = v32;
            v26 += 0x18;
            v22 = v1;
            if !(v25 != 0) {
              break;
            }
          }
          /* kuna: unstructured goto to label_100ad5efc */ panic!("kuna: unstructured goto to label_100ad5efc");
        }
        /* kuna: unstructured goto to label_100ad6104 */ panic!("kuna: unstructured goto to label_100ad6104");
      }
      v12 = 8;
// label_100ad5efc:
      if v11 != 0 {
        v23 = (v20 + 8) as *mut [u8; 16];
        loop {
          if *(&mut v23[-1][8] as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*v23 as *mut u64),*(&mut v23[-1][8] as *mut i64),1);
          }
          v23 = &mut v23[1][8] as *mut [u8; 16];
          v11 -= 1;
          if !(v11 != 0) {
            break;
          }
        }
      }
      if *((a0 as i64 + 0x138) as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,*((a0 as i64 + 0x138) as *mut i64) * 0x18,8);
      }
      *((a0 as i64 + 0x138) as *mut i64) = v18;
      *((a0 as i64 + 0x140) as *mut i64) = v12;
      *((a0 as i64 + 0x148) as *mut i64) = v18;
      if v10 == 0 {
        v8 = &mut v7;
        v9 = 0;
        v5 = &mut v8;
        v32 = &mut v9;
        v31 = v21;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v24,v21,_text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x15,&mut v5,0x109541430);
        if v9 & 1 == 0 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109540f68);
          /* kuna: unstructured goto to label_100ad60d4 */ panic!("kuna: unstructured goto to label_100ad60d4");
        }
        v19 = (a0 as i64 + 0xc0) as *mut i32;
        if *v19 != 0 {
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v19);
          v18 = *((a0 as i64 + 200) as *mut i64);
          if v18 != -1 {
            v11 = *((v18 + 8) as *mut i64);
            *((v18 + 8) as *mut i64) = v11 + -1;
            LORelease();
            if v11 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
            }
          }
        }
        *v19 = 0;
      }
    }
    if v6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v6,1);
    }
    if v28 == 0 {
      /* kuna: unstructured goto to label_100ad608c */ panic!("kuna: unstructured goto to label_100ad608c");
    }
    v18 = v28;
    v12 = v27;
  }
  v17 = (v12 + 8) as *mut u64;
  loop {
    if v17[-1] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v17,v17[-1],1);
    }
    v17 = &mut v17[3];
    v18 -= 1;
    if !(v18 != 0) {
      break;
    }
  }
// label_100ad608c:
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v7 * 0x18,8);
    return;
  }
  return;
}

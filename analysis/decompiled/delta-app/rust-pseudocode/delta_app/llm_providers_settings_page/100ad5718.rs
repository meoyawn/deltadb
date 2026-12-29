// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::llm_providers_settings_page::LlmProvidersSettingsPage>::save_open_router_providers
// Address: 0x100ad5718; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_pageNtB4_24LlmProvidersSettingsPage26save_open_router_providers(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut i64)
{
  let mut v1: i64; // x0 | x28
  let mut v2: [u8; 16]; // q0
  let mut v3: [u8; 16]; // q0 | stack - 0xcc | stack - 0xd0 | x1:x0
  let mut v4: [u8; 16]; // q1 | stack - 0xb8
  let mut v5: *mut u8; // d1 | stack - 0x88 | x1 | x22
  let mut v6: u32; // stack - 0xd0
  let mut v7: *mut *mut u8; // stack - 0x210 | x23 | x8
  let mut v8: [u8; 32]; // stack - 0x230 | w8
  let mut v9: [u8; 296]; // stack - 0x360
  let mut v10: *mut u8; // stack - 0x80 | stack - 0xc8 | x22 | x23
  let mut v11: i64; // tmp_ldxn | x0 | x1 | x25 | x27 | x8
  let mut v12: i64; // tmp_ldxn | x0 | x23 | x28 | x8
  let mut v13: *mut *mut u8; // x0 | x23
  let mut v14: *mut u8; // x0 | x25
  let mut v15: i64; // x0 | x22
  let mut v16: *mut u8; // stack - 0x200 | stack - 0x80 | stack - 0xc0 | x2 | x21 | x24
  let mut v17: i64; // stack - 0xd0 | x0 | x21
  let mut v18: *mut u8; // stack - 0x208 | stack - 0x88 | stack - 0xc8 | x22 | x23
  let mut v19: *mut [u8; 16]; // x22
  let mut v20: *mut *mut u8; // stack - 0x210 | x0 | x23
  let mut v21: bool; // w24
  let mut v22: *mut u8; // stack - 0xc0 | x21 | x24
  let mut v23: i64; // x26
  let mut v24: *mut u64; // x26
  let mut v25: i64; // x25 | x27
  let mut v26: u8; // stack - 0x238
  let mut v27: *mut u8; // stack - 0x208 | stack - 0xc8 | x22 | x23 | x9
  let mut v28: *mut u8; // stack - 0x200 | stack - 0xc0 | x21 | x24 | x8
  let mut v29: u64; // stack - 0x1f8 | x1 | x22
  let mut v30: u64; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | x2 | x21
  let mut v31: u64; // stack - 0x1e8
  let mut v32: u64; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | x2 | x21
  let mut v33: u64; // stack - 0x1d8
  let mut v34: u8; // stack - 0x1d0
  let mut v35: u16; // stack - 0x1c8
  let mut v36: u32; // stack - 0xcc
  let mut v37: *mut u8; // stack - 0x78 | stack - 0xc0 | x0 | x21 | x24 | x8
  let mut v38: u64; // d0 | stack - 0xb8
  let mut v39: *mut u8; // d1 | stack - 0x88 | stack - 0xb0
  let mut v40: *mut u8; // q1 | stack - 0x80 | stack - 0xa8
  let mut v41: *mut u8; // q1 | stack - 0x80 | x21
  let mut v42: *mut u8; // stack - 0x78 | x8
  
  if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2),8) != 0 { // branch-flip
    v5 = core::ptr::null_mut__;
    v7 = &mut v5;
    v27 = core::ptr::null_mut__;
    v31 = 0;
    v33 = 0x2c0000002c;
    v34 = 1;
    v35 = 1;
    v28 = a2 as *mut u8;
    v29 = a1;
    v30 = a2;
    v32 = a2;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1G_3map3MapINtNtNtB1K_3str4iter5SplitcENCNvNtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_page27parse_open_router_providers0EINtNtB1K_6result6ResultNtNtB1K_7convert10InfallibleReEEE9from_iterB3k_(&mut v6,&mut v7);
    v18 = v5;
    if v5 != core::ptr::null_mut__ {
      v16 = v41;
      if v37 != core::ptr::null_mut__ {
        v14 = &mut v10[8];
        v22 = v37;
        loop {
          if *(&mut v14[-8] as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v14 as *mut u64),*(&mut v14[-8] as *mut i64),1);
          }
          v14 = &mut v14[0x18];
          v22 = &mut v22[-1];
          if !(v22 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      if CONCAT44(v36,v6) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,CONCAT44(v36,v6) * 0x18,8);
      }
// label_100ad5a00:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v9,v18,v16,0x109544048);
      v26 = 0;
      v17 = *a3;
      *((v17 + 0x568) as *mut i64) = *((v17 + 0x568) as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(v8,v17 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v8);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,v8);
      v36 = ((v17 as u64) >> 0x20) as u32;
      v6 = v17 as u32;
      __RNvMs3_NtCs5yj3heXl1W2_12delta_common12error_bannerNtB5_11InlineError3new(&mut v7,v9,&mut v6);
      if v37 != 0xffffffffffffffff as *mut u8 {
        v11 = *(&mut v37[8] as *mut i64);
        *(&mut v37[8] as *mut i64) = v11 + -1;
        LORelease();
        if v11 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,0x50,8);
        }
      }
      if *((v17 + 0x148) as *mut i64) != 0 { // branch-flip
        v38 = *((*((v17 + 0x140) as *mut i64) + *((v17 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
      }
      else {
        v38 = 0;
      }
      v39 = v5;
      v40 = v41;
      v37 = SUB168(dat_1078033f0,8);
      v10 = SUB168(dat_1078033f0,0);
      v6 = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v17,&mut v6);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(&mut v6,v17 + 0x28,v8,&mut v7);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v17);
      v19 = (a0 as i64 + 0xc0) as *mut [u8; 16];
      if *(*v19 as *mut i32) != 0 {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v19);
        v11 = *((a0 as i64 + 200) as *mut i64);
        if v11 != -1 {
          v12 = *((v11 + 8) as *mut i64);
          *((v11 + 8) as *mut i64) = v12 + -1;
          LORelease();
          if v12 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x50,8);
          }
        }
      }
      v3._4_4_ = v36;
      v3._0_4_ = v6;
      v3._8_8_ = v10 as u64;
      v4._8_8_ = v38;
      v4._0_8_ = v37 as u64;
      *v19 = v3._0_16_;
      *((a0 as i64 + 0xd0) as *mut [u8; 16]) = v4._0_16_;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v17,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      return;
    }
    v20 = CONCAT44(v36,v6) as *mut *mut u8;
    v16 = v37;
    v18 = v10;
    if v20 == 0xffffffffffffffff as *mut *mut u8 {
      /* kuna: unstructured goto to label_100ad5a00 */ panic!("kuna: unstructured goto to label_100ad5a00");
    }
  }
  else {
    v16 = core::ptr::null_mut__;
    v20 = core::ptr::null_mut__;
    v18 = 0x8 as *mut u8;
  }
  if *((a0 as i64 + 0xc0) as *mut i32) != 0 {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((a0 as i64 + 0xc0) as *mut i32);
    v17 = *((a0 as i64 + 200) as *mut i64);
    if v17 != -1 {
      v11 = *((v17 + 8) as *mut i64);
      *((v17 + 8) as *mut i64) = v11 + -1;
      LORelease();
      if v11 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
      }
    }
  }
  *((a0 as i64 + 0xc0) as *mut u32) = 0;
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v5,v18,v16,0x107803d10,2);
  v17 = *a3;
  v7 = v20;
  v27 = v18;
  v28 = v16;
  __RINvCse8sEpx4w0MC_14delta_settings6updateNCNvMs_NtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_pageNtBK_24LlmProvidersSettingsPage26save_open_router_providerss_0EBM_(&mut v7,v17);
  v18 = (a0 as i64 + 0x20) as *mut u8;
  v3._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v17 + 0x28,*(v18 as *mut u32),*((a0 as i64 + 0x24) as *mut u32));
  v13 = SUB168(v3._0_16_,0);
  if (v13 != core::ptr::null_mut__ && ((**((SUB168(v3._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v7), v20 = v13, v27 == 0x9795f14247cbf45f as *mut u8 && v7 == 0xe9c9a6241307bfab as *mut *mut u8)) {
    v16 = v13[0xc];
    if (v16 != v42 || (v14 = v13[0xb], memcmp(v14,v41,v16 as u64) != 0)) {
      v10 = v41;
      v36 = ((v5 as u64) >> 0x20) as u32;
      v6 = SUB84(v5,0);
      v37 = v42;
      v8[0] = 0;
      v7 = &mut v6 as *mut *mut u8;
      v28 = v8;
      v27 = v18;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v17,v18,_text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x15,&mut v7,0x109541408);
      if v8[0] & 1 == 0 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109540f68);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::mcp_settings::McpProviderPickerDelegate_picker::Picker_delta_app::command_palette::CommandPaletteDelegate_pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,4,_text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x15,0x10953dbc8); // return-dupe
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v11 = CONCAT44(v36,v6);
      if (v11 != -1 && (v11 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v11,1);
      }
      v21 = 0;
      v12 = __RNvCse8sEpx4w0MC_14delta_settings7current(v17);
      v11 = *((v12 + 0x88) as *mut i64);
    }
    else {
      v21 = 1;
      v12 = __RNvCse8sEpx4w0MC_14delta_settings7current(v17);
      v11 = *((v12 + 0x88) as *mut i64);
    }
    if v11 != 0 { // branch-flip
      v12 = *((v12 + 0x80) as *mut i64);
      v20 = (v11 * 0x18) as *mut *mut u8;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
      if v15 == 0 {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
      }
      v23 = 0;
      v25 = v11;
      loop {
        if v20 as i64 - v23 == 0 {
          break;
        }
        v25 -= 1;
        v1 = v12 + 0x18;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,v12);
        v2._8_8_ = v27 as u64;
        v2._0_8_ = v7 as u64;
        *((v15 + v23) as *mut [u8; 16]) = v2._0_16_;
        *(((v15 + v23) as *mut [u8; 16])[1] as *mut *mut u8) = v28;
        v23 += 0x18;
        v12 = v1;
        if !(v25 != 0) {
          break;
        }
      }
      v12 = *((a0 as i64 + 0x148) as *mut i64);
    }
    else {
      v15 = 8;
      v12 = *((a0 as i64 + 0x148) as *mut i64);
    }
    if v12 != 0 {
      v24 = (*((a0 as i64 + 0x140) as *mut i64) + 8) as *mut u64;
      loop {
        if v24[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v24,v24[-1],1);
        }
        v24 = &mut v24[3];
        v12 -= 1;
        if !(v12 != 0) {
          break;
        }
      }
    }
    if *((a0 as i64 + 0x138) as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x140) as *mut u64),*((a0 as i64 + 0x138) as *mut i64) * 0x18,8);
    }
    *((a0 as i64 + 0x138) as *mut i64) = v11;
    *((a0 as i64 + 0x140) as *mut i64) = v15;
    *((a0 as i64 + 0x148) as *mut i64) = v11;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v17,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
    if (v21 && (v5 != core::ptr::null_mut__)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v5,1);
    }
    return;
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::mcp_settings::McpProviderPickerDelegate_picker::Picker_delta_app::command_palette::CommandPaletteDelegate_pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,4,_text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x15,0x10953dbc8);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
}

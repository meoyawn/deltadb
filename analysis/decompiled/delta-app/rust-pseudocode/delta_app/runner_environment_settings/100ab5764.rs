// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::runner_environment_settings::RunnerEnvironmentSettingsPage>::new
// Address: 0x100ab5764; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app27runner_environment_settingsNtB2_29RunnerEnvironmentSettingsPage3new(mut a0: *mut u8, mut a1: u64, mut a2: u64, mut a3: *mut i64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x1b8 | stack - 0x1c0 | x1:x0
  let mut v2: [u8; 16]; // q1 | stack - 0x1a8 | stack - 0x1b0
  let mut v3: u64; // stack - 0x168
  let mut v4: [u8; 32]; // stack - 0x2f8 | w8
  let mut v5: *mut i64; // d1 | stack - 0x198 | x25 | x8
  let mut v6: u64; // stack - 0x1b8
  let mut v7: i64; // d0 | stack - 0x174 | stack - 0x178
  let mut v8: i64; // stack - 0x1c0 | x23
  let mut v9: *mut *mut i64; // d0 | stack - 0x2d8 | x25
  let mut v10: *mut i64; // q0 | stack - 0x2d0 | stack - 0xe8 | x8
  let mut v11: i64; // d0 | stack - 0x318
  let mut v12: i64; // stack - 0x170 | tmp_ldxn | x8
  let mut v13: i64; // d0 | stack - 0x178 | tmp_ldxn | x8
  let mut v14: i64; // tmp_ldxn | x9
  let mut v15: i64; // stack - 0x1c0 | tmp_ldxn | x23 | x8
  let mut v16: u64; // q0 | stack - 0x310
  let mut v17: u64; // d1 | stack - 0x308
  let mut v18: u64; // q1 | stack - 0x300
  let mut v19: *mut i64; // q0 | stack - 0x2d0 | x8
  let mut v20: *mut u8; // stack - 0x2c8 | x26 | x8
  let mut v21: i64; // stack - 0x1b0 | x0
  let mut v22: u64; // stack - 0x1a8
  let mut v23: u64; // q1 | stack - 0x190
  let mut v24: [u8; 16]; // q2 | stack - 0x188
  let mut v25: i64; // stack - 0x170 | x0 | x8
  let mut v26: u64; // stack - 0x168
  let mut v27: u64; // d0 | stack - 0x160
  let mut v28: *mut i64; // d1 | stack - 0x158 | stack - 0x198
  let mut v29: u64; // q1 | stack - 0x150 | stack - 0x190
  let mut v30: [u8; 16]; // q2 | stack - 0x148 | stack - 0x188
  let mut v31: *mut *mut i64; // d0 | stack - 0x2d8 | stack - 0xf0 | w8
  let mut v32: *mut u8; // stack - 0x2c8 | stack - 0xe0 | x8
  
  v15 = *a3;
  *((v15 + 0x568) as *mut i64) = *((v15 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v4,v15 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v6,v4);
  v8 = v15;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v7,&mut v8);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x107803821,0xc);
  if 0x19 <= (v31 as u8) {
    v12 = *v10;
    *v10 = v12 + -1;
    LORelease();
    if v12 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v10);
    }
  }
  v31 = v9;
  v10 = v19;
  v32 = v20;
  memcpy(&mut v9,&mut v7,0x118);
  if v21 != -1 {
    v12 = *((v21 + 8) as *mut i64);
    *((v21 + 8) as *mut i64) = v12 + -1;
    LORelease();
    if v12 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if *((v15 + 0x148) as *mut i64) != 0 { // branch-flip
    v27 = *((*((v15 + 0x140) as *mut i64) + *((v15 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v27 = 0;
  }
  v28 = v5;
  v29 = v23;
  v30._0_16_ = v24._0_16_;
  v26 = SUB168(dat_106fed610,8);
  v3 = v26;
  v25 = SUB168(dat_106fed610,0);
  v12 = v25;
  v7 = CONCAT44(v7._4_4_,5);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v15,&mut v7);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v11,v15 + 0x28,v4,&mut v9);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v15);
  *((v15 + 0x568) as *mut i64) = *((v15 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v4,v15 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v6,v4);
  v8 = v15;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v7,&mut v8);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x10780382d,5);
  if 0x19 <= (v31 as u8) {
    v13 = *v10;
    *v10 = v13 + -1;
    LORelease();
    if v13 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v10);
    }
  }
  v31 = v9;
  v10 = v19;
  v32 = v20;
  memcpy(&mut v9,&mut v7,0x118);
  if v21 != -1 {
    v13 = *((v21 + 8) as *mut i64);
    *((v21 + 8) as *mut i64) = v13 + -1;
    LORelease();
    if v13 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if *((v15 + 0x148) as *mut i64) != 0 { // branch-flip
    v27 = *((*((v15 + 0x140) as *mut i64) + *((v15 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v27 = 0;
  }
  v28 = v5;
  v29 = v23;
  v30._0_16_ = v24._0_16_;
  v7 = CONCAT44(v7._4_4_,5);
  v25 = v12;
  v26 = v3;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v15,&mut v7);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v8,v15 + 0x28,v4,&mut v9);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v15);
  v13 = a3[1];
  v12 = a3[2];
  if (v12 == -1 || (v14 = *((v12 + 8) as *mut i64), *((v12 + 8) as *mut i64) = v14 + 1, 0 <= v14)) {
    v27 = SUB168(*(&mut a3[3] as *mut [u8; 16]),8);
    v26 = SUB168(*(&mut a3[3] as *mut [u8; 16]),0);
    v4[0] = 0;
    v19 = &mut v11;
    v9 = &mut v5;
    v20 = v4;
    v5 = &mut v7;
    v7 = v13;
    v25 = v12;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&mut v11,_text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x15,&mut v9,0x109541250);
    if v4[0] & 1 != 0 {
      v5 = &mut v7;
      v4[0] = 0;
      v19 = &mut v8;
      v20 = v4;
      v9 = &mut v5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&mut v8,_text_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x15,&mut v9,0x109541278);
      if v4[0] & 1 != 0 {
        v1._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app27runner_environment_settings29RunnerEnvironmentSettingsPageE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news2_0EBX_(a3);
        __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v1._0_16_,0),SUB168(v1._0_16_,8));
        *(&mut a0[0x40] as *mut u64) = a1;
        *(&mut a0[0x48] as *mut u64) = a2;
        *(&mut a0[0x50] as *mut i64) = v11;
        *(&mut a0[0x58] as *mut u64) = v16;
        *(&mut a0[0x60] as *mut u64) = v17;
        *(&mut a0[0x68] as *mut u64) = v18;
        v1._8_8_ = v6;
        v1._0_8_ = v8;
        v2._8_8_ = v22;
        v2._0_8_ = v21;
        *(&mut a0[0x70] as *mut [u8; 16]) = v1._0_16_;
        *(&mut a0[0x80] as *mut [u8; 16]) = v2._0_16_;
        a0[0xb0] = 0;
        a0[0x10] = 0xff;
        *(&mut a0[0x90] as *mut u32) = 0;
        a0[0x28] = 0xff;
        *a0 = 0xff;
        if v25 == -1 {
          return;
        }
        v15 = *((v25 + 8) as *mut i64);
        *((v25 + 8) as *mut i64) = v15 + -1;
        LORelease();
        if v15 != 1 {
          return;
        }
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,0x50,8);
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109540f68);
  }
  (*(SoftwareBreakpoint(1,0x100ab5ba8) as *mut *const ()))(); // jump-as-call
  return;
}

// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100ab37a8
// Symbol: __RNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB2_14CommandPalette3new
// Demangled: <delta_app::command_palette::CommandPalette>::new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB2_14CommandPalette3new(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: *mut u64, mut a3: *mut u32, mut a4: *mut u32, mut a5: *mut [u8; 16], mut a6: *mut i64, mut a7: *mut i64, mut a8: *mut i64, mut a9: *mut (), mut a10: u8, mut a11: u64, mut a12: *mut u64) // return-dupe
{
  let mut v1: *mut u8; // x19 | x9
  let mut v2: u32; // stack - 0x5958 | w24 | w8
  let mut v3: u32; // stack - 0x17bc | w20
  let mut v4: i64; // x27
  let mut v5: *mut [u8; 16]; // stack - 0x2f60 | stack - 0x5960 | x23 | x27
  let mut v6: [u8; 16]; // q1 | stack - 0x5878 | stack - 0x5880 | x1:x0
  let mut v7: [u8; 16]; // q2 | stack - 0x107 | stack - 0x4391 | stack - 0x4398
  let mut v8: [u8; 15]; // stack - 0x4388 | stack - 0xf7
  let mut v9: [u8; 16]; // q2 | stack - 0x1748 | stack - 0x1780
  let mut v10: [u8; 16]; // q0 | stack - 0x1770 | stack - 0x1774 | stack - 0x1778
  let mut v11: [u8; 16]; // q1 | stack - 0x1760 | stack - 0x1768
  let mut v12: *mut u64; // stack + 0x18 | stack - 0x5978 | x22 | x8
  let mut v13: *mut [u8; 16]; // stack - 0x2f58 | stack - 0x2f60 | stack - 0x5960 | x1 | x20 | x23 | x27 | x28 | x8 | x9
  let mut v14: i64; // stack - 0x5918 | x8
  let mut v15: i64; // stack - 0x58e8 | x9
  let mut v16: i64; // d0 | stack - 0x43f0
  let mut v17: i64; // d0 | stack - 0x58b0 | x9
  let mut v18: *mut [u8; 16]; // stack - 0x58b8 | x20 | x3
  let mut v19: u64; // stack - 0x5880
  let mut v20: [u8; 17]; // stack - 0x81
  let mut v21: u32; // stack - 0x1778
  let mut v22: *mut [u8; 16]; // stack - 0x43a0 | x19 | x21 | x23 | x24 | x8 | x9
  let mut v23: i64; // stack - 0x5868 | stack - 0x5998 | x0 | x9
  let mut v24: [u8; 16]; // q1 | stack - 0x5858
  let mut v25: u64; // d0 | d1 | stack - 0x1798
  let mut v26: [u8; 32]; // stack - 0x340
  let mut v27: u64; // stack - 0x2f30 | x8
  let mut v28: u64; // d0 | stack - 0x17c0 | stack - 0x5938 | x19 | x25 | x8
  let mut v29: [u8; 2000]; // stack - 0x5840
  let mut v30: [u16; 4]; // stack - 0x2f28
  let mut v31: *mut [u8; 16]; // stack - 0x4390 | x1 | x20 | x21 | x27 | x8
  let mut v32: i64; // stack - 0x1770 | x19 | x24
  let mut v33: [u8; 32]; // stack - 0x2f80
  let mut v34: i64; // q0 | stack - 0x17b8 | x0
  let mut v35: [u8; 312]; // stack - 0x320
  let mut v36: *mut [u8; 16]; // stack - 0x2f40 | stack - 0x2f50 | x0 | x20 | x8
  let mut v37: *mut u64; // x0 | x10 | x19
  let mut v38: *mut [u8; 16]; // stack - 0x5920 | x0 | x8
  let mut v39: *mut [u8; 16]; // stack - 0x1788 | x0 | x19
  let mut v40: *mut [u8; 16]; // x0 | x20
  let mut v41: *mut i64; // stack - 0x17c0 | stack - 0x5938 | stack - 0x5950 | x0 | x19 | x21 | x23 | x25 | x5 | x8
  let mut v42: *mut [u8; 16]; // stack - 0x2f60 | stack - 0x4390 | x0 | x1 | x20 | x21 | x27 | x9
  let mut v43: *mut (); // stack + 0x0 | x1 | x27
  let mut v44: *mut [u8; 16]; // stack - 0x2f60 | stack - 0x58b8 | x21 | x24 | x28 | x3
  let mut v45: *mut i64; // stack - 0x17c0 | stack - 0x5938 | x19 | x25 | x8
  let mut v46: u64; // x11 | x12 | x8 | x9
  let mut v47: u64; // x25 | x8
  let mut v48: u8; // b8 | d8 | h8 | s8 | w9
  let mut v49: *mut u8; // stack - 0x5920 | x19 | x9
  let mut v50: u64; // d0 | x11 | x23 | x8 | x9
  let mut v51: i64; // stack - 0x1768 | stack - 0x1790 | stack - 0x4398 | tmp_ldxn | x0 | x1 | x10 | x19 | x20 | x22 | x8
  let mut v52: *mut u64; // x0 | x10 | x19
  let mut v53: *mut u64; // x10
  let mut v54: u8; // w11
  let mut v55: u8; // stack - 0x8e | w11 | w21
  let mut v56: i64; // stack - 0x1770 | stack - 0x5940 | x11 | x24
  let mut v57: u64; // x11 | x12 | x24 | x9
  let mut v58: *mut u8; // stack - 0x5920 | x19 | x9
  let mut v59: *mut u8; // stack - 0x5920 | x19 | x28 | x9
  let mut v60: *mut [u8; 16]; // stack - 0x2f40 | stack - 0x2f48 | stack - 0x2f58 | stack - 0x43a0 | x0 | x19 | x20 | x23 | x24 | x27 | x8 | x9
  let mut v61: *mut u64; // x19
  let mut v62: *mut [u8; 16]; // stack - 0x168 | stack - 0x2f58 | stack - 0x2f60 | stack - 0x5948 | x0 | x20 | x27 | x8
  let mut v63: *mut [u8; 16]; // stack - 0x2f50 | stack - 0x4390 | stack - 0x43a0 | x21 | x24 | x3
  let mut v64: u64; // stack - 0x5870 | x1 | x20 | x21 | x27
  let mut v65: u8; // stack - 0x160 | stack - 0x59a4 | w23 | w8
  let mut v66: *mut *const (); // pc | x23
  let mut v67: *mut u8; // x23 | x8
  let mut v68: *mut *mut [u8; 16]; // x19 | x24
  let mut v69: i64; // stack - 0x1770 | x19 | x22 | x27 | x28
  let mut v70: i64; // x0 | x22 | x28
  let mut v71: [u8; 16]; // d0 | q0 | q1 | ram 0x10953fbd8 | stack - 0x4391 | x1:x0
  let mut v72: [u8; 16]; // d0 | q0
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: [u8; 16]; // d0 | q0
  let mut v75: u64; // d9 | stack - 0x5878 | x0 | x1 | x19 | x22
  let mut v76: u32; // stack - 0x5990 | w8
  let mut v77: u8; // stack - 0x598c | w8 | w9
  let mut v78: *mut i64; // stack - 0x5960 | x10 | x26 | x6
  let mut v79: *mut i64; // stack - 0x5958 | x19 | x7
  let mut v80: *mut [u8; 16]; // stack - 0x168 | stack - 0x2f60 | stack - 0x5948 | x20 | x4 | x8
  let mut v81: u64; // stack - 0x1778 | stack - 0x2f30 | stack - 0x5930 | x8
  let mut v82: u64; // stack + 0x10 | stack - 0x5928 | x10 | x2
  let mut v83: i64; // stack - 0x5910 | x10
  let mut v84: i64; // stack - 0x58e0 | x9
  let mut v85: i64; // q0 | stack - 0x58a8 | x9
  let mut v86: [u8; 16]; // q1 | stack - 0x58a0
  let mut v87: [u8; 16]; // q0 | stack - 0x5890
  let mut v88: u64; // stack - 0x5878 | x0
  let mut v89: u64; // stack - 0x5870 | x1 | x8
  let mut v90: i64; // stack - 0x5860 | stack - 0x59a0 | x1 | x8
  let mut v91: *mut [u8; 16]; // stack - 0x5848 | x8
  let mut v92: u64; // stack - 0x5070
  let mut v93: u64; // q0 | stack - 0x43e8
  let mut v94: u64; // d0 | d1 | stack - 0x43e0
  let mut v95: [u8; 7]; // stack - 0x43d8
  let mut v96: u8; // stack - 0x43d1
  let mut v97: [u8; 7]; // stack - 0x43d0
  let mut v98: *mut [u8; 16]; // stack - 0x4390 | stack - 0x43b0 | x8
  let mut v99: [u8; 7]; // stack - 0x4398
  let mut v100: u8; // stack - 0x4391
  let mut v101: [u8; 7]; // stack - 0x4388
  let mut v102: u8; // stack - 0x4381
  let mut v103: [u8; 15]; // stack - 0x4380
  let mut v104: *mut [u8; 16]; // stack - 0x2f48 | stack - 0x2f58 | stack - 0x2f60 | x27 | x8 | x9
  let mut v105: *mut [u8; 16]; // stack - 0x2f40 | stack - 0x2f50 | stack - 0x2f60 | x10 | x21 | x8 | x9
  let mut v106: *mut [u8; 16]; // stack - 0x2f48 | stack - 0x2f58 | stack - 0x43a0 | x0 | x10 | x19 | x23 | x8 | x9
  let mut v107: *mut *mut [u8; 16]; // stack - 0x2f38 | x1 | x10 | x8 | x9
  let mut v108: u64; // stack - 0x2f20
  let mut v109: u64; // stack - 0x1828
  let mut v110: u64; // stack - 0x1820
  let mut v111: [u8; 16]; // q0 | stack - 0x17b0 | x0
  let mut v112: i64; // q0 | q1 | stack - 0x1790 | x0
  let mut v113: *mut [u8; 16]; // stack - 0x1788 | x19 | x8
  let mut v114: u64; // stack - 0x1780
  let mut v115: u32; // stack - 0x1774
  let mut v116: i64; // stack - 0x1768 | stack - 0x4398 | x0 | x20
  let mut v117: u64; // d0 | stack - 0x1760
  let mut v118: u64; // d1 | stack - 0x1758 | stack - 0x1798
  let mut v119: i64; // q1 | stack - 0x1750 | stack - 0x1790
  let mut v120: u64; // d0 | stack - 0x1798 | stack - 0x358
  let mut v121: i64; // q0 | stack - 0x1790 | stack - 0x350
  let mut v122: *mut [u8; 16]; // stack - 0x1788 | stack - 0x348 | x8
  let mut v123: u64; // stack - 0x1e8
  let mut v124: u64; // stack - 0x1c8
  let mut v125: u64; // stack - 0x1c0
  let mut v126: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x1b8 | stack - 0xa0
  let mut v127: u64; // stack - 0x1a8
  let mut v128: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x1b8 | stack - 0xa0
  let mut v129: u64; // stack - 0x190
  let mut v130: u64; // d1 | ram 0x106fe71c0 | stack - 0x188
  let mut v131: u64; // q1 | ram 0x106fe71c8 | stack - 0x180
  let mut v132: *mut [u8; 16]; // stack - 0x168 | stack - 0x2f60 | stack - 0x5948 | x20 | x8
  let mut v133: u8; // stack - 0x160 | stack - 0x59a4 | w23 | w8
  let mut v134: i64; // d0 | stack - 0x15f | stack - 0x43f0
  let mut v135: u64; // q0 | stack - 0x157 | stack - 0x43e8
  let mut v136: u64; // d1 | stack - 0x14f | stack - 0x43e0
  let mut v137: [u8; 7]; // stack - 0x147 | stack - 0x43d8
  let mut v138: u8; // stack - 0x140 | stack - 0x43d1
  let mut v139: [u8; 7]; // stack - 0x13f | stack - 0x43d0
  let mut v140: u64; // d1 | stack - 0x138
  let mut v141: u64; // q1 | stack - 0x130
  let mut v142: u64; // d2 | stack - 0x128
  let mut v143: u64; // q2 | stack - 0x120
  let mut v144: u8; // stack - 0x118
  let mut v145: u8; // stack - 0x108
  let mut v146: u8; // stack - 0x4381 | stack - 0xe8
  let mut v147: [u8; 15]; // stack - 0x4380 | stack - 0xe7
  let mut v148: *mut [u8; 16]; // stack - 0xd8 | x0 | x19
  let mut v149: i64; // stack - 0x5868 | stack - 0x5998 | stack - 0xd0 | x9
  let mut v150: i64; // stack - 0x5860 | stack - 0x59a0 | stack - 0xc8 | x8
  let mut v151: *mut [u8; 16]; // stack - 0xc0 | x0 | x20
  let mut v152: *mut [u8; 16]; // stack - 0xb8 | x0 | x21
  let mut v153: *mut u64; // stack - 0xb0 | x0 | x24
  let mut v154: *mut [u8; 16]; // stack - 0x5920 | stack - 0xa8 | x0 | x8
  let mut v155: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x1b8 | stack - 0xa0
  let mut v156: u16; // stack - 0x90
  let mut v157: u8; // stack - 0x8e | w11 | w21
  let mut v158: u8; // stack - 0x8d
  
  v12 = a12;
  v92 = 0;
  v45 = *a12 as *mut i64;
  v3 = *a3;
  v42 = ((a3[1] as u32) as u64) as *mut [u8; 16];
  v71._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v42);
  v70 = SUB168(v71._0_16_,0);
  v80 = a5;
  v79 = a8;
  if (v70 != 0 && ((**((SUB168(v71._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v104 == 0x22a9e62a4aef519b as *mut [u8; 16] && v13 == 0x24dcddb6fbfbadb6 as *mut [u8; 16])) {
    if *((v70 + 0x10) as *mut i64) != 3 { // branch-flip
      v77 = 0;
    }
    else {
      v77 = *((v70 + 0x490) as *mut u8);
    }
    v71._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v42);
    if (SUB168(v71._0_16_,0) == 0 || ((**((SUB168(v71._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v104 != 0x22a9e62a4aef519b as *mut [u8; 16] || v13 != 0x24dcddb6fbfbadb6 as *mut [u8; 16])) {
      /* kuna: unstructured goto to label_100ab4bf8 */ panic!("kuna: unstructured goto to label_100ab4bf8");
    }
    v76 = *((SUB168(v71._0_16_,0) + 0x491) as *mut u8) as u32;
    v3 = *(*a5 as *mut u32);
    v42 = (*((*a5 as i64 + 4) as *mut u32) as u64) as *mut [u8; 16];
    v71._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v42);
    if (SUB168(v71._0_16_,0) != 0 && ((**((SUB168(v71._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v104 == 0x9a1e3d6f56bb0f9b as *mut [u8; 16] && v13 == 0xb928a51cb515415 as *mut [u8; 16])) {
      __RNvMs1_NtCsf6Ugp14WWaS_9delta_app16repository_storeNtB5_15RepositoryStore20known_repository_ids(&mut v14,SUB168(v71._0_16_,0));
      v71._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v3,v42);
      v60 = SUB168(v71._0_16_,0);
      if (v60 != core::ptr::null_mut__ && ((**((SUB168(v71._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v104 == 0x9a1e3d6f56bb0f9b as *mut [u8; 16] && v13 == 0xb928a51cb515415 as *mut [u8; 16])) {
        __RNvMs1_NtCsf6Ugp14WWaS_9delta_app16repository_storeNtB5_15RepositoryStore14repository_ids(&mut v13,v60);
        v36 = v60;
        __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdB15_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_B15_EE9from_iterINtNtNtB26_8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB15_ENCNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB4K_14CommandPalette3new0EEB4M_(&mut v15,&mut v13);
        v18 = &mut v15 as *mut [u8; 16];
        v71._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],*a4,a4[1]);
        v60 = SUB168(v71._0_16_,0);
        v78 = a7;
        if (v60 != core::ptr::null_mut__ && ((**((SUB168(v71._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v104 == 0xc9d60661509f9b0 as *mut [u8; 16] && v13 == 0x82fccbc2fbb14205 as *mut [u8; 16])) {
          a7 = &mut v16;
          v62 = *(v60[0x21] as *mut *mut [u8; 16]);
          v63 = *((v60[0x21] as i64 + 8) as *mut *mut [u8; 16]);
          v44 = v18;
          v71._0_16_ = (*dat_1099fcff8)(__RUST_STD_INTERNAL_VAL,&mut v62[v63 as i64]);
          v75 = SUB168(v71._0_16_,8);
          v41 = SUB168(v71._0_16_,0);
          if *(&mut v41[2] as *mut u8) != 0x1 {
            /* kuna: unstructured goto to label_100ab4b38 */ panic!("kuna: unstructured goto to label_100ab4b38");
          }
          v36 = *v41 as *mut [u8; 16];
          v107 = v41[1] as i64;
          /* kuna: unstructured goto to label_100ab3a4c */ panic!("kuna: unstructured goto to label_100ab3a4c");
        }
        /* kuna: unstructured goto to label_100ab4c40 */ panic!("kuna: unstructured goto to label_100ab4c40");
      }
    }
  }
  else {
// label_100ab4bf8:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::mcp_settings::McpProviderPickerDelegate_picker::Picker_delta_app::command_palette::CommandPaletteDelegate_pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,4,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x26,0x10953dbc8);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::mcp_settings::McpProviderPickerDelegate_picker::Picker_delta_app::command_palette::CommandPaletteDelegate_pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,4,_delta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x2c,0x10953dbc8);
// label_100ab4c40:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::mcp_settings::McpProviderPickerDelegate_picker::Picker_delta_app::command_palette::CommandPaletteDelegate_pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,4,_delta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x1f,0x10953dbc8);
// label_100ab4c64:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::mcp_settings::McpProviderPickerDelegate_picker::Picker_delta_app::command_palette::CommandPaletteDelegate_pane::Panetext_input::TextInputthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::model_registry::LanguageModelRegistrydelta_app::mcp_settings::McpProviderPickerdelta_app::subagent_view::SubagentViewdelta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::custom_provider_settings::FocusScrollStatedelta_settings::settings_document::SettingsStoredelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_strip::WorktreeStripdelta_app::native_thread_view::worktree_picker::WorktreePickerui::components::context_menu::ContextMenureentrant_call_to_with_element_state_for_the_same_state_type_and_element_identity_releasedentity_has_no_current_windowprose_width_guideYou_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x2f,0x10953dbc8);
// label_100ab4c88:
  v71._0_16_ = __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,0x109507858);
  v75 = SUB168(v71._0_16_,0);
  v64 = SUB168(v71._0_16_,8);
  v63 = v42;
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs8hsSsqM5tuH_9delta_app15command_palette15ThreadCandidateNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReverseTINtNtB8_6option6OptionxEyEENCNvMB11_NtB11_14CommandPalette3news2_0E0INtNtB27_3vec3VecBZ_EEB13_(v75,v64,&mut v13); // crossjump-dupe
  v41 = a6;
// label_100ab3af8:
  __RNvNtCs8hsSsqM5tuH_9delta_app18keyboard_shortcuts8sections(&mut v13);
  v42 = v13;
  v106 = (v104 as i64 + v105 as i64 * 0x28) as *mut [u8; 16];
  v13 = v104;
  v105 = v42;
  v36 = core::ptr::null_mut__;
  v108 = 0;
  v71._0_16_ = __RINvMs_NtCs5yj3heXl1W2_12delta_common15command_paletteNtB5_14CommandCatalog8discoverINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1p_7flatten7FlatMapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTReINtB2C_3VecTB3m_INtNtB2E_5boxed3BoxDNtNtCsknDSj2gI8Pz_4gpui6action6ActionEL_EEEEEB3o_NCNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB4Q_14CommandPalette3news3_0ENCB4N_s4_0EEB4S_(v82,&mut v13,v45);
  v90 = SUB168(v71._0_16_,8);
  v23 = SUB168(v71._0_16_,0);
  v62 = 0x1 as *mut [u8; 16];
  v22 = core::ptr::null_mut__;
  v100 = 0;
  v99 = 1;
  v31 = core::ptr::null_mut__;
  if v90 != 0 {
    v42 = core::ptr::null_mut__;
    v1 = (v23 + 0x10) as *mut u8;
    v70 = v90 * 0x28;
    v62 = 0x1 as *mut [u8; 16];
    v49 = v1;
    v59 = v1;
// label_100ab3b90:
    v58 = &mut v59[0x28];
    v64 = *v59 as u64;
    v51 = v64 - 0x17;
    if *v59 <= 0x17 {
      v51 = 0;
    }
    if v51 != 0 { // branch-flip
      if v51 != 1 { // branch-flip
        v64 = *(&mut v49[0x10] as *mut u64);
        v59 = (*(&mut v49[8] as *mut i64) + 0x10) as *mut u8;
      }
      else {
        v59 = *(&mut v49[8] as *mut *mut u8);
        v64 = *(&mut v49[0x10] as *mut u64);
      }
    }
    else {
      v59 = &mut v49[1];
    }
    v75 = *(&mut v49[0x18] as *mut u64);
    v51 = *(&mut v49[0x20] as *mut i64);
    if ((v22 as i64 - v42 as i64) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v42,2,1,1);
      v62 = CONCAT17(v100,v99) as *mut [u8; 16];
      v42 = v31;
    }
    (&mut (*v42)[*v62 as i64])[0] = b'-';
    (&mut (*v42)[*v62 as i64])[1] = b' ';
    v42 = &mut (*v42)[2] as *mut [u8; 16];
    v31 = v42; // branch-flip
    if v64 <= ((v22 as i64 - v42 as i64) as u64) {
      v60 = v22;
      if v64 != 0 {
        /* kuna: unstructured goto to label_100ab3c00 */ panic!("kuna: unstructured goto to label_100ab3c00");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v42,v64,1,1);
      v42 = v31;
// label_100ab3c00:
      v60 = v22;
      memcpy(&mut (*v42)[CONCAT17(v100,v99)],v59,v64);
    }
    v31 = &mut (*v42)[v64] as *mut [u8; 16];
    if ((v60 as i64 - v31 as i64) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v31,6,1,1);
      v60 = v22;
    }
    v69 = CONCAT17(v100,v99);
    builtin_strncpy(&mut (*v31)[v69],___id___,6);
    v42 = &mut (*v31)[6] as *mut [u8; 16];
    v66 = *((v51 + 0x30) as *mut *mut *const ());
    v31 = v42;
    v71._0_16_ = (*v66)(v75);
    v64 = SUB168(v71._0_16_,8);
    if v64 <= ((v60 as i64 - v42 as i64) as u64) { // branch-flip
      if v64 != 0 {
        /* kuna: unstructured goto to label_100ab3c70 */ panic!("kuna: unstructured goto to label_100ab3c70");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v42,v64,1,1);
      v69 = CONCAT17(v100,v99);
      v42 = v31;
// label_100ab3c70:
      memcpy(&mut (*v42)[v69],SUB168(v71._0_16_,0),v64);
    }
    v42 = &mut (*v42)[v64] as *mut [u8; 16];
    v31 = v42;
    __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window19bindings_for_action(&mut v21,v82,v75,v51);
    v51 = v116;
    if v116 != 0 {
      v56 = v32;
      if ((v22 as i64 - v42 as i64) as u64) < 0xe {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v42,0xe,1,1);
        v69 = CONCAT17(v100,v99);
        v42 = v31;
      }
      v67 = (*v42 as i64 + v69) as *mut u8;
      *(v67 as *mut u64) = CONCAT26(s_107802c7d._6_2_,s_107802c7d._0_6_);
      *(&mut v67[6] as *mut u64) = CONCAT62(s_107802c7d._8_6_,s_107802c7d._6_2_);
      v42 = (*v42 as i64 + 0xe) as *mut [u8; 16];
      v31 = v42;
      v71._0_16_ = __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding10keystrokes(v56 + v51 * 0xb0 + -0xb0);
      __RNvNtNtCsEUXNfmgVVH_2ui10components10keybinding19text_for_keystrokes(&mut v13,SUB168(v71._0_16_,0),SUB168(v71._0_16_,8),v45);
      v63 = v105;
      v60 = v104;
      if v105 <= ((v22 as i64 - v42 as i64) as *mut [u8; 16]) { // branch-flip
        if v105 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100ab3d1c */ panic!("kuna: unstructured goto to label_100ab3d1c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v42,v105,1,1);
        v42 = v31;
// label_100ab3d1c:
        memcpy(&mut (*v42)[CONCAT17(v100,v99)],v60,v63 as u64);
      }
      v42 = (*v63 as i64 + *v42 as i64) as *mut [u8; 16];
      v31 = v42;
      if v13 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v13,1);
      }
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsknDSj2gI8Pz_4gpui6keymap7binding10KeyBindingENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v21);
    if CONCAT44(v115,v21) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,CONCAT44(v115,v21) * 0xb0,8);
    }
    if v22 == v42 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v42,1,1,1);
    }
    v51 = CONCAT17(v100,v99);
    *((*v42 as i64 + v51) as *mut u8) = b')';
    v63 = (*v42 as i64 + 1) as *mut [u8; 16];
    v69 = v45[0x4e];
    v31 = v63;
    v71._0_16_ = (*v66)(v75);
    v64 = SUB168(v71._0_16_,8);
    v37 = SUB168(v71._0_16_,0);
    if *((v69 + 0xc0) as *mut i64) != 0 {
      if 0x11 <= v64 { // branch-flip
        v47 = v64 - 1;
        v52 = v37;
        v50 = 0x13198a2e03707344;
        v57 = 0x243f6a8885a308d3;
        loop {
          v46 = v50;
          v47 -= 0x10;
          v53 = &mut v52[2];
          v50 = SUB168(ZEXT816(v52[1] ^ 0xa4093822299f31d0) * ZEXT816(*v52 ^ v57),8) ^ (v52[1] ^ 0xa4093822299f31d0) * (*v52 ^ v57);
          v52 = v53;
          v57 = v46;
          if !(0xf < v47) {
            break;
          }
        }
        v46 = *((v37 as i64 + (v64 - 0x10)) as *mut u64) ^ v46;
        v50 = *((v37 as i64 + (v64 - 8)) as *mut u64) ^ v50;
      }
      else {
        if 8 <= v64 { // branch-flip
          v46 = *v37 ^ 0x243f6a8885a308d3;
          v50 = *((v37 as i64 + (v64 - 8)) as *mut u64);
        }
        else if 4 <= v64 { // branch-flip
          v50 = *((v37 as i64 + (v64 - 4)) as *mut u32) as u64;
          v46 = *(v37 as *mut u32) as u64 ^ 0x243f6a8885a308d3;
        }
        else {
          v50 = 0x13198a2e03707344;
          v46 = 0x243f6a8885a308d3;
          if v64 == 0 {
            /* kuna: unstructured goto to label_100ab3edc */ panic!("kuna: unstructured goto to label_100ab3edc");
          }
          v46 = *(v37 as *mut u8) as u64 ^ 0x243f6a8885a308d3;
          v50 = CONCAT11(*((v37 as i64 + (v64 - 1)) as *mut u8),*((v37 as i64 + (v64 >> 1)) as *mut u8)) as u64;
        }
        v50 ^= 0x13198a2e03707344;
      }
// label_100ab3edc:
      v56 = 0;
      v47 = (v64 ^ SUB168(ZEXT816(v46) * ZEXT816(v50),8) ^ v46 * v50) * 0x1427bb2d3769b199 + 0x44456f4434471b3b;
      v50 = v47 * 0x4000000;
      v4 = *((v69 + 0xa8) as *mut i64);
      v57 = *((v69 + 0xb0) as *mut u64);
      v48 = (v50 >> 0x39) as u8;
      v47 = (v47 >> 0x26 | v50) & v57;
      v75 = *((v4 + v47) as *mut u64);
      v50 = CONCAT17(-(((v75 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v75 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v75 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v75 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v75 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v75 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v75 as u64) >> 8) as u8 == v48),-(v75 as u8 == v48))))))));
      loop {
        v50 &= 0x8080808080808080;
        if v50 != 0 {
          loop {
            v46 = (v50 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v50 >> 7 & 0xff00ff00ff00ff) << 8;
            v46 = (v46 & 0xffff0000ffff0000) >> 0x10 | (v46 & 0xffff0000ffff) << 0x10;
            v69 = v4 + (v47 + ((LZCOUNT(v46 >> 0x20 | v46 << 0x20) as u64) >> 3) & v57) * -0x20;
            if (v64 == *((v69 + -0x18) as *mut u64) && (v43 = *((v69 + -0x20) as *mut *mut ()), memcmp(v37,v43,v64) == 0)) {
              if ((v22 as i64 - v63 as i64) as u64) < 2 {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v63,2,1,1);
                v51 = CONCAT17(v100,v99);
                v63 = v31;
              }
              v60 = v22;
              v67 = (*v63 as i64 + v51) as *mut u8;
              v67[0] = b':';
              v67[1] = b' ';
              v42 = (*v63 as i64 + 2) as *mut [u8; 16];
              v105 = *((v69 + -0x10) as *mut *mut [u8; 16]);
              v104 = *((v69 + -8) as *mut *mut [u8; 16]);
              v107 = (*v104 as i64 + *v105 as i64) as *mut *mut [u8; 16];
              v13 = core::ptr::null_mut__;
              v27 = 0;
              v30[0] = 1;
              v31 = v42;
              v106 = v104;
              v36 = v105;
              __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v21,&mut v13);
              v69 = v32;
              __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECs8hsSsqM5tuH_9delta_app(&mut v13,v32,v116,__OLLAMA_API_KEYLM_API_TOKENLITELLM_API_KEYZAI_API_KEYXAI_API_KEYBASETEN_API_KEYfailed_to_deserialize_stubcannot_access_a_Thread_Local_Storage_value_during_or_after_destructionarena_callback_produces_a_resultassertion_failed___ret_inner_is_empty__internal_error__entered_unreachable_codeGpuInfodevice_namedevice_pci_idvendor_namevendor_pci_iddriver_versiondriver_nametypeinternally_tagged_enum_ContextManagementResponseInputItemMessagemessageFunctionCallfunction_callFunctionCallOutputfunction_call_outputCustomToolCallCustomToolCallOutputcustom_tool_call_outputReasoningreasoningCompactioncompactioncompaction_triggerResponseCompactionItemidencrypted_contentResponseMessageItemcontentphaseResponseFunctionCallItemcall_idargumentsResponseFunctionCallOutputItemoutputResponseCustomToolCallIteminputResponseCustomToolCallOutputItemResponseReasoningInputItemsummarystatusResponseReasoningSummaryPartsummary_texttextResponseInputContentinput_textinput_imageimage_urloutput_textannotationsrefusalTerminalterminalId_meta_,1);
              v63 = v105;
              v62 = v104;
              v44 = v13;
              if v105 <= ((v60 as i64 - v42 as i64) as *mut [u8; 16]) { // branch-flip
                if v105 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100ab4068 */ panic!("kuna: unstructured goto to label_100ab4068");
                }
              }
              else {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v42,v105,1,1);
                v51 = CONCAT17(v100,v99);
                v42 = v31;
// label_100ab4068:
                memcpy(&mut (*v42)[v51],v62,v63 as u64);
              }
              v63 = (*v63 as i64 + *v42 as i64) as *mut [u8; 16];
              v31 = v63;
              if v44 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v44,1);
              }
              if CONCAT44(v115,v21) != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,CONCAT44(v115,v21) << 4,8);
              }
              /* kuna: unstructured goto to label_100ab40ac */ panic!("kuna: unstructured goto to label_100ab40ac");
            }
            v50 = v50 - 1 & v50;
            if !(v50 != 0) {
              break;
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v75 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v75 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v75 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v75 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v75 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v75 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v75 as u64) >> 8) as u8 == 0xff),-(v75 as u8 == 0xff)))))))),1) & 1 != 0 {
          /* kuna: unstructured goto to label_100ab40e4 */ panic!("kuna: unstructured goto to label_100ab40e4");
        }
        v56 += 8;
        v47 = v47 + v56 & v57;
        v75 = *((v4 + v47) as *mut u64);
        v50 = CONCAT17(-(((v75 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v75 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v75 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v75 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v75 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v75 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v75 as u64) >> 8) as u8 == v48),-(v75 as u8 == v48))))))));
      }
    }
// label_100ab40ac:
    if v22 == v63 {
      /* kuna: unstructured goto to label_100ab40f8 */ panic!("kuna: unstructured goto to label_100ab40f8");
    }
    /* kuna: unstructured goto to label_100ab40bc */ panic!("kuna: unstructured goto to label_100ab40bc");
  }
  v60 = core::ptr::null_mut__;
  /* kuna: unstructured goto to label_100ab428c */ panic!("kuna: unstructured goto to label_100ab428c");
// label_100ab40e4:
  if v22 == v63 {
// label_100ab40f8:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v22,v63,1,1,1);
  }
// label_100ab40bc:
  v62 = CONCAT17(v100,v99) as *mut [u8; 16];
  *((*v63 as i64 + *v62 as i64) as *mut u8) = b'\n';
  v42 = (*v63 as i64 + 1) as *mut [u8; 16];
  v49 = v58;
  v59 = v58;
  v31 = v42;
  if v58 == &mut v1[v70] {
    /* kuna: unstructured goto to label_100ab40e0 */ panic!("kuna: unstructured goto to label_100ab40e0");
  }
  /* kuna: unstructured goto to label_100ab3b90 */ panic!("kuna: unstructured goto to label_100ab3b90");
// label_100ab40e0:
  a7 = &mut v16;
  v60 = v22;
// label_100ab428c:
  v71._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v62);
  v44 = 0x107802c65 as *mut [u8; 16];
  __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replaceReECs8hsSsqM5tuH_9delta_app(&mut v13,_You_are_the_in_app_assistant_for_Delta__an_AI_coding_assistant_desktop_application__nThe_user_asked_a_question_from_Delta_s_command_palette__nAnswer_how_to_accomplish_what_they_want_using_Delta_s_features__n_nThese_are_the_commands_currently_available__with_their_ids_and_keybindings__n_n_COMMAND_MANIFEST__n_nHere_s_a_basic_introduction_about_Delta__n_n_DELTA_101__n_nReply_with_one_to_three_short_sentences_of_plain_text__no_markdown___Mention_keybindings_when_they_exist__nThen__on_a_final_separate_line__write__COMMANDS___followed_by_a_comma_separated_list_of_up_to_three_command_ids_from_the_list_above_that_accomplish_or_are_most_relevant_to_the_user_s_request__or__COMMANDS__NONE__if_none_apply__n_COMMAND_MANIFEST__,0x2b2,__COMMAND_MANIFEST__,0x12,SUB168(v71._0_16_,0),SUB168(v71._0_16_,8));
  if v60 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v60,1);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
  a6 = v41;
  if v38 != core::ptr::null_mut__ {
    v71._8_8_ = 1;
    v71._0_8_ = 1;
    v6._0_16_ = *(&mut a7[0x292] as *mut [u8; 16]);
    *v38 = v71._0_16_;
    v38[1] = v6._0_16_;
    *(v38[2] as *mut *mut [u8; 16]) = v105;
    v5 = v41[1] as *mut [u8; 16];
    v70 = v41[2];
    v104 = (v5 as i64 + v70 * 0x18) as *mut [u8; 16];
    v105 = &mut v23 as *mut [u8; 16];
    v106 = 0x4 as *mut [u8; 16];
    v13 = v5;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecjEINtB2_18SpecFromIterNestedjINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters4take4TakeINtNtB1z_10filter_map9FilterMapINtNtNtB1D_5slice4iter4IterNtNtB6_6string6StringENCNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB3H_14CommandPalette3news6_0EEE9from_iterB3J_(v24,&mut v13);
    v42 = 0x2 as *mut [u8; 16];
    a6 = v45;
    if *v79 == 2 {
      v65 = 2;
      v81 = 2;
      /* kuna: unstructured goto to label_100ab456c */ panic!("kuna: unstructured goto to label_100ab456c");
    }
    v68 = &mut v13;
    memcpy(&mut v22,v79,0x1420);
    v28 = v79[0x284] as u64;
    v34 = v79[0x285];
    v111._0_16_ = *(&mut v79[0x286] as *mut [u8; 16]);
    v28._4_4_ = ((v28 as u64) >> 0x20) as u32;
    v3 = v28._4_4_;
    v71._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],v28 as u64 & 0xffffffff,v3);
    v51 = SUB168(v71._0_16_,0);
    if (v51 == 0 || ((**((SUB168(v71._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v104 != 0x622b2340d1d71ebf as *mut [u8; 16] || v13 != 0xa5e0f0e02782dd2e as *mut [u8; 16])) {
      /* kuna: unstructured goto to label_100ab4c64 */ panic!("kuna: unstructured goto to label_100ab4c64");
    }
    v71._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],*((v51 + 0x31a0) as *mut u32),*((v51 + 0x31a4) as *mut u32));
    if (SUB168(v71._0_16_,0) == 0 || ((**((SUB168(v71._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v104 != 0x9ea52c65672c3a46 as *mut [u8; 16] || v13 != 0x58e4a53c89d506e6 as *mut [u8; 16])) {
      /* kuna: unstructured goto to label_100ab4c88 */ panic!("kuna: unstructured goto to label_100ab4c88");
    }
    __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane10open_files(&mut v25,SUB168(v71._0_16_,0));
    v13 = v20 as *mut [u8; 16];
    v51 = v112;
    v39 = v113;
    if (0x1 as *mut [u8; 16]) < v113 {
      /* kuna: unstructured goto to label_100ab4bc8 */ panic!("kuna: unstructured goto to label_100ab4bc8");
    }
// label_100ab4470:
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v13,&mut v22);
    memcpy(&mut v21,&mut v22,0x1420);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v26,v80);
    v120 = v25;
    v121 = v112;
    v122 = v113;
    memcpy(&mut v27,&mut v21,0x1458);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v28);
    if v34 != -1 {
      v51 = *((v34 + 8) as *mut i64);
      *((v34 + 8) as *mut i64) = v51 + -1;
      LORelease();
      if v51 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x50,8);
      }
    }
    v62 = v13;
    v65 = *(&mut v68[1] as *mut u8);
    v16 = *((v68 as i64 + 9) as *mut i64);
    v93 = *((v68 as i64 + 0x11) as *mut u64);
    v94 = *((v68 as i64 + 0x19) as *mut u64);
    v96 = ((*((v68 as i64 + 0x21) as *mut u64) as u64) >> 0x38) as u8;
    v95 = *((v68 as i64 + 0x21) as *mut u64) as [u8; 7];
    *((a7 as i64 + 0x1f) as *mut *mut *mut [u8; 16]) = v107;
    v81 = v27;
    memcpy(v29,v30,0x1450);
// label_100ab456c:
    v2 = 0;
    if a10 != 0xff {
      v2 = a10 as u32;
    }
    v68 = (v2 as u64) as *mut *mut [u8; 16];
    v55 = SUB81(v42,0);
    if a10 != 0xff {
      v55 = 0;
    }
    v105 = *v78 as *mut [u8; 16];
    v13 = v78[1] as *mut [u8; 16];
    v63 = v78[2] as *mut [u8; 16];
    v106 = &mut v13[v63 as i64 * 7];
    v60 = (v63 as i64 * 0xa0) as *mut [u8; 16];
    v80 = v62;
    v104 = v13;
    if v63 <= (0xcccccccccccccc as *mut [u8; 16]) {
      /* kuna: unstructured goto to label_100ab45cc */ panic!("kuna: unstructured goto to label_100ab45cc");
    }
    v62 = core::ptr::null_mut__;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v62,v60);
      v80 = v62;
// label_100ab45cc:
      if v63 == core::ptr::null_mut__ {
        v51 = 8;
        v62 = v80;
        break;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v62 = 0x8 as *mut [u8; 16];
      v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v60,8);
      if !(v51 == 0) {
        break;
      }
    }
    v100 = ((v51 as u64) >> 0x38) as u8;
    v99 = v51 as [u8; 7];
    v31 = core::ptr::null_mut__;
    v115 = ((&mut v31 as u64) >> 0x20) as u32;
    v21 = SUB84(&mut v31,0);
    v32 = 0;
    v22 = v63;
    v116 = v51;
    __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCs8hsSsqM5tuH_9delta_app15command_palette19RecentFileCandidateENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB28_8adapters3map8map_foldBX_NtBZ_15RecentFileMatchuNCNvMBZ_NtBZ_14CommandPalette3news8_0NCINvNvB22_8for_each4callB3F_NCINvMsj_B8_INtB8_3VecB3F_E14extend_trustedINtB38_3MapBI_B42_EE0E0E0EB11_(&mut v13,&mut v21);
    *(&mut a7[6] as *mut [u8; 16]) = *(&mut a7[10] as *mut [u8; 16]);
    v98 = v31;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
    if v39 != core::ptr::null_mut__ {
      v72._8_8_ = 1;
      v72._0_8_ = 1;
      v6._8_8_ = v88;
      v6._0_8_ = v19;
      *v39 = v72._0_16_;
      v39[1] = v6._0_16_;
      *(v39[2] as *mut u64) = v89;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      v60 = v39;
      if v40 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100ab4b2c */ panic!("kuna: unstructured goto to label_100ab4b2c");
      }
      v73._8_8_ = 1;
      v73._0_8_ = 1;
      *v40 = v73._0_16_;
      v40[1] = v24._0_16_;
      *(v40[2] as *mut *mut [u8; 16]) = v91;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      v62 = v40;
      if v42 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100ab4b2c */ panic!("kuna: unstructured goto to label_100ab4b2c");
      }
      v79 = CONCAT44(v79._4_4_,v2) as *mut i64;
      v74._8_8_ = 1;
      v74._0_8_ = 1;
      v71._0_16_ = *(&mut a7[6] as *mut [u8; 16]);
      *v42 = v74._0_16_;
      v42[1] = v71._0_16_;
      *(v42[2] as *mut *mut [u8; 16]) = v98;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v153 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
      v150 = v90;
      v149 = v23;
      v43 = a9;
      if v153 != core::ptr::null_mut__ {
        *v153 = 1;
        v153[1] = 1;
        *(&mut v153[2] as *mut u8) = 0;
        v134 = v16;
        v135 = v93;
        v136 = v94;
        v137 = v95;
        v139 = v97;
        v138 = v96;
        memcpy(&mut v32,v29,0x1450);
        v71._0_16_ = *a1;
        v101 = SUB167(v71._0_16_,9);
        v31 = SUB168(v71._0_16_,1);
        v100 = SUB161(v71._0_16_,0);
        v103._0_15_ = SUB1615(a1[1],1);
        v102 = SUB161(a1[1],0);
        v45[0xad] = v45[0xad] + 1;
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveINtCs799Gla8eRxL_6picker6PickerNtNtCs8hsSsqM5tuH_9delta_app15command_palette22CommandPaletteDelegateEEB1F_(v33,&mut v45[5]);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v25,v33);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v34,v33);
        v115 = ((v81 as u64) >> 0x20) as u32;
        v21 = v81 as u32;
        v28 = v45;
        memcpy(v35,v43,0x138);
        v123 = 0;
        v124 = 0;
        v125 = 0x10;
        v126._0_16_ = ZEXT816(0);
        v127 = 1;
        v129 = 8;
        v130 = dat_106fe71c0;
        v131 = dat_106fe71c8;
        v140 = *a2;
        v141 = a2[1];
        v142 = a2[2];
        v143 = a2[3];
        v144 = 0xff;
        v145 = 0xff;
        v7._8_7_ = v99;
        v7._0_8_ = v22 as u64;
        v7[0xf] = v100;
        v8._8_7_ = v101;
        v8._0_8_ = v31 as u64;
        v147._0_15_ = v103._0_15_;
        v146 = v102;
        v148 = v39;
        v151 = v40;
        v152 = v42;
        v154 = v38;
        v156 = 0;
        v158 = v2 as u8;
        v128._0_16_ = v126._0_16_;
        v132 = v80;
        v133 = v65;
        v155._0_16_ = v126._0_16_;
        v157 = v55;
        __RNvMs_Cs799Gla8eRxL_6pickerINtB4_6PickerNtNtCs8hsSsqM5tuH_9delta_app15command_palette22CommandPaletteDelegateE3newBG_(&mut v13,&mut v21,0,v82,&mut v28);
        v109 = 0x420c000000000001;
        v110 = 0x41c8000000000001;
        if v111._0_8_ != -1 {
          v51 = *((v111._0_8_ + 8) as *mut i64);
          *((v111._0_8_ + 8) as *mut i64) = v51 + -1;
          LORelease();
          if v51 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111._0_8_,0x50,8);
          }
        }
        if v45[0x29] != 0 { // branch-flip
          v117 = *((v45[0x28] + v45[0x29] * 8 + -8) as *mut u64);
        }
        else {
          v117 = 0;
        }
        v9._8_8_ = v114;
        v9._0_8_ = v113 as u64;
        v118 = v25;
        v119 = v112;
        v116 = SUB168(dat_1078018b0,8);
        v32 = SUB168(dat_1078018b0,0);
        v21 = 5;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v45,&mut v21);
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertINtCs799Gla8eRxL_6picker6PickerNtNtCs8hsSsqM5tuH_9delta_app15command_palette22CommandPaletteDelegateEEB1E_(&mut v21,&mut v45[5],v33,&mut v13);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v45);
        v71._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15command_palette14CommandPaletteE9subscribeINtCs799Gla8eRxL_6picker6PickerNtBV_22CommandPaletteDelegateENtNtBa_6window12DismissEventNCNvMBV_BT_3newsa_0EBX_(v12,&mut v21);
        v6._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15command_palette14CommandPaletteE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMBV_BT_3newsb_0EBX_(v12,a3,v77 & 1,v76 ^ 1);
        v10._4_4_ = v115;
        v10._0_4_ = v21;
        v10._8_8_ = v32;
        v11._8_8_ = v117;
        v11._0_8_ = v116;
        *a0 = v10._0_16_;
        a0[1] = v11._0_16_;
        *(a0[2] as *mut i64) = SUB168(v71._0_16_,0);
        *(&mut a0[2][8] as *mut i64) = SUB168(v71._0_16_,8);
        *(a0[3] as *mut i64) = SUB168(v6._0_16_,0);
        *(&mut a0[3][8] as *mut i64) = SUB168(v6._0_16_,8);
        if (v85 != 0 && (v51 = v85 * 0x11 + 0x19, v51 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17 + v85 * -0x10 + -0x10,v51,8);
        }
        if (v84 != 0 && (v51 = v84 * 0x21 + 0x29, v51 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15 + v84 * -0x20 + -0x20,v51,8);
        }
        if ((v14 != 0 && (v83 != 0)) && (v51 = v83 * 0x11 + 0x19, v51 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14 + v83 * -0x10 + -0x10,v51,8);
        }
        if v70 != 0 {
          v68 = (*v5 as i64 + 8) as *mut *mut [u8; 16];
          loop {
            if v68[-1] != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v68,v68[-1],1);
            }
            v68 = &mut v68[3];
            v70 -= 1;
            if !(v70 != 0) {
              break;
            }
          }
        }
        if *v41 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,*v41 * 0x18,8);
          return;
        }
        return;
      }
      v51 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_100ab4bc8:
      v67 = (v39[-2] as i64 + 0xc) as *mut u8;
      if 0x14 <= v39 && v67 != core::ptr::null_mut__ { // branch-flip
        __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsbDOmPPY3Dh7_4path8rel_path10RelPathBufbENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keybNCNCNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB3v_14CommandPalette3news7_00E0INtNtB2G_3vec3VecBZ_EEB3x_(v51,v39,&mut v13);
        v113 = 0x14 as *mut [u8; 16];
        v61 = (v51 + 0x3c8) as *mut u64;
        loop {
          if v61[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v61,v61[-1],1);
          }
          v61 = &mut v61[6];
          v67 = &mut v67[-1];
          a7 = &mut v16;
          if !(v67 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      else {
        v44 = &mut v13 as *mut [u8; 16];
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsbDOmPPY3Dh7_4path8rel_path10RelPathBufbENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keybNCNCNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB3T_14CommandPalette3news7_00E0EB3V_(v51,v39,1);
        if v39 == 0x14 as *mut [u8; 16] {
          v113 = 0x14 as *mut [u8; 16];
        }
      }
      /* kuna: unstructured goto to label_100ab4470 */ panic!("kuna: unstructured goto to label_100ab4470");
    }
  }
// label_100ab4b2c:
  v71._0_16_ = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  v75 = SUB168(v71._0_16_,8);
  v41 = SUB168(v71._0_16_,0);
// label_100ab4b38:
  v71._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
  v107 = SUB168(v71._0_16_,8);
  v36 = SUB168(v71._0_16_,0);
  v41[1] = v107 as i64;
  *(&mut v41[2] as *mut u8) = 1;
// label_100ab3a4c:
  v82 = a11;
  *v41 = &mut (*v36)[1] as i64;
  v71._0_16_ = dat_10953fbd8;
  *(&mut a7[0x292] as *mut [u8; 16]) = dat_10953fbc8;
  *(&mut a7[0x294] as *mut [u8; 16]) = v71._0_16_;
  if v63 != core::ptr::null_mut__ {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0ECsf6Ugp14WWaS_9delta_app(&mut v13,v63,&mut v36,1);
    v63 = v44;
  }
  __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copiedINtB5_6CopiedINtNtNtBb_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdEENtNtNtB9_6traits8iterator8Iterator4folduNCINvNtB7_3map8map_foldB1s_B1s_uNCNvMNtCs8hsSsqM5tuH_9delta_app15command_paletteNtB3y_14CommandPalette3news_0NCIB30_B1s_TB1s_uEuNCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB5a_7HashSetB1s_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateEINtNtB2n_7collect6ExtendB1s_E6extendINtB32_3MapBP_B3t_EE0NCINvNvB2j_8for_each4callB4T_NCINvXs1i_NtB5c_3mapINtB8j_7HashMapB1s_uB5X_EIB6M_B4T_E6extendIB7m_B7l_B51_EE0E0E0E0EB3A_(v62,v75,&mut v13);
  v17 = a7[0x292];
  v85 = a7[0x293];
  v86._0_16_ = *(&mut a7[0x294] as *mut [u8; 16]);
  v87._0_16_ = *(&mut a7[0x296] as *mut [u8; 16]);
  v13 = *(v60[0x1b] as *mut *mut [u8; 16]);
  v104 = &mut v13[*((v60[0x1b] as i64 + 8) as *mut i64) * 0x5c];
  v105 = &mut v17 as *mut [u8; 16];
  v36 = &mut v14 as *mut [u8; 16];
  v107 = &mut v18;
  v106 = v60;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs8hsSsqM5tuH_9delta_app15command_palette15ThreadCandidateEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2B_6filter6FilterINtNtB2B_3rev3RevIB2x_INtNtNtCsdUSM20XaA0S_8indexmap3map4iter4IterNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadENCNvMsa_B5j_NtB5j_9Workspace18all_thread_entries0EENCNvMB13_NtB13_14CommandPalette3news0_0ENCB6Z_s1_0EE9from_iterB15_(&mut v19,&mut v13);
  v13 = v20 as *mut [u8; 16];
  v41 = a6;
  if 2 <= v89 {
    v75 = v88;
    v64 = v89;
    if v89 <= 0x14 {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs8hsSsqM5tuH_9delta_app15command_palette15ThreadCandidateNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReverseTINtNtBa_6option6OptionxEyEENCNvMB1o_NtB1o_14CommandPalette3news2_0E0EB1q_(v88,v89,1,&mut v13);
      /* kuna: unstructured goto to label_100ab3af8 */ panic!("kuna: unstructured goto to label_100ab3af8");
    }
    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs8hsSsqM5tuH_9delta_app15command_palette15ThreadCandidateNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReverseTINtNtB8_6option6OptionxEyEENCNvMB11_NtB11_14CommandPalette3news2_0E0INtNtB27_3vec3VecBZ_EEB13_(v75,v64,&mut v13);
    v41 = a6;
  }
  /* kuna: unstructured goto to label_100ab3af8 */ panic!("kuna: unstructured goto to label_100ab3af8");
}
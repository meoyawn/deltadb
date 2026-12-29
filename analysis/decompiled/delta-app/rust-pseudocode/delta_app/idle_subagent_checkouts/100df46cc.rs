// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::idle_subagent_checkouts::IdleSubagentCheckouts>::register_window
// Address: 0x100df46cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkoutsNtB4_21IdleSubagentCheckouts15register_window(mut a0: *mut [u8; 16], mut a1: *mut i64, mut a2: *mut [u8; 16], mut a3: i64) // return-dupe
{
  let mut v1: [u8; 16]; // q0 | stack - 0xc4 | stack - 0xc8 | stack - 0xd0
  let mut v2: [u8; 16]; // q0 | stack - 0xb8 | x1:x0
  let mut v3: [u8; 16]; // q1 | stack - 0xb4 | stack - 0xb8 | stack - 0xbc | stack - 0xc0
  let mut v4: [u8; 12]; // tmp
  let mut v5: u32; // stack - 0xa0 | stack - 0xc4
  let mut v6: u32; // stack - 0xbc
  let mut v7: u32; // stack - 0x80 | stack - 0xb0 | w24
  let mut v8: [u8; 16]; // q0 | stack - 0x80 | stack - 0xb0 | w24 | w8 | x0
  let mut v9: i64; // stack - 0x90 | x20 | x8
  let mut v10: u64; // d0 | stack - 0xac | stack - 0xd0
  let mut v11: u32; // stack - 0xb0
  let mut v12: *mut i64; // stack - 0xd8 | x0 | x19
  let mut v13: i64; // tmp_ldxn | x8
  let mut v14: i64; // stack - 0x90 | x0 | x20 | x23 | x8
  let mut v15: i64; // tmp_ldxn | x26 | x8
  let mut v16: *mut u64; // x27
  let mut v17: u64; // d0 | stack - 0xc4
  let mut v18: u32; // stack - 0xa4 | stack - 0xa8 | stack - 0xc8
  let mut v19: u32; // stack - 0xa0 | stack - 0xa4 | stack - 0xc4 | stack - 0xc8
  let mut v20: u32; // stack - 0x9c | stack - 0xa0 | stack - 0xc0 | stack - 0xc4
  let mut v21: u32; // stack - 0x9c | stack - 0xbc | stack - 0xc0
  let mut v22: u32; // stack - 0xb8 | stack - 0xbc
  let mut v23: u32; // stack - 0xb4 | stack - 0xb8
  let mut v24: u32; // stack - 0xac
  let mut v25: u32; // stack - 0xa8
  let mut v26: u32; // stack - 0xa4
  let mut v27: u32; // stack - 0xa0
  let mut v28: u32; // stack - 0x9c
  let mut v29: u64; // q0 | q1 | stack - 0x98 | stack - 0xb8
  let mut v30: i64; // stack - 0x88 | x9
  let mut v31: [u8; 16]; // q1 | stack - 0x70
  
  v12 = a1;
  v14 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App6globalNtNtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkouts27GlobalIdleSubagentCheckoutsEBP_(a3);
  if *((v14 + 0x10) as *mut i64) != 0 {
    v15 = *((v14 + 0x10) as *mut i64) << 5;
    v14 = *((v14 + 8) as *mut i64);
    v16 = (v8 as u64 | 4) as *mut u64;
    loop {
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(v8,v14);
      v7 = v8._0_4_;
      if v8._0_4_ != 0 {
        v10 = *v16;
        v18 = v16[1] as u32;
        v17 = *(*((v16 as i64 + 0xc) as *mut [u8; 12]) as *mut u64);
        v4 = *((v16 as i64 + 0xc) as *mut [u8; 12]);
        v20 = ((v17 as u64) >> 0x20) as u32;
        v19 = v17 as u32;
        v22 = ((*((v16 as i64 + 0x14) as *mut u64) as u64) >> 0x20) as u32;
        v21 = *((v16 as i64 + 0x14) as *mut u64) as u32;
        *v16 = v10;
        v16[1] = CONCAT44(v19,v18);
        v2._12_4_ = v22;
        v2._0_12_ = v4;
        *((v16 as i64 + 0xc) as *mut [u8; 16]) = v2._0_16_;
        v2._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,v8._0_4_,v8._4_4_);
        if (SUB168(v2._0_16_,0) != 0 && ((**((SUB168(v2._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v9), v6 = v21, v5 = v19, v30 == 0x3b8afd60f1f18a82 && v9 == 0x6a5fcf73d5941081)) {
          if *((*((SUB168(v2._0_16_,0) + 0x28) as *mut i64) + 0x10) as *mut i64) != a1[2] {
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v8);
            if v8._8_8_ != -1 {
              v13 = *((v8._8_8_ + 8) as *mut i64);
              *((v8._8_8_ + 8) as *mut i64) = v13 + -1;
              LORelease();
              if v13 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8._8_8_,0x50,8);
              }
            }
            /* kuna: unstructured goto to label_100df4744 */ panic!("kuna: unstructured goto to label_100df4744");
          }
          v25 = ((v10 as u64) >> 0x20) as u32;
          v24 = v10 as u32;
          v29 = CONCAT44(v22,v21);
          v10 = CONCAT44(v24,v7);
          v19 = v18;
          v18 = v25;
          v21 = v20;
          v20 = v5;
          v23 = v22;
          v22 = v6;
          v8._0_16_ = *a2;
          v31._0_16_ = a2[1];
          v9 = 0;
          v24 = ((v8 as u64) >> 0x20) as u32;
          v11 = SUB84(v8,0);
          v26 = ((&mut v10 as u64) >> 0x20) as u32;
          v25 = SUB84(&mut v10,0);
          v28 = ((&mut v9 as u64) >> 0x20) as u32;
          v27 = SUB84(&mut v9,0);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&mut v10,_delta_app::idle_subagent_checkouts::IdleSubagentCheckoutslocal_turns::subagents::SubagentRuntimethread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::worktree_picker::WorktreePickerdelta_app::app::user_session::UserSessionui::components::context_menu::ContextMenuui::components::scrollbar::ScrollbarStateSlotMap_is_full_,0x39,&mut v11,0x10955a548);
          v14 = v9;
          if v9 != 0 {
            if (v8._0_4_ != 0 && (v8._8_8_ != -1)) {
              v15 = *((v8._8_8_ + 8) as *mut i64);
              *((v8._8_8_ + 8) as *mut i64) = v15 + -1;
              LORelease();
              if v15 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8._8_8_,0x50,8);
              }
            }
            v1._8_4_ = v18;
            v1._0_8_ = v10;
            v1._12_4_ = v19;
            v3._4_4_ = v21;
            v3._0_4_ = v20;
            v3._8_4_ = v22;
            v3._12_4_ = v23;
            *a0 = v1._0_16_;
            a0[1] = v3._0_16_;
            *(a0[2] as *mut i64) = v14;
            v14 = *a1;
            *a1 = v14 + -1;
            if v14 + -1 != 0 {
              return;
            }
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client11LocalClientE9drop_slowCs53szLVEzziU_11licenses_ui(&mut v12);
            return;
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109558c80);
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readui::components::scrollbar::ScrollbarState_editor6::EditorScrollHandle_ui::components::scrollbar::ScrollbarState_gpui::elements::uniform_list::UniformListScrollHandle_ui::components::scrollbar::ScrollbarState_gpui::elements::list::ListState_ui::components::scrollbar::ScrollbarStateWrapper_editor6::EditorScrollHandle_ui::components::scrollbar::ScrollbarStateWrapper_gpui::elements::uniform_list::UniformListScrollHandle_ui::components::scrollbar::ScrollbarStateWrapper_gpui::elements::div::ScrollHandle_ui::components::scrollbar::ScrollbarStateWrapper_gpui::elements::list::ListState_licenses_ui::LicensesViewthread_view::ThreadViewdelta_app::DeltaWindowlocal_turns::LocalTurnseditor6::CommentModedelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::inbox::Inboxpane::comparison_menu::ComparisonMenuthread_view::background_terminals::BackgroundTerminalsdelta_app::mcp_settings::McpProviderPickerdelta_app::settings_window::SettingsWindowdelta_app::idle_subagent_checkouts::IdleSubagentCheckoutslocal_turns::subagents::SubagentRuntimethread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::worktree_picker::WorktreePickerdelta_app::app::user_session::UserSessionui::components::context_menu::ContextMenuui::components::scrollbar::ScrollbarStateSlotMap_is_full_,4,_delta_app::idle_subagent_checkouts::IdleSubagentCheckoutslocal_turns::subagents::SubagentRuntimethread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::worktree_picker::WorktreePickerdelta_app::app::user_session::UserSessionui::components::context_menu::ContextMenuui::components::scrollbar::ScrollbarStateSlotMap_is_full_,0x39,0x1095545d0);
        break;
      }
// label_100df4744:
      v14 += 0x20;
      v15 -= 0x20;
      if !(v15 != 0) {
        break;
      }
    }
  }
  v11 = 0;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtB4_3ops12control_flow11ControlFlowINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkouts21IdleSubagentCheckoutsEEEB27_(&mut v11);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_session_services_must_be_created_before_a_Delta_windowpush_rejectedcheckpoint_would_orphan_local_deltasThe_CLI_destination_has_no_parent_directory_The_bundled_CLI_is_not_executable_An_unrelated_command_already_exists_at_that_location__Remove_or_rename_it_first__Delta_will_not_replace_it__,0x36,0x109560320); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

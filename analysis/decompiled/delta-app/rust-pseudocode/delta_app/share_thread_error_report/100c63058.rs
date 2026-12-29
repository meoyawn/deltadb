// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::share_thread_error_report
// Address: 0x100c63058; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app25share_thread_error_report(mut a0: *mut (), mut a1: i64, mut a2: u64) // return-dupe x2
{
  let mut v1: u64; // x12
  let mut v2: *mut u32; // x23
  let mut v3: u64; // tmp
  let mut v4: i64; // stack - 0x1b0 | x8
  let mut v5: *mut i64; // stack - 0x68 | x0 | x22
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x60 | stack - 0x68 | stack - 0x78 | stack - 0x80 | x0 | x21
  let mut v7: i64; // stack - 0x100 | x8
  let mut v8: *mut i64; // stack - 0x80 | x0 | x21 | x8
  let mut v9: *mut i64; // stack - 0x68 | x0 | x22
  let mut v10: *mut struct_16; // x0 | x20
  let mut v11: i64; // x8
  let mut v12: u64; // x9
  let mut v13: i64; // x10
  let mut v14: u64; // x11
  let mut v15: i64; // x13
  let mut v16: u8; // w23
  let mut v17: u64; // d2
  let mut v18: [u8; 16]; // q0 | x1:x0
  let mut v19: i64; // stack - 0x1a8 | x9
  let mut v20: i64; // stack - 0xf8 | x8
  let mut v21: i64; // stack - 0xf0 | x22 | x8
  let mut v22: i64; // stack - 0x58 | stack - 0x70 | x8 | x9
  let mut v23: *mut i64; // stack - 0x60 | x1 | x8
  let mut v24: i64; // stack - 0x58 | x8
  
  v8 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a2) as *mut i64;
  v6._0_8_ = v8;
  v18 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v8[2],0x1095468a8);
  v23 = SUB168(v18,8);
  v9 = SUB168(v18,0);
  v9[0xad] = v9[0xad] + 1;
  v5 = v9;
  if v9[0x81] != 0 {
    v11 = 0;
    v12 = v9[0x7f];
    v13 = v9[0x7e];
    v18 = ZEXT816(0x1b1b1b1b1b1b1b1b);
    v14 = v12 & 0x3615d19090c6957a;
    v17 = *((v13 + v14) as *mut u64);
    v1 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v18,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v18,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v18,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v18,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v18,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v18,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v18,1)),-(v17 as u8 == SUB161(v18,0))))))))) & 0x8080808080808080;
    loop {
      if v1 != 0 {
        v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
        v15 = v13 + (v14 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v12) * -0x20;
        if *((v15 + -0x18) as *mut i64) != 0x3615d19090c6957a || *((v15 + -0x20) as *mut i64) != 0x236ebcf61db17c8a {
          v1 = v1 - 1 & v1;
          continue;
        }
        v2 = *((v15 + -0x10) as *mut *mut u32);
        (**((*((v15 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v2);
        if v19 == 0x3615d19090c6957a && v4 == 0x236ebcf61db17c8a {
          v18 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v9[5],*v2,v2[1]);
          if (SUB168(v18,0) == 0 || ((**((SUB168(v18,8) + 0x18) as *mut *mut *const ()))(&mut v4), v19 != 0x6c066616908bed93 || v4 != -0x135d7eba670764fa)) {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2b,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v16 = *((SUB168(v18,0) + 0x30) as *mut u8) ^ 1;
          /* kuna: unstructured goto to label_100c631ec */ panic!("kuna: unstructured goto to label_100c631ec");
        }
        /* kuna: unstructured goto to label_100c63370 */ panic!("kuna: unstructured goto to label_100c63370");
      }
      if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v11 += 8;
      v14 = v14 + v11 & v12;
      v17 = *((v13 + v14) as *mut u64);
      v1 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v18,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v18,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v18,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v18,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v18,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v18,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v18,1)),-(v17 as u8 == SUB161(v18,0))))))))) & 0x8080808080808080;
    }
  }
  v16 = 0;
// label_100c631ec:
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v9);
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v5);
  *v23 = *v23 + 1;
  v11 = *v8;
  *v8 = v11 + -1;
  if v11 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(v6);
  }
  if a1 != 0 { // branch-flip
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(a0,0x1078097ba,0x2f,0x109551608);
    if v16 & 1 != 0 {
      return;
    }
  }
  else {
    if v16 & 1 != 0 {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(a0,0x107809789,0x31,0x1095515f0);
      *((a0 as i64 + 0x128) as *mut u8) = 0;
      return;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(a0,0x107809763,0x26,0x1095515d8);
  }
  memcpy(&mut v4,a0,0x130);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v5,0x1078078af,5);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_16;
  if v10 != core::ptr::null_mut__ {
    (*v10).field_0x0 = 1;
    (*v10).field_0x8 = 1;
    v6._0_8_ = v5;
    v6._8_8_ = v23;
    v22 = v24;
    if v21 == v7 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v7);
    }
    v8 = (v20 + v21 * 0x28) as *mut i64;
    *v8 = v6._0_8_ as i64;
    v8[1] = v6._8_8_ as i64;
    v8[2] = v22;
    v8[3] = v10 as i64;
    v8[4] = 0x109505fd8;
    v21 += 1;
    memcpy(a0,&mut v4,0x130);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_100c63370:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2b,0x1095468c0);
}

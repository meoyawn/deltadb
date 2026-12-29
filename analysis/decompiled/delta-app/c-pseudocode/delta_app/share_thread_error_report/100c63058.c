// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::share_thread_error_report
// Address: 0x100c63058; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app25share_thread_error_report(void *a0,long a1,unsigned long a2) // return-dupe x2
{
  unsigned long v1; // x12
  unsigned int *v2; // x23
  unsigned long v3; // tmp
  long v4; // stack - 0x1b0 | x8
  long *v5; // stack - 0x68 | x0 | x22
  char v6 [16]; // d0 | q0 | stack - 0x60 | stack - 0x68 | stack - 0x78 | stack - 0x80 | x0 | x21
  long v7; // stack - 0x100 | x8
  long *v8; // stack - 0x80 | x0 | x21 | x8
  long *v9; // stack - 0x68 | x0 | x22
  struct_16 *v10; // x0 | x20
  long v11; // x8
  unsigned long v12; // x9
  long v13; // x10
  unsigned long v14; // x11
  long v15; // x13
  unsigned char v16; // w23
  unsigned long v17; // d2
  unsigned __int128 v18; // q0 | x1:x0
  long v19; // stack - 0x1a8 | x9
  long v20; // stack - 0xf8 | x8
  long v21; // stack - 0xf0 | x22 | x8
  long v22; // stack - 0x58 | stack - 0x70 | x8 | x9
  long *v23; // stack - 0x60 | x1 | x8
  long v24; // stack - 0x58 | x8
  
  v8 = (long *)__RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a2);
  *(unsigned long *)v6 = v8;
  v18 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&v8[2],0x1095468a8);
  v23 = SUB168(v18,8);
  v9 = SUB168(v18,0);
  v9[0xad] = v9[0xad] + 1;
  v5 = v9;
  if (v9[0x81]) {
    v11 = 0;
    v12 = v9[0x7f];
    v13 = v9[0x7e];
    v18 = ZEXT816(0x1b1b1b1b1b1b1b1b);
    v14 = v12 & 0x3615d19090c6957a;
    v17 = *(unsigned long *)(v13 + v14);
    v1 = CONCAT17(-((char)((unsigned long)v17 >> 0x38) == SUB161(v18,7)),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == SUB161(v18,6)),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == SUB161(v18,5)),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == SUB161(v18,4)),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == SUB161(v18,3)),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == SUB161(v18,2)),CONCAT11(-((char)((unsigned long)v17 >> 8) == SUB161(v18,1)),-((char)v17 == SUB161(v18,0))))))))) & 0x8080808080808080;
    while( true ) {
      if (v1) {
        v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
        v15 = v13 + (v14 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v12) * -0x20;
        if (*(long *)(v15 + -0x18) != 0x3615d19090c6957a || *(long *)(v15 + -0x20) != 0x236ebcf61db17c8a) {
          v1 = v1 - 1 & v1;
          continue;
        }
        v2 = *(unsigned int **)(v15 + -0x10);
        (**(void **)(*(long *)(v15 + -8) + 0x18))(&v4,v2);
        if (v19 == 0x3615d19090c6957a && v4 == 0x236ebcf61db17c8a) {
          v18 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&v9[5],*v2,v2[1]);
          if ((!SUB168(v18,0)) || ((**(void **)(SUB168(v18,8) + 0x18))(&v4), v19 != 0x6c066616908bed93 || v4 != -0x135d7eba670764fa)) {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",4,"delta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x2b,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v16 = *(unsigned char *)(SUB168(v18,0) + 0x30) ^ 1;
          goto label_100c631ec;
        }
        goto label_100c63370;
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v17 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v17 >> 8) == '\xff'),-((char)v17 == '\xff')))))))),1) & 1) break;
      v11 += 8;
      v14 = v14 + v11 & v12;
      v17 = *(unsigned long *)(v13 + v14);
      v1 = CONCAT17(-((char)((unsigned long)v17 >> 0x38) == SUB161(v18,7)),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == SUB161(v18,6)),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == SUB161(v18,5)),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == SUB161(v18,4)),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == SUB161(v18,3)),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == SUB161(v18,2)),CONCAT11(-((char)((unsigned long)v17 >> 8) == SUB161(v18,1)),-((char)v17 == SUB161(v18,0))))))))) & 0x8080808080808080;
    }
  }
  v16 = 0;
label_100c631ec:
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v9);
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&v5);
  *v23 = *v23 + 1;
  v11 = *v8;
  *v8 = v11 + -1;
  if (!(v11 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(v6);
  if (a1) { // branch-flip
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(a0,0x1078097ba,0x2f,0x109551608);
    if (v16 & 1)
      return;
  }
  else {
    if (v16 & 1) {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(a0,0x107809789,0x31,0x1095515f0);
      ((char *)a0)[0x128] = 0;
      return;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(a0,0x107809763,0x26,0x1095515d8);
  }
  memcpy(&v4,a0,0x130);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v5,0x1078078af,5);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (v10) {
    v10->field_0x0 = 1;
    v10->field_0x8 = 1;
    *(long **)v6 = v5;
    *(long **)&v6[8] = v23;
    v22 = v24;
    if (v21 == v7)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&v7);
    v8 = (long *)(v20 + v21 * 0x28);
    *v8 = (long)*(unsigned long *)v6;
    v8[1] = (long)*(unsigned long *)&v6[8];
    v8[2] = v22;
    v8[3] = (long)v10;
    v8[4] = 0x109505fd8;
    v21 += 1;
    memcpy(a0,&v4,0x130);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
label_100c63370:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",4,"delta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x2b,0x1095468c0);
}

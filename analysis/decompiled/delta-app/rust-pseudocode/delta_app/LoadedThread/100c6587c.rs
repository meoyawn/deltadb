// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::LoadedThread>::has_active_work
// Address: 0x100c6587c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_Cs8hsSsqM5tuH_9delta_appNtB5_12LoadedThread15has_active_work(mut a0: i64, mut a1: i64) -> u64 // return-dupe
{
  let mut v1: u8; // stack - 0x240 | w8
  let mut v2: *mut i64; // stack - 0x50 | x10 | x8
  let mut v3: *mut i64; // stack - 0x50 | stack - 0x78 | x10 | x8
  let mut v4: *mut u8; // x1
  let mut v5: i64; // d0 | x0
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: [u8; 7]; // stack - 0x23f
  let mut v8: i64; // stack - 0x238 | x8 | x9
  let mut v9: u64; // stack - 0x230 | x1
  let mut v10: u64; // stack - 0x228 | x2
  let mut v11: u64; // stack - 0x220 | x0
  let mut v12: u64; // stack - 0x70 | x11
  let mut v13: *mut i64; // stack - 0x68 | x10
  let mut v14: i64; // stack - 0x60 | x9
  let mut v15: u64; // stack - 0x38 | stack - 0x58 | x12
  let mut v16: i64; // stack - 0x48 | x9
  let mut v17: u64; // stack - 0x38 | x12
  
  if *((a0 + 0x1528) as *mut u8) & 1 != 0 {
    return 1;
  }
  if *((a0 + 0x1520) as *mut i64) != 0 {
    return 1;
  }
  if __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread28has_local_worktree_creations() & 1 != 0 {
    return 1;
  }
  if *((a0 + 0x1529) as *mut u8) & 1 != 0 {
    return 1;
  }
  if *((a0 + 0x152a) as *mut u8) != b'\0' {
    return 1;
  }
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v1,a0);
  if v1 != b'\0' {
    if v1 != 0x7 {
      return 1;
    }
    (**((v8 + 0x20) as *mut *mut *const ()))(v11,v9,v10);
    return 1;
  }
  if __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread28has_active_interactive_shell(a0) & 1 != 0 {
    return 1;
  }
  if __RNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23has_pending_agent_input(a0) & 1 != 0 {
    return 1;
  }
  v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*((a0 + 0x14e0) as *mut u32),*((a0 + 0x14e4) as *mut u32));
  if (SUB168(v6,0) != 0 && ((**((SUB168(v6,8) + 0x18) as *mut *mut *const ()))(&mut v1), v8 == 0x2c2ddc0cbaf8233b && CONCAT71(v7,v1) == -0x6f5b45ec2bc705c3)) {
    if __RNvMs0_NtCs8hsSsqM5tuH_9delta_app13thread_uploadNtB5_12ThreadUpload15has_active_work(SUB168(v6,0)) & 1 != 0 {
      return 1;
    }
    v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*((a0 + 0x14c0) as *mut u32),*((a0 + 0x14c4) as *mut u32));
    if (SUB168(v6,0) != 0 && ((**((SUB168(v6,8) + 0x18) as *mut *mut *const ()))(&mut v1), v8 == -0x7496a58ddbd24834 && CONCAT71(v7,v1) == -0x5c0c68f4fe172c3c)) {
      if __RNvMs1_NtCs5yj3heXl1W2_12delta_common20cloud_runner_sessionNtB5_18CloudRunnerSession15has_active_work(SUB168(v6,0)) & 1 != 0 {
        return 1;
      }
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v1,a0);
      __RNvNtCsaMBZRxWanwt_11local_turns9subagents26attached_subagent_statuses(&mut v2,&mut v1,a1);
      v14 = v2 as i64 + v16 + 1;
      v13 = &mut v2[1];
      v5 = *v2;
      v12 = CONCAT17(-(0 <= v5),CONCAT16(-(b'\0' <= (((v5 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v5 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v5 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v5 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v5 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v5 as u64) >> 8) as u8)),-(b'\0' <= (v5 as u8))))))))) & 0x8080808080808080;
      v3 = v2;
      v15 = v17;
      v6 = __RNvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_4IterNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdNtBM_22AttachedSubagentStatusENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(&mut v3);
      v4 = SUB168(v6,8);
      v5 = SUB168(v6,0);
      while  {
        (v5 != 0 && (v4 != core::ptr::null_mut__))
      } {
        if 3 <= *v4 as u32 - 4 && *v4 != 0 {
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTReuEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v2);
          return 1;
        }
        v6 = __RNvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_4IterNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdNtBM_22AttachedSubagentStatusENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(&mut v3);
        v4 = SUB168(v6,8);
        v5 = SUB168(v6,0);
      }
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTReuEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v2);
      if *((a0 + 0x1500) as *mut i32) == 0 {
        return 0;
      }
      v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*((a0 + 0x1500) as *mut i32),*((a0 + 0x1504) as *mut u32));
      if (SUB168(v6,0) != 0 && ((**((SUB168(v6,8) + 0x18) as *mut *mut *const ()))(&mut v1), v8 == 0x622b2340d1d71ebf && CONCAT71(v7,v1) == -0x5a1f0f1fd87d22d2)) {
        return __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView15has_active_work(SUB168(v6,0),a1);
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x26,0x1095468c0);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x36,0x1095468c0);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
}

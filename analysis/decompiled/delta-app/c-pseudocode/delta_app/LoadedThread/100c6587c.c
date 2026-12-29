// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::LoadedThread>::has_active_work
// Address: 0x100c6587c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs3_Cs8hsSsqM5tuH_9delta_appNtB5_12LoadedThread15has_active_work(long a0,long a1) // return-dupe
{
  char v1; // stack - 0x240 | w8
  long *v2; // stack - 0x50 | x10 | x8
  long *v3; // stack - 0x50 | stack - 0x78 | x10 | x8
  unsigned char *v4; // x1
  long v5; // d0 | x0
  unsigned __int128 v6; // x1:x0
  undefined7 v7; // stack - 0x23f
  long v8; // stack - 0x238 | x8 | x9
  unsigned long v9; // stack - 0x230 | x1
  unsigned long v10; // stack - 0x228 | x2
  unsigned long v11; // stack - 0x220 | x0
  unsigned long v12; // stack - 0x70 | x11
  long *v13; // stack - 0x68 | x10
  long v14; // stack - 0x60 | x9
  unsigned long v15; // stack - 0x38 | stack - 0x58 | x12
  long v16; // stack - 0x48 | x9
  unsigned long v17; // stack - 0x38 | x12
  
  if (*(unsigned char *)(a0 + 0x1528) & 1)
    return 1;
  if (*(long *)(a0 + 0x1520))
    return 1;
  if (__RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread28has_local_worktree_creations() & 1)
    return 1;
  if (*(unsigned char *)(a0 + 0x1529) & 1)
    return 1;
  if (*(char *)(a0 + 0x152a))
    return 1;
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&v1,a0);
  if (v1) {
    if (v1 != '\a')
      return 1;
    (**(void **)(v8 + 0x20))(v11,v9,v10);
    return 1;
  }
  if (__RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread28has_active_interactive_shell(a0) & 1)
    return 1;
  if (__RNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23has_pending_agent_input(a0) & 1)
    return 1;
  v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*(unsigned int *)(a0 + 0x14e0),*(unsigned int *)(a0 + 0x14e4));
  if ((SUB168(v6,0)) && ((**(void **)(SUB168(v6,8) + 0x18))(&v1), v8 == 0x2c2ddc0cbaf8233b && CONCAT71(v7,v1) == -0x6f5b45ec2bc705c3)) {
    if (__RNvMs0_NtCs8hsSsqM5tuH_9delta_app13thread_uploadNtB5_12ThreadUpload15has_active_work(SUB168(v6,0)) & 1)
      return 1;
    v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*(unsigned int *)(a0 + 0x14c0),*(unsigned int *)(a0 + 0x14c4));
    if ((SUB168(v6,0)) && ((**(void **)(SUB168(v6,8) + 0x18))(&v1), v8 == -0x7496a58ddbd24834 && CONCAT71(v7,v1) == -0x5c0c68f4fe172c3c)) {
      if (__RNvMs1_NtCs5yj3heXl1W2_12delta_common20cloud_runner_sessionNtB5_18CloudRunnerSession15has_active_work(SUB168(v6,0)) & 1)
        return 1;
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v1,a0);
      __RNvNtCsaMBZRxWanwt_11local_turns9subagents26attached_subagent_statuses(&v2,&v1,a1);
      v14 = (long)v2 + v16 + 1;
      v13 = &v2[1];
      v5 = *v2;
      v12 = CONCAT17(-(0 <= v5),CONCAT16(-('\0' <= (char)((unsigned long)v5 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v5 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v5 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v5 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v5 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v5 >> 8)),-('\0' <= (char)v5)))))))) & 0x8080808080808080;
      v3 = v2;
      v15 = v17;
      v6 = __RNvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_4IterNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdNtBM_22AttachedSubagentStatusENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(&v3);
      v5 = SUB168(v6,0);
      v4 = SUB168(v6,8);
      while ((v5 && (v4))) {
        if (3 <= (unsigned int)*v4 - 4 && *v4) {
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTReuEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v2);
          return 1;
        }
        v6 = __RNvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_4IterNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdNtBM_22AttachedSubagentStatusENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(&v3);
        v5 = SUB168(v6,0);
        v4 = SUB168(v6,8);
      }
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTReuEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v2);
      if (!*(int *)(a0 + 0x1500))
        return 0;
      v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*(int *)(a0 + 0x1500),*(unsigned int *)(a0 + 0x1504));
      if ((SUB168(v6,0)) && ((**(void **)(SUB168(v6,8) + 0x18))(&v1), v8 == 0x622b2340d1d71ebf && CONCAT71(v7,v1) == -0x5a1f0f1fd87d22d2))
        return __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView15has_active_work(SUB168(v6,0),a1);
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",4,"delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x2f,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",4,"delta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x26,0x1095468c0);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",4,"delta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x36,0x1095468c0);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",4,"delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x2f,0x1095468c0);
}

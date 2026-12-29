// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::LoadedThread>::thread_view
// Address: 0x100c657b4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs3_Cs8hsSsqM5tuH_9delta_appNtB5_12LoadedThread11thread_view(unsigned int *a0,long a1,long a2)
{
  long v1; // stack - 0x30 | x8
  unsigned __int128 v2; // x1:x0
  long v3; // stack - 0x28 | x9
  
  if (!*(int *)(a1 + 0x1500)) {
    *a0 = 0;
    return;
  }
  v2 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 + 0x28,*(int *)(a1 + 0x1500),*(unsigned int *)(a1 + 0x1504));
  if ((SUB168(v2,0)) && ((**(void **)(SUB168(v2,8) + 0x18))(&v1), v3 == 0x622b2340d1d71ebf && v1 == -0x5a1f0f1fd87d22d2)) {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,SUB168(v2,0) + 0x30d8);
    return;
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",4,"delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x2f,0x1095468c0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

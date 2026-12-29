// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::report_window_task_failure
// Address: 0x100c638e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app26report_window_task_failure(mut a0: u64, mut a1: *mut (), mut a2: u64) // return-dupe x2
{
  let mut v1: [*mut i64; 39]; // stack - 0x300 | x0 | x22
  let mut v2: i64; // stack - 0x190 | w8 | w9 | x0 | x19 | x23 | x9
  let mut v3: i32; // stack - 0x190 | stack - 0x1c8 | w8
  let mut v4: u8; // stack - 0x59 | w8
  let mut v5: *mut u64; // stack - 0x58 | x22
  let mut v6: u64; // stack - 0x1a0 | x0
  let mut v7: *mut i64; // stack - 0x1a8 | x0 | x19
  let mut v8: *mut i64; // x0 | x19 | x22
  let mut v9: u64; // x0 | x19
  let mut v10: i64; // stack - 0x190 | tmp_ldxn | x0 | x23 | x8
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: u32; // stack - 0x18c | stack - 0x1c4 | w9
  let mut v13: *mut i64; // stack - 0x188 | stack - 0x1c0 | x0 | x10
  let mut v14: u64; // d0 | stack - 0x180 | stack - 0x1b8
  let mut v15: u64; // q0 | stack - 0x178 | stack - 0x1b0
  let mut v16: *mut i64; // stack - 0x198 | x1 | x8
  let mut v17: *mut i64; // stack - 0x188 | x1 | x10 | x8
  let mut v18: u64; // d0 | stack - 0x180
  let mut v19: u64; // q0 | stack - 0x178
  let mut v20: *mut i32; // stack - 0x50 | x8
  let mut v21: *mut u8; // stack - 0x48 | x8
  
  v8 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a2) as *mut i64;
  v1[0] = v8;
  v11 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v8[2],0x1095468a8);
  v17 = SUB168(v11,8);
  v10 = SUB168(v11,0);
  *((v10 + 0x568) as *mut i64) = *((v10 + 0x568) as *mut i64) + 1;
  v2 = v10;
  __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(a1,v10);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v10);
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v2);
  *v17 = *v17 + 1;
  v10 = *v8;
  *v8 = v10 + -1;
  if v10 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(v1);
  }
  memcpy(v1,a1,0x130);
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v2,a0);
  if v2 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v2);
    v9 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x107806d30,0xf,&mut v2);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8hsSsqM5tuH_9delta_app(v1);
    v2 = v9;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
    return;
  }
  v14 = v18;
  v15 = v19;
  v3 = v2 as i32;
  v12 = v2._4_4_;
  v13 = v17;
  memcpy(&mut v2,a1,0x130);
  v8 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a2) as *mut i64;
  v7 = v8;
  v11 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v8[2],0x109547db8);
  v16 = SUB168(v11,8);
  v6 = SUB168(v11,0);
  v4 = 0;
  v20 = &mut v3;
  v21 = &mut v4;
  v5 = &mut v2;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v6,&mut v3,_delta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x16,&mut v5,0x109549688);
  if v4 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if v2 != 2 || v17 != core::ptr::null_mut__ {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8hsSsqM5tuH_9delta_app(&mut v2);
  }
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v6);
  *v16 = *v16 + 1;
  v10 = *v8;
  *v8 = v10 + -1;
  if v10 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&mut v7);
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
  if v13 == 0xffffffffffffffff as *mut i64 {
    return;
  }
  v10 = v13[1];
  v13[1] = v10 + -1;
  LORelease();
  if v10 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
  return;
}

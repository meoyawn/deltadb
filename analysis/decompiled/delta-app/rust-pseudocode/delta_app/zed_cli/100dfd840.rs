// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::zed_cli::zed_not_installed_report
// Address: 0x100dfd840; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app7zed_cli24zed_not_installed_report(mut a0: *mut ())
{
  let mut v1: [u8; 176]; // stack - 0x1a0
  let mut v2: [u8; 16]; // q0 | stack - 0x58
  let mut v3: i64; // stack - 0xf0 | x8
  let mut v4: *mut struct_16; // x0 | x20
  let mut v5: *mut u64; // x8
  let mut v6: i64; // stack - 0xe8 | x8
  let mut v7: i64; // stack - 0xe0 | x22 | x8
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x58 | stack - 0x70
  let mut v9: u64; // stack - 0x48 | stack - 0x60 | x8 | x9
  let mut v10: u64; // stack - 0x48 | x8
  
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v1,_Zed_isn_t_installed_Install_Zed_usr_local_bin_zed_local_bin_zedZed_appZed_Preview_appZed_Nightly_appContents_MacOS_cliDelta_hit_an_internal_error_loading_this_project_s_saved_changes__They_haven_t_been_discarded__and_other_threads_still_work__Open_View_Logs_to_share_details_with_the_Delta_team_for_recovery_help_worktree_load_invalid_historyhistory_replayfinishedsupersededthe_thread_s_history_was_reset__reconnect_for_a_fresh_snapshotInstalls_this_app_s_command_line_tool_in__usr_local_bin_delta::InstallCliUser_Blocked_by_Model_AccessstringOnboarding_StartedOnboarding_Milestone_ReachedOnboarding_CompletedAuthentication_StartedAuthentication_CompletedAuthentication_CancelledAuthentication_Failedstruct_HostedCompactionMetadatastruct_CompactionItemstruct_CompactionMetadatahistory_idtimeline_idOnboarding_Screen_ViewedTimelineIdInitializeXcodeLicenseErrorFilesystemsourceContentUnavailableMaterializationIncompleteReconciliationRetryExhaustedWatchCreateCheckoutRepositoryOpenCheckoutRepositoryUnbornCheckoutActorExitedDirectoryDivergedHistoryIdDeltaBatchIdWorktreeId_,0x14,0x109560590);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v2,_Install_Zed_usr_local_bin_zed_local_bin_zedZed_appZed_Preview_appZed_Nightly_appContents_MacOS_cliDelta_hit_an_internal_error_loading_this_project_s_saved_changes__They_haven_t_been_discarded__and_other_threads_still_work__Open_View_Logs_to_share_details_with_the_Delta_team_for_recovery_help_worktree_load_invalid_historyhistory_replayfinishedsupersededthe_thread_s_history_was_reset__reconnect_for_a_fresh_snapshotInstalls_this_app_s_command_line_tool_in__usr_local_bin_delta::InstallCliUser_Blocked_by_Model_AccessstringOnboarding_StartedOnboarding_Milestone_ReachedOnboarding_CompletedAuthentication_StartedAuthentication_CompletedAuthentication_CancelledAuthentication_Failedstruct_HostedCompactionMetadatastruct_CompactionItemstruct_CompactionMetadatahistory_idtimeline_idOnboarding_Screen_ViewedTimelineIdInitializeXcodeLicenseErrorFilesystemsourceContentUnavailableMaterializationIncompleteReconciliationRetryExhaustedWatchCreateCheckoutRepositoryOpenCheckoutRepositoryUnbornCheckoutActorExitedDirectoryDivergedHistoryIdDeltaBatchIdWorktreeId_,0xb);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_16;
  if v4 != core::ptr::null_mut__ {
    (*v4).field_0x0 = 1;
    (*v4).field_0x8 = 1;
    v8._0_16_ = v2._0_16_;
    v9 = v10;
    if v7 == v3 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v3);
    }
    v5 = (v6 + v7 * 0x28) as *mut u64;
    *v5 = v8._0_8_;
    v5[1] = v8._8_8_;
    v5[2] = v9;
    v5[3] = v4 as u64;
    v5[4] = 0x109506218;
    v7 += 1;
    memcpy(a0,v1,0x130);
    *((a0 as i64 + 0x128) as *mut u8) = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

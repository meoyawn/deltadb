// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::zed_cli::zed_not_installed_report
// Address: 0x100dfd840; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app7zed_cli24zed_not_installed_report(void *a0)
{
  char v1 [176]; // stack - 0x1a0
  char v2 [16]; // q0 | stack - 0x58
  long v3; // stack - 0xf0 | x8
  struct_16 *v4; // x0 | x20
  unsigned long *v5; // x8
  long v6; // stack - 0xe8 | x8
  long v7; // stack - 0xe0 | x22 | x8
  char v8 [16]; // d0 | q0 | stack - 0x58 | stack - 0x70
  unsigned long v9; // stack - 0x48 | stack - 0x60 | x8 | x9
  unsigned long v10; // stack - 0x48 | x8
  
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v1,"Zed isn\'t installed.Install Zed/usr/local/bin/zed.local/bin/zedZed.appZed Preview.appZed Nightly.appContents/MacOS/cliDelta hit an internal error loading this project\'s saved changes. They haven\'t been discarded, and other threads still work. Open View Logs to share details with the Delta team for recovery help.worktree_load_invalid_historyhistory_replayfinishedsupersededthe thread\'s history was reset; reconnect for a fresh snapshotInstalls this app\'s command-line tool in /usr/local/bin.delta::InstallCliUser Blocked by Model AccessstringOnboarding StartedOnboarding Milestone ReachedOnboarding CompletedAuthentication StartedAuthentication CompletedAuthentication CancelledAuthentication Failedstruct HostedCompactionMetadatastruct CompactionItemstruct CompactionMetadatahistory_idtimeline_idOnboarding Screen ViewedTimelineIdInitializeXcodeLicenseErrorFilesystemsourceContentUnavailableMaterializationIncompleteReconciliationRetryExhaustedWatchCreateCheckoutRepositoryOpenCheckoutRepositoryUnbornCheckoutActorExitedDirectoryDivergedHistoryIdDeltaBatchIdWorktreeId",0x14,0x109560590);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v2,"Install Zed/usr/local/bin/zed.local/bin/zedZed.appZed Preview.appZed Nightly.appContents/MacOS/cliDelta hit an internal error loading this project\'s saved changes. They haven\'t been discarded, and other threads still work. Open View Logs to share details with the Delta team for recovery help.worktree_load_invalid_historyhistory_replayfinishedsupersededthe thread\'s history was reset; reconnect for a fresh snapshotInstalls this app\'s command-line tool in /usr/local/bin.delta::InstallCliUser Blocked by Model AccessstringOnboarding StartedOnboarding Milestone ReachedOnboarding CompletedAuthentication StartedAuthentication CompletedAuthentication CancelledAuthentication Failedstruct HostedCompactionMetadatastruct CompactionItemstruct CompactionMetadatahistory_idtimeline_idOnboarding Screen ViewedTimelineIdInitializeXcodeLicenseErrorFilesystemsourceContentUnavailableMaterializationIncompleteReconciliationRetryExhaustedWatchCreateCheckoutRepositoryOpenCheckoutRepositoryUnbornCheckoutActorExitedDirectoryDivergedHistoryIdDeltaBatchIdWorktreeId",0xb);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (v4) {
    v4->field_0x0 = 1;
    v4->field_0x8 = 1;
    memcpy(&v8,&v2,0x10);
    v9 = v10;
    if (v7 == v3)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&v3);
    v5 = (unsigned long *)(v6 + v7 * 0x28);
    *v5 = *(unsigned long *)v8;
    v5[1] = *(unsigned long *)&v8[8];
    v5[2] = v9;
    v5[3] = (unsigned long)v4;
    v5[4] = 0x109506218;
    v7 += 1;
    memcpy(a0,v1,0x130);
    ((char *)a0)[0x128] = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

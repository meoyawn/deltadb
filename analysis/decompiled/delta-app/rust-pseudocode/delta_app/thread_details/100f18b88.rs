// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_details::worktree_list_label
// Address: 0x100f18b88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app14thread_details19worktree_list_label(mut a0: *mut u64, mut a1: u64, mut a2: i64, mut a3: u64)
{
  let mut v1: *mut struct_40; // x0
  let mut v2: *mut u32; // x0
  
  if a3 & 1 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut struct_40;
    if v1 != core::ptr::null_mut__ {
      (*v1).field_0x8 = 0xa680;
      (*v1).field_0x0 = dat_107bb6a13;
      *a0 = 10;
      a0[1] = v1 as u64;
      a0[2] = 10;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
  }
  else {
    if a2 != 0 {
      __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(a0,a1,a2,___RepositoriesDelta_worktrees_with_the_same_historyDelta_worktrees_with_linked_historiesThreadUser_messagesAssistant_messagesThinking_blocksTool_callsShell_blocksCharactersTranscriptStatisticsUnavailable_StatisticsModelInput_tokensOutput_tokensCache_creation_input_tokensCache_read_input_tokensTotal_context_tokensLatest_Model_RequestUnavailableToken_usageGenerated_titleSummaryTopicsGoalsStaleFreshFreshnessGenerated_MetadataSearch_metadata_has_not_been_generated_for_this_thread_yet_No_commits___,2); // tail-call
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
    if v2 != core::ptr::null_mut__ {
      *v2 = 0x656e6f4e;
      *a0 = 4;
      a0[1] = v2 as u64;
      a0[2] = 4;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

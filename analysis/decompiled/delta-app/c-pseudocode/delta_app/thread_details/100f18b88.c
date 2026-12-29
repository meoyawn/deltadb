// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_details::worktree_list_label
// Address: 0x100f18b88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app14thread_details19worktree_list_label(unsigned long *a0,unsigned long a1,long a2,unsigned long a3)
{
  struct_40 *v1; // x0
  unsigned int *v2; // x0
  
  if (a3 & 1) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (struct_40 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1);
    if (v1) {
      v1->field_0x8 = 0xa680;
      v1->field_0x0 = dat_107bb6a13;
      *a0 = 10;
      a0[1] = (unsigned long)v1;
      a0[2] = 10;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
  }
  else {
    if (a2) {
      __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(a0,a1,a2,", RepositoriesDelta worktrees with the same historyDelta worktrees with linked historiesThreadUser messagesAssistant messagesThinking blocksTool callsShell blocksCharactersTranscriptStatisticsUnavailable StatisticsModelInput tokensOutput tokensCache creation input tokensCache read input tokensTotal context tokensLatest Model RequestUnavailableToken usageGenerated titleSummaryTopicsGoalsStaleFreshFreshnessGenerated MetadataSearch metadata has not been generated for this thread yet.No commits/.",2); // tail-call
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1);
    if (v2) {
      *v2 = 0x656e6f4e;
      *a0 = 4;
      a0[1] = (unsigned long)v2;
      a0[2] = 4;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

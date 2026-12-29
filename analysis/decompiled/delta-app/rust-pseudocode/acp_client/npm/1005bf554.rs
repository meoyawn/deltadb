// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::npm::InstallOutcome<(acp_client::npm::InstalledAgent, delta_fs::TempDir)>>::into_result
// Address: 0x1005bf554; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeTNtB5_14InstalledAgentNtCsljYkpZbVMBP_8delta_fs7TempDirEE11into_resultCs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut struct_144)
{
  let mut v1: *mut u64; // x19
  let mut v2: *mut *const (); // pc | x8
  let mut v3: i64; // x1 | x20 | x9
  let mut v4: *mut i64; // x20
  
  v3 = (*a1).field_0x0;
  v4 = &mut (*a1).field_0x8;
  (*a1).field_0x0 = -2;
  if v3 == -2 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_installer_result_is_consumed_oncethe_session_s_thread_mounts_are_stoppedthe_session_s_standalone_worktree_runtime_is_stoppedselect_an_organization_in_Delta_before_creating_a_shared_worktreeThe_account_is_signing_out__Retry_after_the_transition_finishes_managed_repositories_directory_has_no_parentbuffer_space_exhausted__sending_this_messages_would_overflow_the_stateEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finished___delta_version0_20_1tenant_urlzed_usernamegithub_username75dff9f48f574e4bd6b1faabb552a711e7ac8f9dstable_,0x21,0x1095234f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *a0 = v3;
  memcpy(&mut a0[1],v4,0x150);
  __RNvXs3_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeTNtB5_14InstalledAgentNtCsljYkpZbVMBP_8delta_fs7TempDirEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(a1);
  v3 = (*a1).field_0x0;
  if v3 != -2 {
    if v3 != -1 {
      if v3 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v4,v3,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordECs8hsSsqM5tuH_9delta_app(&mut (*a1).field_0x10[8]);
      if (*a1).field_0xf8 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x100,(*a1).field_0xf8,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsljYkpZbVMBP_8delta_fs7TempDirECs8hsSsqM5tuH_9delta_app(&mut (*a1).field_0x108[8]);
      v3 = (*a1).field_0x158;
      v1 = (*a1).field_0x160;
      v2 = *v1 as *mut *const ();
      /* kuna: unstructured goto to label_1005bf5bc */ panic!("kuna: unstructured goto to label_1005bf5bc");
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm12InstallErrorECs8hsSsqM5tuH_9delta_app(v4);
  }
  v3 = (*a1).field_0x158;
  v1 = (*a1).field_0x160;
  v2 = *v1 as *mut *const ();
// label_1005bf5bc:
  if v2 != core::ptr::null_mut__ {
    (*v2)(v3);
  }
  if v1[1] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v1[1],v1[2]); // tail-call
    return;
  }
  return;
}

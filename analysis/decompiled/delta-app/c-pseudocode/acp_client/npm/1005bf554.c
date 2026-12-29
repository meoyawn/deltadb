// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::npm::InstallOutcome<(acp_client::npm::InstalledAgent, delta_fs::TempDir)>>::into_result
// Address: 0x1005bf554; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeTNtB5_14InstalledAgentNtCsljYkpZbVMBP_8delta_fs7TempDirEE11into_resultCs8hsSsqM5tuH_9delta_app(long *a0,struct_144 *a1)
{
  unsigned long *v1; // x19
  void *v2; // pc | x8
  long v3; // x1 | x20 | x9
  long *v4; // x20
  
  v3 = a1->field_0x0;
  v4 = &a1->field_0x8;
  a1->field_0x0 = -2;
  if (v3 == -2)
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("installer result is consumed oncethe session\'s thread mounts are stoppedthe session\'s standalone worktree runtime is stoppedselect an organization in Delta before creating a shared worktreeThe account is signing out. Retry after the transition finishes.managed repositories directory has no parentbuffer space exhausted; sending this messages would overflow the stateEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finished://delta_version0.20.1tenant_urlzed_usernamegithub_username75dff9f48f574e4bd6b1faabb552a711e7ac8f9dstable",0x21,0x1095234f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *a0 = v3;
  memcpy(&a0[1],v4,0x150);
  __RNvXs3_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeTNtB5_14InstalledAgentNtCsljYkpZbVMBP_8delta_fs7TempDirEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(a1);
  v3 = a1->field_0x0;
  if (v3 != -2) {
    if (v3 != -1) {
      if (v3)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v4,v3,1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordECs8hsSsqM5tuH_9delta_app(&a1->field_0x10[8]);
      if (a1->field_0xf8)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x100,a1->field_0xf8,1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsljYkpZbVMBP_8delta_fs7TempDirECs8hsSsqM5tuH_9delta_app(&a1->field_0x108[8]);
      v3 = a1->field_0x158;
      v1 = a1->field_0x160;
      v2 = (void *)*v1;
      goto label_1005bf5bc;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm12InstallErrorECs8hsSsqM5tuH_9delta_app(v4);
  }
  v3 = a1->field_0x158;
  v1 = a1->field_0x160;
  v2 = (void *)*v1;
label_1005bf5bc:
  if (v2)
    (*v2)(v3);
  if (v1[1]) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v1[1],v1[2]); // tail-call
    return;
  }
  return;
}

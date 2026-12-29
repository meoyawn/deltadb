// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::external_edits::WorktreeChangesBaseline>::capture
// Address: 0x1053bd06c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCsd3o7nXBhynO_6thread14external_editsNtB2_23WorktreeChangesBaseline7capture(void *a0)
{
  char v1 [16]; // q0 | stack - 0x30
  long v2; // x9
  char v3 [16]; // q1 | stack - 0x20
  
  v2 = ((long *)a0)[5];
  if (*(unsigned long *)(v2 + 0x10) <= 0x7ffffffffffffffe) {
    *(unsigned __int128 *)v1 = *(char (*)[16])(v2 + 0xa8);
    *(unsigned __int128 *)v3 = *(char (*)[16])(v2 + 0xb8);
    __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtNtB8_8worktree8WorktreeE6updateNtNtCsd3o7nXBhynO_6thread14external_edits23WorktreeChangesBaselineNCNvMB1o_B1m_7capture0EB1q_(a0,v1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aacb0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

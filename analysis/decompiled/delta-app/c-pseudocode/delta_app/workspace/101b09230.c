// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::workspace::Workspace>::newest_thread
// Address: 0x101b09230; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace13newest_thread(unsigned long *a0,void *a1)
{
  long v1; // x9
  unsigned long v2; // q0
  unsigned long v3; // d1
  unsigned long v4; // q1
  
  if (((long *)a1)[0x37]) {
    v1 = ((long *)a1)[0x36] + ((long *)a1)[0x37] * 0x5c0;
    v2 = *(unsigned long *)(v1 + -0x38);
    v3 = *(unsigned long *)(v1 + -0x30);
    v4 = *(unsigned long *)(v1 + -0x28);
    *a0 = *(unsigned long *)(v1 + -0x40);
    a0[1] = v2;
    a0[2] = v3;
    a0[3] = v4;
    v2 = *(unsigned long *)(v1 + -0x18);
    a0[4] = *(unsigned long *)(v1 + -0x20);
    a0[5] = v2;
    return;
  }
  *(char *)&a0[1] = 2;
  return;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::stub::Stub<deltadb::worktree::Worktree>>::on_timeline
// Address: 0x1029970b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs3D23YHuNlAj_7deltadb4stubINtB2_4StubNtCsd3o7nXBhynO_6thread10ThreadDataE11on_timelineCs8IpwkmZUuEM_11thread_view(unsigned long *a0,void *a1,unsigned long *a2)
{
  unsigned long v1; // q0
  unsigned long v2; // d1
  unsigned long v3; // q1
  
  *(char (*)[16])&a0[8] = *(char (*)[16])((long)a1 + 0x40);
  __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&a0[10],(long)a1 + 0x50);
  (*(void *)*((unsigned long **)a1)[4])(&a0[4],(long)a1 + 0x38,((unsigned long *)a1)[5],((unsigned long *)a1)[6]);
  v1 = a2[1];
  v2 = a2[2];
  v3 = a2[3];
  *a0 = *a2;
  a0[1] = v1;
  a0[2] = v2;
  a0[3] = v3;
  return;
}

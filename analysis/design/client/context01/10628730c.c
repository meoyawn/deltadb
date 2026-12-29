// Generated c pseudocode; not original source.
// Address: 0x10628730c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(void *a0) // return-dupe
{
  long v1; // stack - 0x30 | x8
  char v2 [16]; // q0 | stack - 0x28
  unsigned long v3; // stack - 0x18 | x8
  
  v1 = ((long *)a0)[5];
  ((unsigned long *)a0)[5] = 0;
  if (!v1)
    return;
  *(unsigned __int128 *)v2 = *(char (*)[16])((long)a0 + 0x30);
  v3 = ((unsigned long *)a0)[8];
  __RINvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB6_8Timeline21emit_worktree_changesINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB8_7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB8_(((unsigned long *)a0)[1],&v1);
  return;
}

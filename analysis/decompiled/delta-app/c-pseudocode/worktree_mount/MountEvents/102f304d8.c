// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountEvents>::subscribe
// Address: 0x102f304d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents9subscribe(void *a0)
{
  char v1; // w24
  unsigned long *v2; // stack - 0x60 | x22
  unsigned int v3; // w24
  long v4; // x25
  unsigned __int128 v5; // x1:x0
  char v6; // stack - 0x58 | w24
  
  v5 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEBQ_();
  if (((long *)a0)[2]) { // branch-flip
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if (!(dat_109a3e160 & 0x7fffffffffffffff)) goto label_102f30528;
label_102f305bc:
    v3 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() ^ 1;
    v1 = v3;
    if (((char *)a0)[0x18]) goto label_102f305cc;
label_102f30534:
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE6retainNCNvMsd_B1D_NtB1D_11MountEvents9subscribe0EB1D_((long)a0 + 0x20);
    v4 = ((long *)a0)[6];
    if (v4 == ((long *)a0)[4])
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE8grow_oneB1K_((long)a0 + 0x20);
    *(long *)(((long *)a0)[5] + v4 * 8) = SUB168(v5,0);
    ((long *)a0)[6] = v4 + 1;
    if ((v3 & 1) || (!(dat_109a3e160 & 0x7fffffffffffffff))) {
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)((long)a0 + 0x10)); // return-dupe
      return SUB168(v5,8);
    }
  }
  else {
    __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs22YO9kUvf1T_14worktree_mount((long)a0 + 0x10);
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if (dat_109a3e160 & 0x7fffffffffffffff) goto label_102f305bc;
label_102f30528:
    v3 = 0;
    v1 = 0;
    if (!((char *)a0)[0x18]) goto label_102f30534;
label_102f305cc:
    v6 = v1;
    v2 = (unsigned long *)((long)a0 + 0x10);
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x2b,&v2,0x10967f950,0x10967fa50);
  }
  if (!(__RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1))
    ((char *)a0)[0x18] = 1;
  __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)((long)a0 + 0x10));
  return SUB168(v5,8);
}

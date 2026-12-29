// Generated c pseudocode; not original source.
// Address: 0x102f5de30; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXs1_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(long *a0,long *a1)
{
  unsigned long *v1; // x21
  unsigned long v2; // x21 | x22 | x8
  long v3; // stack - 0x50 | x0
  long v4; // x0 | x1
  long *v5; // x0 | x20 | x23
  unsigned long v6; // x22
  unsigned long v7; // stack - 0x48
  
  v6 = a0[4];
  v5 = *a0;
  v2 = a0[1];
  if (v6 <= 1)
    v2 = v6;
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v3,a1,v2);
  if (v3 == 2) {
    if (v6 <= 1)
      v5 = a0;
    if (!v2)
      return 0;
    v1 = &v5[v2 * 4];
    while( true ) {
      v4 = a1[2];
      if (*a1 == v4) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v4,1,1,1);
        v4 = a1[2];
      }
      *(char *)(a1[1] + v4) = 0x92;
      a1[2] = v4 + 1;
      __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v3,a1,*v5);
      if (v3 != 2) break;
      v4 = __RINvXsC_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_7ActorIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v5[1],a1);
      if (v4)
        return v4;
      v5 = &v5[4];
      if (v5 == v1)
        return 0;
    }
  }
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs22YO9kUvf1T_14worktree_mount(v3,v7); // tail-call
}

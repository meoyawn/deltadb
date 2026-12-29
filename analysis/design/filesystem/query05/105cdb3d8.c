// Generated c pseudocode; not original source.
// Address: 0x105cdb3d8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb8worktree22resolve_symlink_target(unsigned long *a0,void *a1,char (*a2)[16],long *a3)
{
  long *v1; // stack - 0xa0 | x22
  long *v2; // stack - 0xa0 | x22
  undefined7 v3; // stack - 0x68
  char v4 [16]; // q0 | stack - 0x90
  long v5; // d0 | stack - 0x61 | tmp_ldxn | x8
  long v6; // q0 | stack - 0x51 | tmp_ldxn | x0 | x8
  void *v7; // x21
  long v8; // d0 | q0 | stack - 0x59
  unsigned long v9; // stack - 0x98 | x2
  char v10 [16]; // q1 | stack - 0x80
  unsigned long v11; // stack - 0x70 | x8
  char v12; // stack - 0x61
  char v13; // stack - 0x60
  char v14; // stack - 0x59
  long v15; // stack - 0x40 | x8
  unsigned long v16; // stack - 0x38
  
  *(unsigned __int128 *)v4 = *a2;
  *(unsigned __int128 *)v10 = a2[1];
  v11 = *(unsigned long *)a2[2];
  v15 = ((long *)a1)[0x27] + 0x10;
  v16 = 0;
  v13 = 2;
  v6 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v3,v4);
  if ((v6) && (*(char *)(v6 + 0x70) == '\x04')) {
    v5 = **(long **)(v6 + 0xa8);
    **(long **)(v6 + 0xa8) = v5 + 1;
    if (v5 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x105cdb520))(); // jump-as-call
      return;
    }
    v1 = *(long **)(v6 + 0xa8);
    v9 = *(unsigned long *)(v6 + 0xb0);
    v2 = v1;
    if (v9 == a3[2]) {
      v7 = (void *)a3[1];
      if (!memcmp(&v1[2],v7,v9)) {
        v6 = *v1;
        *v1 = v6 + -1;
        LORelease();
        if (v6 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetE9drop_slowBK_(&v2);
        }
        *a0 = 1;
        if (!*a3)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*a3,1);
        return;
      }
    }
    v6 = *v1;
    *v1 = v6 + -1;
    LORelease();
    if (v6 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetE9drop_slowBK_(&v2);
    }
  }
  v5 = *a3;
  v8 = a3[1];
  v12 = (char)v5;
  v14 = (char)v8;
  v6 = a3[2];
  *(char *)&a0[1] = 0xff;
  *(unsigned long *)((long)a0 + 9) = CONCAT17(v12,v3);
  *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v14,(undefined7)((unsigned long)v5 >> 8));
  a0[3] = v8;
  a0[4] = v6;
  *a0 = 2;
  return;
}

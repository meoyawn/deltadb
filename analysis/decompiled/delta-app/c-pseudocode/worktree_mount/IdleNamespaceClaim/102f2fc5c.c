// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::IdleNamespaceClaim>::archive
// Address: 0x102f2fc5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs9_Cs22YO9kUvf1T_14worktree_mountNtB5_18IdleNamespaceClaim7archive(struct_133 *a0,void *a1)
{
  char v1 [328]; // stack - 0x198
  char v2 [16]; // stack - 0xc70
  long *v3; // stack - 0xc98 | x23
  char v4 [2752]; // stack - 0xc60
  long *v5; // stack - 0xc88 | x8
  long v6; // tmp_ldxn | x8 | x9
  char (*v7)[16]; // x0 | x20
  long *v8; // stack - 0xc98 | x23
  char v9 [16]; // d0 | q0
  unsigned long v10; // stack - 0xc80 | x9
  unsigned short v11; // stack - 0xc78 | w8
  char (*v12)[16]; // stack - 0x1a0 | x0 | x20
  char v13; // stack - 0x50
  char v14 [8]; // q0 | stack - 0xc90
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8);
  if (v7) { // branch-flip
    *(unsigned long *)&v9[8] = 1;
    *(unsigned long *)v9 = 1;
    *v7 = *(unsigned __int128 *)v9;
    *(unsigned long *)v7[1] = 0;
    v7[2][0] = 0;
    *(unsigned long *)&v7[2][8] = 0;
    v7[3][8] = 0;
    *(unsigned long *)v7[4] = 0;
    v7[5][0] = 0;
    v7[5][8] = 0;
    v6 = *(long *)*v7;
    *(long *)*v7 = v6 + 1;
    if (0 <= v6) {
      v11 = ((unsigned short *)a1)[0x20];
      v8 = ((long **)a1)[4];
      v6 = *v8;
      *v8 = v6 + 1;
      if (0 <= v6) {
        *(unsigned __int128 *)v14 = *(char (*)[16])((long)a1 + 0x28);
        v6 = *((long **)a1)[6];
        *((long **)a1)[6] = v6 + 1;
        if (0 <= v6) {
          v10 = ((unsigned long *)a1)[7];
          v3 = v8;
          memcpy(v1,a1,0x148);
          v12 = v7;
          v13 = 0;
          __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs9_Cs22YO9kUvf1T_14worktree_mountNtB1a_18IdleNamespaceClaim7archive0EB1a_(v2,&v3,v4,0x10967fa08);
          __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs22YO9kUvf1T_14worktree_mount(v2);
          a0->field_0x0 = v7;
          a0->field_0x10 = 0;
          v6 = *v8;
          *v8 = v6 + -1;
          LORelease();
          if (v6 != 1) { // branch-flip
            v6 = *v5;
            *v5 = v6 + -1;
            LORelease();
          }
          else {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&v3);
            v6 = *v5;
            *v5 = v6 + -1;
            LORelease();
          }
          if (v6 != 1)
            return;
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&v5);
          return;
        }
      }
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
  }
  (*(void *)SoftwareBreakpoint(1,0x102f2fdd4))(); // jump-as-call
  return;
}

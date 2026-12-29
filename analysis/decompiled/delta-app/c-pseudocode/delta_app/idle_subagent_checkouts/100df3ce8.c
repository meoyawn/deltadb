// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::idle_subagent_checkouts::IdleSubagentCheckouts>::record_use
// Address: 0x100df3ce8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkoutsNtB4_21IdleSubagentCheckouts10record_use(void *a0,unsigned long *a1,long *a2)
{
  unsigned long v1; // d0 | stack - 0x250 | w8
  char v2 [256]; // stack - 0x1c8
  char v3 [16]; // q1 | stack - 0xb8
  unsigned long v4; // d0 | stack - 0x210
  long v5; // tmp_ldxn | x22 | x8
  long v6; // tmp_ldxn | x20 | x8
  void *v7; // x0 | x21
  unsigned long *v8; // x0
  int v9; // w9
  long v10; // d8 | x9
  int v11; // w10
  unsigned long v12; // stack - 0x1d8 | x21
  unsigned long v13; // stack - 0x1d0 | x22
  char v14 [16]; // q0
  unsigned long v15; // q0 | stack - 0x248 | w11
  char v16 [16]; // q1 | stack - 0x240
  char v17 [16]; // q0 | stack - 0x230
  unsigned long v18; // stack - 0x220 | x10
  long v19; // stack - 0x218 | x8
  unsigned long v20; // q0 | stack - 0x208
  char v21 [16]; // q1 | stack - 0x200
  char v22 [16]; // q0 | stack - 0x1f0
  unsigned long v23; // stack - 0x1e0 | x8
  unsigned long v24; // stack - 0x1d8 | x21
  unsigned long v25; // stack - 0x1d0 | x22
  char v26; // stack - 0xc8
  char v27 [16]; // q2 | stack - 0xa8
  char v28 [16]; // q4 | stack - 0x98
  char v29 [16]; // q3 | stack - 0x88
  unsigned long v30; // d1 | stack - 0x78
  unsigned long v31; // q1 | stack - 0x70
  unsigned long v32; // d2 | stack - 0x68
  unsigned long v33; // q2 | stack - 0x60
  unsigned long v34; // stack - 0x58 | x8
  
  (**(void **)(((long *)a0)[0xc] + 0x18))(&v1,((long *)a0)[0xb] + (*(long *)(((long *)a0)[0xc] + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10);
  v11 = (int)(unsigned int)v1 >> 0xd;
  v9 = v11 + -1;
  if (1 <= v11) // branch-flip
    v11 = 0;
  else {
    v11 = (unsigned int)(1U - v11) / 400 + 1;
    v9 += v11 * 400;
    v11 *= -0x23ab1;
  }
  v19 = ((v1 >> 0x20) + (int)(((((unsigned int)v1 >> 4 & 0x1ff) + v11) - v9 / 100) + (v9 * 0x5b5 >> 2) + (v9 / 100 >> 2) + -0xaf93b) * 0x15180L) * 1000 + (unsigned long)(unsigned int)v15 / 1000000;
  v10 = *(long *)(((long *)a0)[5] + 0x10);
  v1 = *a1;
  v15 = a1[1];
  *(unsigned __int128 *)v16 = *(char (*)[16])&a1[2];
  *(unsigned __int128 *)v17 = *(char (*)[16])&a1[4];
  v18 = a1[6];
  v5 = **(long **)(v10 + 0x548);
  **(long **)(v10 + 0x548) = v5 + 1;
  if (0 <= v5) {
    v12 = *(unsigned long *)(v10 + 0x548);
    v5 = **(long **)(v10 + 0x558);
    **(long **)(v10 + 0x558) = v5 + 1;
    if (0 <= v5) {
      v13 = *(unsigned long *)(v10 + 0x558);
      __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage13enqueue_writeTINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtB8_7history22HistoricalWorktreeFileNtCs6SvTSpOxgPN_6anyhow5ErrorEINtNtCshxvaOLs88l5_5alloc3vec3VecNtB1X_9HistoryIdEIB33_NtB6_32HistoryCheckpointBoundaryInstallEENCINvMsY_NtB8_6clientNtB4J_6Client5writeB1j_NCNCNCNCINvB4J_21read_history_snapshotB1V_NCNCINvB4J_22read_worktree_revisionB1V_NCNCNvB4J_27read_unloaded_worktree_file00NCB6D_s_0E0s2_0E0000E0ECs8hsSsqM5tuH_9delta_app(v2,v10 + 0x568,v10 + 0x590,0x1095602f0,&v1,0);
      v26 = 0;
      v4 = *a1;
      v20 = a1[1];
      *(unsigned __int128 *)v21 = *(char (*)[16])&a1[2];
      *(unsigned __int128 *)v22 = *(char (*)[16])&a1[4];
      v23 = a1[6];
      v10 = a2[1];
      v5 = a2[2];
      v24 = v12;
      v25 = v13;
      if ((v5 == -1) || (v6 = *(long *)(v5 + 8), *(long *)(v5 + 8) = v6 + 1, 0 <= v6)) {
        v6 = *a2;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x109560308);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x620,8);
        if (v7) { // branch-flip
          memcpy(v7,&v4,0x150);
          ((long *)v7)[0x2a] = v10;
          v14 = *(char (*)[16])&a2[3];
          *(char (*)[16])((long)v7 + 0x1a0) = *(unsigned __int128 *)v29;
          ((unsigned long *)v7)[0x36] = v30;
          ((unsigned long *)v7)[0x37] = v31;
          ((unsigned long *)v7)[0x38] = v32;
          ((unsigned long *)v7)[0x39] = v33;
          *(char (*)[16])((long)v7 + 0x160) = v14;
          *(char (*)[16])((long)v7 + 0x170) = *(unsigned __int128 *)v3;
          ((long *)v7)[0x2b] = v5;
          ((unsigned long *)v7)[0x3a] = v34;
          *(char (*)[16])((long)v7 + 0x180) = *(unsigned __int128 *)v27;
          *(char (*)[16])((long)v7 + 400) = *(unsigned __int128 *)v28;
          ((char *)v7)[0x618] = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
          if (v8) {
            *v8 = (unsigned long)v7;
            v8[1] = 0x1095576e0;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&v1,v6 + 0x298,v8,0x109554500,0x109560308);
            __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&v1);
            return;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x620);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      }
    }
  }
  (*(void *)SoftwareBreakpoint(1,0x100df3f80))(); // jump-as-call
  return;
}

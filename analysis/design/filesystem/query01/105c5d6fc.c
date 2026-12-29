// Generated c pseudocode; not original source.
// Address: 0x105c5d6fc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17remove_path_ownerB7_(unsigned long a0,long *a1,long *a2) // return-dupe x2
{
  char *v1; // x14 | x8 | x9
  unsigned char v2; // w13
  char v3 [16]; // q0 | stack - 0x180 | stack - 0x210
  char (*v4)[16]; // stack - 0x80 | x11
  long v5; // d1 | stack - 0x230 | x8
  long v6; // stack - 0x1b8 | x8
  char v7 [16]; // q0 | stack - 0x180 | stack - 0x188 | stack - 0x210 | stack - 0x218 | stack - 0x90 | x0 | x10 | x8 | x9
  long v8; // stack - 0x128 | x8
  char v9 [16]; // d0 | q0 | stack - 0x1a0 | stack - 0xb0
  long v10; // d0 | d1 | stack - 0x1a0 | stack - 0x230 | stack - 0xb0 | x8
  long *v11; // stack - 0x1b0 | x8 | x9
  long *v12; // stack - 0x120 | x8
  long v13; // tmp_ldxn | x10 | x8
  long v14; // x10 | x8
  char (*v15)[16]; // stack - 0x80 | x11
  char *v16; // x14 | x8 | x9
  long *v17; // q1 | stack - 0x228
  unsigned long v18; // d0 | stack - 0x220
  unsigned long v19; // q0 | stack - 0x188 | stack - 0x218 | x10
  char v20 [16]; // q0 | stack - 0x180 | stack - 0x210
  unsigned long v21; // d1 | stack - 0x200
  unsigned long v22; // q1 | stack - 0x1f8
  unsigned long v23; // d0 | stack - 0x1f0
  unsigned long v24; // q0 | stack - 0x1e8
  unsigned long v25; // d1 | stack - 0x1e0
  unsigned long v26; // q1 | stack - 0x1d8
  unsigned long v27; // d0 | stack - 0x1d0
  unsigned long v28; // q0 | stack - 0x1c8
  unsigned long v29; // stack - 0x1c0 | x8
  long v30; // stack - 0x1a8 | x10
  long *v31; // q0 | q1 | stack - 0x198 | stack - 0x228 | stack - 0xa8 | x8
  unsigned long v32; // d0 | d1 | stack - 0x190 | stack - 0x220 | stack - 0xa0
  unsigned long v33; // q0 | q1 | stack - 0x188 | stack - 0x218 | stack - 0x98 | x10 | x8
  unsigned long v34; // d1 | stack - 0x170 | stack - 0x200
  unsigned long v35; // q1 | stack - 0x168 | stack - 0x1f8
  unsigned long v36; // d0 | stack - 0x160 | stack - 0x1f0
  unsigned long v37; // q0 | stack - 0x158 | stack - 0x1e8
  unsigned long v38; // d1 | stack - 0x150 | stack - 0x1e0
  unsigned long v39; // q1 | stack - 0x148 | stack - 0x1d8
  unsigned long v40; // d0 | stack - 0x140 | stack - 0x1d0
  unsigned long v41; // q0 | stack - 0x138 | stack - 0x1c8
  unsigned long v42; // stack - 0x130 | stack - 0x1c0 | x8
  char v43; // stack - 0x118 | w8
  unsigned long v44; // q0 | q1 | stack - 0x110 | stack - 0x188 | stack - 0x218 | stack - 0x98 | x10 | x8
  unsigned long v45; // stack - 0x108 | stack - 0x180 | x0
  long v46; // stack - 0xf8 | x8
  char v47; // stack - 0xa0 | w8
  undefined7 v48; // stack - 0x9f
  char v49; // stack - 0x98
  undefined7 v50; // stack - 0x97
  char v51; // stack - 0x90
  char v52 [15]; // stack - 0x8f
  char v53 [16]; // q1 | stack - 0x168 | stack - 0x170 | stack - 0x80
  unsigned long v54; // d0 | stack - 0x160 | stack - 0x70
  unsigned long v55; // q0 | stack - 0x158 | stack - 0x68
  unsigned long v56; // d1 | stack - 0x150 | stack - 0x60
  unsigned long v57; // q1 | stack - 0x148 | stack - 0x58
  unsigned long v58; // d0 | stack - 0x140 | stack - 0x50
  unsigned long v59; // q0 | stack - 0x138 | stack - 0x48
  unsigned long v60; // stack - 0x130 | stack - 0x40 | x8
  
  v6 = *a1;
  v11 = (long *)a1[1];
  v13 = *v11;
  *v11 = v13 + 1;
  if (v13 <= -1) {
    (*(void *)SoftwareBreakpoint(1,0x105c5d81c))(); // jump-as-call
    return;
  }
  v30 = a1[2];
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB12_9file_tree9EntryPathEEB12_(&v5,a0,&v6);
  if (v5 == -1) goto label_105c5d954;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v41 = v28;
  v42 = v29;
  v10 = v5;
  v31 = v17;
  v32 = v18;
  v33 = v19;
  memcpy(&v7,&v20,0x10);
  memcpy(&v3,&v7,0x10);
  v34 = v21;
  v35 = v22;
  *(unsigned long *)v7 = SUB168(*(unsigned __int128 *)v20,0);
  v1 = (char *)*(unsigned long *)v7;
  if (v19 <= 1)
    v1 = v7;
  *(unsigned long *)&v7[8] = SUB168(*(unsigned __int128 *)v20,8);
  if (v19 <= 1)
    *(unsigned long *)&v7[8] = v19;
  if (*(unsigned long *)&v7[8]) {
    v13 = *(unsigned long *)&v7[8] * 0x58;
    v2 = *(unsigned char *)&a2[1];
    v16 = v1; // branch-flip
    if (v2 & 1) {
      do {
        if (((*(int *)&v16[0x28] == *(int *)&a2[4]) && (*(long *)&v16[8] == *a2)) && ((v16[0x10] == v2 && (*(long *)&v16[0x19] == *(long *)((long)a2 + 0x11) && *(long *)&v16[0x11] == *(long *)((long)a2 + 9))))) goto label_105c5d87c;
        v16 = &v16[0x58];
        v13 -= 0x58;
      } while (v13);
    }
    else {
      do {
        if ((((*(int *)&v16[0x28] == *(int *)&a2[4]) && (*(long *)&v16[8] == *a2)) && (v16[0x10] == v2)) && ((*(long *)&v16[0x11] == *(long *)((long)a2 + 9) && *(long *)&v16[0x19] == *(long *)((long)a2 + 0x11)) && *(int *)&v16[0x21] == *(int *)((long)a2 + 0x19))) goto label_105c5d87c;
        v16 = &v16[0x58];
        v13 -= 0x58;
      } while (v13);
    }
  }
label_105c5d880:
  v14 = *(unsigned long *)&v7[8] * 0x58;
  v13 = v14;
  v4 = (char (*)[16])&v1[-0x58];
  do {
    v15 = v4;
    memcpy(&v7,&v3,0x10);
    if (!v13) goto label_105c5d904;
    v4 = (char (*)[16])&v15[5][8];
    v13 -= 0x58;
  } while (v15[10][8] != '\x01');
  if (v15[6][8] != '\x02') { // branch-flip
    v52._0_15_ = SUB1615(*(char (*)[16])&v15[7][8],1);
    v49 = (char)((unsigned long)*(unsigned long *)&v15[6][9] >> 0x38);
    v48 = (undefined7)*(unsigned long *)&v15[6][9];
    v51 = (char)((unsigned long)*(unsigned long *)&v15[7][1] >> 0x38);
    v50 = (undefined7)*(unsigned long *)&v15[7][1];
    *(unsigned __int128 *)v9 = *v4;
    *(unsigned long *)v53 = (unsigned long)v4;
    v47 = v15[6][8];
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&v8,&v15[0xb],&v1[v14],v9);
    if ((v43 == '\x02') || (*(char *)(v46 + 0x10) == '\x02')) goto label_105c5d904;
    v54 = v36;
    v55 = v37;
    v56 = v38;
    v57 = v39;
    v58 = v40;
    v59 = v41;
    v60 = v42;
    *(unsigned long *)&v9[8] = (unsigned long)v31;
    *(unsigned long *)v9 = v10;
    v48 = (undefined7)((unsigned long)v32 >> 8);
    v47 = v32;
    v50 = (undefined7)(v33 >> 8);
    v49 = (char)v33;
    *(unsigned long *)&v53[8] = v35;
    *(unsigned long *)v53 = v34;
    v52._0_15_ = SUB1615(*(unsigned __int128 *)v7,1);
    v51 = SUB161(*(unsigned __int128 *)v7,0);
    __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE6upsertB11_(&v8,a0,v9);
    if (v8 == -1) goto label_105c5d954;
    v13 = *v12;
    *v12 = v13 + -1;
    LORelease();
    if (v13 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v12);
    }
    if (v44 <= 1) goto label_105c5d954;
  }
  else {
label_105c5d904:
    v13 = *v31;
    *v31 = v13 + -1;
    LORelease();
    if (v13 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_((unsigned long)&v10 | 8);
    }
    if (v33 <= 1) goto label_105c5d954;
    v45 = *(unsigned long *)v7;
    v44 = v33;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v44 * 0x58,8);
label_105c5d954:
  if (v6 == -1)
    return;
  v13 = *v11;
  *v11 = v13 + -1;
  LORelease();
  if (v13 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v11);
    return;
  }
  return;
label_105c5d87c:
  v16[0x50] = 0;
  goto label_105c5d880;
}

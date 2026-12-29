// Generated c pseudocode; not original source.
// Address: 0x105c5a414; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtB7_7storage16StorageAllocatorNtNtB7_7history19DurableWorktreeFileE28upsert_entry_owner_with_kindB7_(long a0,long *a1,char (*a2)[16],char (*a3)[16]) // return-dupe x4
{
  unsigned long v1; // x1 | x10 | x9
  long *v2; // x0 | x8
  char v3 [16]; // stack - 0x98
  long v4; // d0 | stack - 0x260 | x8
  long v5; // d0 | stack - 0x1d0 | stack - 0xd0
  char v6 [8]; // q0 | stack - 0x150 | x8
  long v7; // stack - 0x1e8 | x8 | x9
  long v8; // d0 | stack - 0x1d0 | stack - 0x260 | x8
  long *v9; // stack - 0x148 | x8
  long *v10; // stack - 0x1e0 | x8
  long v11; // tmp_ldxn | x9
  unsigned long v12; // stack - 0xa8 | stack - 0xb0 | x0 | x24
  long *v13; // x0 | x8
  unsigned long v14; // x0
  unsigned long v15; // x9
  long v16; // tmp_ldxn | x10 | x8
  unsigned long v17; // q0 | stack - 0x258
  unsigned long v18; // d1 | stack - 0x250
  unsigned long v19; // q1 | stack - 0x248
  char v20 [16]; // q0 | stack - 0x240
  char v21 [16]; // q1 | stack - 0x230
  unsigned long v22; // d0 | stack - 0x220
  unsigned long v23; // q0 | stack - 0x218
  unsigned long v24; // d1 | stack - 0x210
  unsigned long v25; // q1 | stack - 0x208
  unsigned long v26; // d0 | stack - 0x200
  unsigned long v27; // q0 | stack - 0x1f8
  unsigned long v28; // stack - 0x1f0 | x8
  long v29; // stack - 0x1d8 | x10
  unsigned long v30; // q0 | stack - 0x1c8 | stack - 0x258
  unsigned long v31; // d1 | stack - 0x1c0 | stack - 0x250
  unsigned long v32; // q1 | stack - 0x1b8 | stack - 0x248
  char v33 [16]; // q0 | stack - 0x1b0 | stack - 0x240
  char v34 [16]; // q1 | stack - 0x1a0 | stack - 0x230
  unsigned long v35; // d0 | stack - 0x190 | stack - 0x220
  unsigned long v36; // q0 | stack - 0x188 | stack - 0x218
  unsigned long v37; // d1 | stack - 0x180 | stack - 0x210 | stack - 0x80
  unsigned long v38; // q1 | stack - 0x178 | stack - 0x208 | stack - 0x78
  unsigned long v39; // d0 | stack - 0x170 | stack - 0x200 | stack - 0x70
  unsigned long v40; // q0 | stack - 0x168 | stack - 0x1f8 | stack - 0x68
  unsigned long v41; // stack - 0x160 | stack - 0x1f0 | x8
  char v42 [16]; // q1 | stack - 0x140 | x8
  unsigned long v43; // stack - 0x130 | x8
  long v44; // q0 | stack - 0x1c8 | stack - 0xc8
  long v45; // d1 | stack - 0x1c0 | stack - 0xc0 | x8
  unsigned long v46; // q1 | stack - 0x1b8 | stack - 0xb8
  char v47 [16]; // d0 | q0 | stack - 0x1b0 | stack - 0xa8 | stack - 0xb0 | x0 | x24
  char v48 [16]; // q1 | stack - 0x1a0 | stack - 0xa0
  unsigned long v49; // d0 | q1 | stack - 0x190 | stack - 0x90
  unsigned long v50; // q0 | stack - 0x188 | stack - 0x88 | x8
  char v51 [16]; // d1 | q0 | q1 | stack - 0x178 | stack - 0x180 | stack - 0x78 | stack - 0x80
  char v52 [16]; // d0 | q0 | q1 | stack - 0x168 | stack - 0x170 | stack - 0x68 | stack - 0x70
  unsigned long v53; // stack - 0x160 | stack - 0x60 | x8
  
  *(unsigned __int128 *)v6 = *a2;
  *(unsigned __int128 *)v42 = a2[1];
  v43 = *(unsigned long *)a2[2];
  v12 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 + 0x28);
  *(unsigned long *)&v47[8] = v12;
  *(unsigned long *)&v3[8] = 0;
  *(unsigned long *)v3 = *(unsigned long *)&v48[8];
  *(unsigned __int128 *)v48 = *(unsigned __int128 *)v3 << 0x40;
  v44 = CONCAT71(SUB87(v44,1),2);
  v13 = (long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history19DurableWorktreeFileENtNtB12_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v5,v6);
  if (v13) { // branch-flip
    v14 = v13[0xd];
    v15 = v13[0xc];
    v1 = v13[1];
    if (v15 <= 1)
      v1 = v15;
    if (v1 <= v14)
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v14,v1,0x1099310d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v2 = (long *)*v13;
    if (v15 <= 1)
      v2 = v13;
    if (*(char *)&v2[v14 * 0xc + 1] == '\x02') goto label_105c5a4b8;
    v12 = v2[v14 * 0xc + 0xb];
    v16 = *a1;
    v10 = (long *)a1[1];
    v11 = *v10;
    *v10 = v11 + 1;
  }
  else {
label_105c5a4b8:
    v12 = 0;
    v16 = *a1;
    v10 = (long *)a1[1];
    v11 = *v10;
    *v10 = v11 + 1;
  }
  if (v16) { // branch-flip
    if (v16 != 1) { // branch-flip
      if (v11 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x105c5a76c))(); // jump-as-call, return-dupe
        return;
      }
      v7 = 2;
    }
    else {
      if (v11 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x105c5a76c))();
        return;
      }
      v7 = 0;
    }
  }
  else {
    if (v11 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x105c5a76c))();
      return;
    }
    v7 = 1;
  }
  v29 = a1[2];
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB12_5delta7DeltaIdENtNtB12_7storage16StorageAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB12_9file_tree9EntryPathEEB12_(&v4,a0,&v7);
  if (v4 == -1) {
    if (v7 != -1) {
      v16 = *v10;
      *v10 = v16 + -1;
      LORelease();
      if (v16 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v10);
      }
    }
    v5 = *a1;
    v44 = a1[1];
    v45 = a1[2];
    v46 = 1;
    *(unsigned __int128 *)v48 = *(char (*)[16])((long)*a2 + 8);
    v49 = *(unsigned long *)&a2[1][8];
    v50 = *(unsigned long *)a2[2];
    *(unsigned long *)&v47[8] = *(unsigned long *)*a2;
    *(unsigned long *)v47 = v12;
    *(unsigned __int128 *)v51 = *a3;
    *(unsigned __int128 *)v52 = a3[1];
    v53 = CONCAT71(SUB87(v53,1),1);
    __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorE6upsertB11_(v6,a0,&v5);
    if (*(unsigned long *)v6 == 0xffffffffffffffff)
      return;
    v16 = *v9;
    *v9 = v16 + -1;
    LORelease();
    if (v16 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v9);
    }
    if ((unsigned long)*(unsigned long *)&v42[8] <= 1)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,*(unsigned long *)&v42[8] * 0x58,8);
    return;
  }
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v41 = v28;
  v8 = v4;
  v30 = v17;
  v31 = v18;
  v32 = v19;
  memcpy(&v33,&v20,0x10);
  memcpy(&v34,&v21,0x10);
  __RNvMsj_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_13FileTreeEntryNtNtB7_5delta7DeltaIdE12insert_ownerB7_(&v8,a2,a3,v12);
  v49 = v35;
  v50 = v36;
  *(unsigned long *)&v51[8] = v38;
  *(unsigned long *)v51 = v37;
  *(unsigned long *)&v52[8] = v40;
  *(unsigned long *)v52 = v39;
  v53 = v41;
  v5 = v8;
  v44 = v30;
  v45 = v31;
  v46 = v32;
  memcpy(&v47,&v33,0x10);
  memcpy(&v48,&v34,0x10);
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorE6upsertB11_(v6,a0,&v5);
  if (*(unsigned long *)v6 != 0xffffffffffffffff) {
    v16 = *v9;
    *v9 = v16 + -1;
    LORelease();
    if (v16 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v9);
    }
    if (2 <= (unsigned long)*(unsigned long *)&v42[8])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,*(unsigned long *)&v42[8] * 0x58,8);
  }
  if (v7 != -1) {
    v16 = *v10;
    *v10 = v16 + -1;
    LORelease();
    if (v16 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v10);
    }
  }
  v13 = (long *)a1[1];
  v16 = *v13;
  *v13 = v16 + -1;
  LORelease();
  if (v16 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&a1[1]);
  return;
}

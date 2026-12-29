// Generated c pseudocode; not original source.
// Address: 0x105bedb7c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB6_8FileTreeNtNtB8_7storage16StorageAllocatorNtNtB8_7history19DurableWorktreeFileE26deleted_ancestor_inode_idsB10_B1x_EB8_(unsigned long *a0,long a1,char (*a2)[16],unsigned long a3)
{
  unsigned long v1; // x1 | x8 | x9
  long *v2; // x0 | x9
  unsigned long v3; // d0 | stack - 0xd8
  char v4 [8]; // stack - 0x68
  char v5 [16]; // q0 | stack - 0x90
  long *v6; // x0
  unsigned long v7; // x8
  unsigned long v8; // x8
  unsigned long v9; // x9
  unsigned long *v10; // x9
  char v11; // w22
  unsigned long v12; // q0 | stack - 0xd0
  unsigned long v13; // d1 | stack - 0xc8
  unsigned long v14; // q1 | stack - 0xc0
  unsigned long v15; // stack - 0xb8 | x9
  unsigned long v16; // d0 | stack - 0xb0
  undefined7 v17; // stack - 0xa8
  char v18; // stack - 0xa1
  undefined7 v19; // stack - 0xa0
  unsigned long v20; // q0 | stack - 0x99
  char v21 [16]; // q1 | stack - 0x80
  unsigned long v22; // stack - 0x70 | x8
  char v23; // stack - 0x60
  unsigned long v24; // stack - 0x40 | x0
  unsigned long v25; // stack - 0x38
  
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtB7_7storage16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileE24root_inode_id_if_visibleB7_(&v3,a1);
  *(unsigned __int128 *)v5 = *a2;
  *(unsigned __int128 *)v21 = a2[1];
  v22 = *(unsigned long *)a2[2];
  v24 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a1 + 0x28);
  v25 = 0;
  v11 = '\x02';
  v23 = 2;
  v6 = (long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history19DurableWorktreeFileENtNtB12_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v4,v5);
  v8 = v7;
  if ((v6) && (v8 = *(unsigned char *)&v6[0x88], !(*(unsigned char *)&v6[0x88] & 1))) {
    v9 = v6[0xc];
    v8 = v6[1];
    v1 = v8;
    if (v9 <= 1)
      v1 = v9;
    if (v1) {
      v8 = v6[0xd];
      if (v1 <= v8)
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v8,v1,0x1099310d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v2 = (long *)*v6;
      if (v9 <= 1)
        v2 = v6;
      v10 = (unsigned long *)&v2[v8 * 0xc];
      v11 = *(char *)&v10[1];
      if (v11 != '\x02') {
        v8 = *v10;
        v16 = *(unsigned long *)((long)v10 + 9);
        v17 = (undefined7)*(unsigned long *)((long)v10 + 0x11);
        v20 = v10[4];
        v19 = (undefined7)(v10[3] >> 8);
        v18 = (char)v10[3];
      }
    }
  }
  a0[7] = v3;
  a0[8] = v12;
  a0[9] = v13;
  a0[10] = v14;
  a0[0xb] = v15;
  *(char *)&a0[2] = v11;
  *(unsigned long *)((long)a0 + 0x11) = v16;
  *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v18,v17);
  a0[4] = CONCAT71(v19,v18);
  a0[5] = v20;
  a0[6] = a1;
  *(char *)&a0[0xc] = 0;
  *a0 = a3;
  a0[1] = v8;
  return;
}

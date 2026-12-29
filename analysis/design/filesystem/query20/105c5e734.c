// Generated c pseudocode; not original source.
// Address: 0x105c5e734; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(long *a0,void *a1,char (*a2)[16])
{
  unsigned long v1; // x1 | x8 | x9
  unsigned char v2; // w9
  char v3 [16]; // q0 | stack - 0x80
  char v4 [8]; // stack - 0x58
  long *v5; // x0
  unsigned long v6; // x8
  long *v7; // x0 | x8 | x9
  unsigned long v8; // x9
  long v9; // q0
  long v10; // d1
  long v11; // q1
  char v12 [16]; // q1 | stack - 0x70
  unsigned long v13; // stack - 0x60 | x8
  char v14; // stack - 0x50
  long v15; // stack - 0x30 | x8
  unsigned long v16; // stack - 0x28
  
  *(unsigned __int128 *)v3 = *a2;
  *(unsigned __int128 *)v12 = a2[1];
  v13 = *(unsigned long *)a2[2];
  v15 = ((long *)a1)[5] + 0x10;
  v16 = 0;
  v14 = 2;
  v5 = (long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v4,v3);
  if (!v5) {
    *(char *)&a0[1] = 2;
    return;
  }
  if (!(*(unsigned char *)&v5[0x88] & 1)) {
    v8 = v5[0xc];
    v1 = v5[1];
    if (v8 <= 1)
      v1 = v8;
    if (v1) {
      v6 = v5[0xd];
      if (v1 <= v6)
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v6,v1,0x1099310d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v7 = (long *)*v5;
      if (v8 <= 1)
        v7 = v5;
      v7 = &v7[v6 * 0xc];
      v2 = *(unsigned char *)&v7[1];
      if (v2 != 2) {
        if (((*(int *)&v7[4] != *(int *)&v5[0x87]) || (*v7 != v5[0x83])) || (v2 != *(unsigned char *)&v5[0x84])) {
label_105c5e86c:
          v9 = v7[1];
          v10 = v7[2];
          v11 = v7[3];
          *a0 = *v7;
          a0[1] = v9;
          a0[2] = v10;
          a0[3] = v11;
          a0[4] = v7[4];
          return;
        }
        if (v2 & 1) { // branch-flip
          if (*(long *)((long)v7 + 0x11) != *(long *)((long)v5 + 0x429) || *(long *)((long)v7 + 9) != *(long *)((long)v5 + 0x421)) goto label_105c5e86c;
        }
        else if ((*(long *)((long)v7 + 9) != *(long *)((long)v5 + 0x421) || *(long *)((long)v7 + 0x11) != *(long *)((long)v5 + 0x429)) || *(int *)((long)v7 + 0x19) != *(int *)((long)v5 + 0x431)) goto label_105c5e86c;
      }
    }
  }
  *(char *)&a0[1] = 2;
  return;
}

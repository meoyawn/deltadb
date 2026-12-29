// Generated c pseudocode; not original source.
// Address: 0x105984574; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned char __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E27revert_pending_cycle_breakss_0EB12_(long *a0,long *a1)
{
  unsigned long v1; // stack - 0x188 | x8 | x9
  unsigned char v2; // stack - 0x70 | w8
  unsigned long v3 [16]; // stack - 0xf0
  unsigned long v4; // x0 | x2
  unsigned long v5; // x1
  long *v6; // stack - 0x100 | stack - 0x180 | x10 | x11 | x22 | x8
  unsigned char *v7; // x8
  unsigned char *v8; // x8
  long v9; // x9
  unsigned long v10; // stack - 0x50 | x0 | x9
  unsigned long *v11; // x10 | x21 | x4 | x9
  unsigned long *v12; // x10
  long v13; // x11 | x9
  long v14; // x11
  unsigned long v15; // x20
  unsigned long *v16; // x10 | x21
  long *v17; // stack - 0x100 | x11 | x22
  unsigned long v18; // q0
  unsigned long v19; // d1
  unsigned long v20; // q1
  unsigned __int128 v21; // x1:x0
  long *v22; // stack - 0x180 | x10 | x8
  char v23; // stack - 0x170
  char v24; // stack - 0x148
  char v25; // stack - 0x120
  long *v26; // stack - 0x100 | x0 | x10 | x11 | x22
  unsigned int v27; // stack - 0xf8 | w20
  undefined7 v28; // stack - 0x6f
  unsigned char v29; // stack - 0x68 | w8
  unsigned long v30; // stack - 0x50 | w9 | x9
  
  v6 = (long *)a0[4];
  if (a0[1]) { // branch-flip
    if (v6) {
      v21 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt((char *)0x1091c1f18,0x5b,0x10992c5c0);
      v5 = SUB168(v21,8);
      v4 = SUB168(v21,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v4,v5,0x1099301d0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = 0;
    v6 = &a0[1];
  }
  else {
    v1 = 1;
    if (!v6)
      v1 = 2;
  }
  v27 = 0;
  v23 = 2;
  v24 = 2;
  v25 = 0xff;
  v16 = &v1;
  v22 = v6;
  v26 = a0;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1c_7history12WorktreeFileEINtNtCs8Mbv00yxnRz_4core6option6OptionNtB1a_7InodeIdENtNtB8_9allocator12ArcAllocatorE4seekB32_EB1c_(&v1,a1);
  v15 = v27;
  if (v27) {
    v8 = &v2;
    v16 = v3;
    v9 = v15 << 3;
    v11 = v16;
    v6 = v26;
    do {
      v13 = *v6;
      v12 = &v11[1];
      v4 = *v11;
      v5 = *(unsigned int *)(v13 + 0x528);
      v17 = v26;
      if (*(unsigned int *)(v13 + 0x10) & 1) goto label_105984650;
      if (v5 <= v4) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v4,v5,0x1099301d0);
      }
      v6 = (long *)(v13 + v4 * 8 + 0x530);
      v9 -= 8;
      v11 = v12;
    } while (v9);
  }
  v21 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic((char *)0x1091c1ef0,0x28,0x1099301e8);
  v5 = SUB168(v21,8);
  v4 = SUB168(v21,0);
  v8 = v7;
  v13 = v14;
label_105984650:
  if (v4 < v5) {
    v13 += v4 * 0x448;
    v10 = *(unsigned long *)(v13 + 0x968);
    v18 = *(unsigned long *)(v13 + 0x950);
    v19 = *(unsigned long *)(v13 + 0x958);
    v20 = *(unsigned long *)(v13 + 0x960);
    *(unsigned long *)v8 = *(unsigned long *)(v13 + 0x948);
    *(unsigned long *)&v8[8] = v18;
    *(unsigned long *)&v8[0x10] = v19;
    *(unsigned long *)&v8[0x18] = v20;
    if (((v29 != 2) && (*a1 == CONCAT71(v28,v2))) && (*(unsigned char *)&a1[1] == v29)) {
      v4 = 0x10;
      if (!(v29 & 1))
        v4 = 0x14;
      v30 = v10;
      if ((!memcmp((void *)((long)a1 + 9),(void *)((unsigned long)&v2 | 9),v4)) && (*(int *)&a1[4] == (int)v30)) {
        v2 = 0;
        v10 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1v_7history12WorktreeFileENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1v_(v17);
        v11 = NULL;
        if (v1 != 2)
          v11 = &v1;
        __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E27revert_pending_cycle_breakss_0Es_0EB16_(v10,v16,v15,&v2,v11);
        return v2 & 1; // return-dupe
      }
    }
  }
  v2 = 0;
  return v2 & 1;
}

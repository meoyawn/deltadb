// Generated c pseudocode; not original source.
// Address: 0x10598412c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned char __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E14relocate_inode0EB12_(long *a0,long *a1,char (*a2)[16])
{
  unsigned long v1; // stack - 0x1d0 | x8 | x9
  unsigned long v2 [16]; // stack - 0x138
  char v3 [16]; // q0 | stack - 0xb0 | w8
  unsigned char v4; // stack - 0xb1 | w8
  bool v5; // tmpzr | zr
  unsigned long v6; // x0 | x2
  unsigned long v7; // x0
  unsigned long v8; // x1
  long *v9; // stack - 0x148 | stack - 0x1c8 | x10 | x23 | x8
  long v10; // tmp_ldxn | x8
  unsigned long *v11; // sp | x22 | x4 | x9
  unsigned long *v12; // x9
  long v13; // x10 | x8
  long v14; // x10
  unsigned long v15; // x21
  unsigned long *v16; // sp | x22 | x9
  long *v17; // stack - 0x148 | x10 | x23
  unsigned __int128 v18; // x1:x0
  long *v19; // stack - 0x1c8 | x10 | x8
  char v20; // stack - 0x1b8
  char v21; // stack - 0x190
  char v22; // stack - 0x168
  long *v23; // stack - 0x148 | x0 | x10 | x23
  unsigned int v24; // stack - 0x140 | w21
  char v25 [16]; // q1 | stack - 0xa0
  unsigned long v26; // d0 | stack - 0x90 | w9 | x8
  unsigned long v27; // q0 | stack - 0x88
  unsigned long v28; // d1 | stack - 0x80
  unsigned long v29; // q1 | stack - 0x78
  unsigned long v30; // d0 | stack - 0x70
  unsigned long v31; // q0 | stack - 0x68
  unsigned long v32; // d1 | stack - 0x60
  unsigned long v33; // q1 | stack - 0x58
  unsigned char *v34; // stack - 0x50 | x8
  
  v16 = &v1;
  v9 = (long *)a0[4];
  if (a0[1]) { // branch-flip
    if (v9) {
      v18 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt((char *)0x1091c1f18,0x5b,0x10992c5c0);
      v8 = SUB168(v18,8);
      v6 = SUB168(v18,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v6,v8,0x1099301d0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = 0;
    v9 = &a0[1];
  }
  else {
    v1 = 1;
    if (!v9)
      v1 = 2;
  }
  v24 = 0;
  v20 = 2;
  v21 = 2;
  v22 = 0xff;
  v19 = v9;
  v23 = a0;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1c_7history12WorktreeFileEINtNtCs8Mbv00yxnRz_4core6option6OptionNtB1a_7InodeIdENtNtB8_9allocator12ArcAllocatorE4seekB32_EB1c_(&v1,a1);
  v15 = v24;
  if (v24) {
    v16 = v2;
    v10 = v15 << 3;
    v11 = v16;
    v9 = v23;
    do {
      v13 = *v9;
      v12 = &v11[1];
      v6 = *v11;
      v8 = *(unsigned int *)(v13 + 0x528);
      v17 = v23;
      if (*(unsigned int *)(v13 + 0x10) & 1) goto label_105984208;
      if (v8 <= v6) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v6,v8,0x1099301d0);
      }
      v9 = (long *)(v13 + v6 * 8 + 0x530);
      v10 -= 8;
      v11 = v12;
    } while (v10);
  }
  v18 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic((char *)0x1091c1ef0,0x28,0x1099301e8);
  v8 = SUB168(v18,8);
  v6 = SUB168(v18,0);
  v13 = v14;
label_105984208:
  if (v6 < v8) {
    v13 += v6 * 0x448;
    v26 = *(unsigned long *)(v13 + 0x968);
    *(unsigned __int128 *)v3 = *(char (*)[16])(v13 + 0x948);
    *(unsigned __int128 *)v25 = *(char (*)[16])(v13 + 0x958);
    v3[8] = (char)*(unsigned long *)(v13 + 0x950);
    v5 = v3[8] != '\x02';
    if (((v5) && (*a1 == *(long *)*(char (*)[16])(v13 + 0x948))) && (v5 = *(char *)&a1[1] == v3[8], v5)) {
      v6 = 0x10;
      if (!(*(unsigned long *)(v13 + 0x950) & 1))
        v6 = 0x14;
      if ((!memcmp((void *)((long)a1 + 9),(void *)((unsigned long)v3 | 9),v6)) && (*(int *)&a1[4] == (int)v26)) {
        v4 = 0;
        v34 = &v4;
        v26 = *(unsigned long *)a2[2];
        v27 = *(unsigned long *)&a2[2][8];
        v28 = *(unsigned long *)a2[3];
        v29 = *(unsigned long *)&a2[3][8];
        v30 = *(unsigned long *)a2[4];
        v31 = *(unsigned long *)&a2[4][8];
        v32 = *(unsigned long *)a2[5];
        v33 = *(unsigned long *)&a2[5][8];
        *(unsigned __int128 *)v3 = *a2;
        *(unsigned __int128 *)v25 = a2[1];
        v7 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1v_7history12WorktreeFileENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1v_(v17);
        v11 = (unsigned long *)NULL;
        if (v1 != 2)
          v11 = &v1;
        __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E14relocate_inode0Es_0EB16_(v7,v16,v15,v3,v11);
        return v4 & 1; // return-dupe
      }
    }
  }
  if (((char *)*a2)[8] != '\x02') {
    v9 = *(long **)&a2[4][8];
    v10 = *v9;
    *v9 = v10 + -1;
    LORelease();
    if (v10 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&a2[4][8]);
    }
  }
  v4 = 0;
  return v4 & 1;
}

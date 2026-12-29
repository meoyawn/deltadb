// Generated c pseudocode; not original source.
// Address: 0x105c5e89c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20entries_in_directoryB7_(long *a0,void *a1,char (*a2)[16])
{
  unsigned int v1; // stack - 0x135 | w9
  int v2; // w24
  char v3; // w28
  unsigned char v4; // stack - 0xa8 | w26
  char v5 [16]; // q0 | stack - 0x110 | stack - 0x130 | stack - 0xa7 | stack - 0xa8 | stack - 0xb0 | x8
  undefined7 v6; // stack - 0xa7
  char v7; // stack - 0xa0
  undefined7 v8; // stack - 0x9f
  char v9; // stack - 0x98
  unsigned long v10; // stack - 0x770 | x10
  long v11; // stack - 0x130 | stack - 0xb0 | x25 | x8
  long v12; // stack - 0x7b0 | x10 | x11
  long v13; // stack - 0x150 | x8
  char v14 [16]; // stack - 0xe8
  long v15; // d0 | stack - 0x788 | x8
  long *v16; // stack - 0x128 | x8
  long v17; // stack - 0x778 | x0 | x10 | x19 | x8
  unsigned char v18; // stack - 0x108 | w8
  char (*v19)[16]; // stack - 0x80 | x11 | x8
  long *v20; // x0 | x8
  long v21; // stack - 0x7b8 | x10 | x9
  unsigned long v22; // x10 | x11 | x8 | x9
  char (*v23)[16]; // stack - 0x80 | x11
  unsigned long v24; // stack - 0x9f | tmp_ldxn | x11 | x19 | x8
  long v25; // stack - 0xb0 | x25
  unsigned long v26; // stack - 0xa7 | x27 | x9
  unsigned long v27; // q0 | q1 | stack - 0x97 | stack - 0xf8
  char v28 [16]; // q1 | stack - 0xa0
  long *v29; // stack - 0x7a8 | x8 | x9
  long v30; // stack - 0x7a0 | x10 | x9
  int v31; // stack - 0x794 | w10 | w9
  long *v32; // stack - 0x790 | x9
  long v33; // q0 | stack - 0x780 | x8
  long v34; // stack - 0x778 | x19 | x8
  long *v35; // stack - 0x768 | x11 | x9
  long v36; // stack - 0x760 | x8
  unsigned int v37; // stack - 0x758 | w8
  unsigned long v38; // stack - 0x148
  unsigned long v39; // stack - 0x140 | x8
  int v40; // stack - 0x138 | stack - 0x94 | stack - 0x97 | w13 | w9
  undefined3 v41; // stack - 0x134
  char v42 [8]; // q0 | stack - 0x130 | stack - 0xb0 | x8
  unsigned long v43; // stack - 0x120 | stack - 0x140 | stack - 0xa0 | x8
  long v44; // stack - 0x110 | x9
  unsigned char v45; // stack - 0x108 | w8
  undefined7 v46; // stack - 0x107
  char v47; // stack - 0x100
  undefined7 v48; // stack - 0xff
  char v49; // stack - 0xf8
  int v50; // stack - 0xf7 | w12
  undefined3 v51; // stack - 0xf3
  unsigned long v52; // stack - 0xf0 | w9 | x8
  char v53; // stack - 0xd8 | w8
  long v54; // stack - 0xb8 | x8
  unsigned char v55; // stack - 0xa8 | w26
  undefined7 v56; // stack - 0xa7
  char v57; // stack - 0xa0 | w8
  undefined7 v58; // stack - 0x9f
  unsigned int v59; // stack - 0x97 | stack - 0x98
  unsigned int v60; // stack - 0x94 | w9
  char v61; // stack - 0x90
  undefined7 v62; // stack - 0x8f
  unsigned long v63; // stack - 0x88
  char (*v64)[16]; // stack - 0x80 | x11
  
  v15 = 0;
  v33 = 8;
  v34 = 0;
  v35 = ((long **)a1)[0xe];
  v29 = a0; // branch-flip
  if (*(long *)((long)a1 + 0x58)) {
    if (v35)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt((char *)0x1091c1f18,0x5b,0x10992fd68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v10 = 0;
    v35 = (long *)((long)a1 + 0x58);
  }
  else {
    v10 = 1;
    if (!v35)
      v10 = 2;
  }
  v36 = (long)a1 + 0x50;
  v37 = 0;
  *(unsigned __int128 *)v5 = *a2;
  v28 = a2[1];
  v56 = SUB167(*(unsigned __int128 *)v5,9);
  v55 = SUB161(*(unsigned __int128 *)v5,8);
  v11 = SUB168(*(unsigned __int128 *)v5,0);
  v60 = SUB164(v28,0xc);
  v59 = SUB164(v28,8);
  v58 = SUB167(v28,1);
  v57 = SUB161(v28,0);
  v62 = (undefined7)((unsigned long)*(unsigned long *)a2[2] >> 8);
  v61 = (char)*(unsigned long *)a2[2];
  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeINtNtCs8Mbv00yxnRz_4core6option6OptionNtB16_12ChildEdgeKeyENtNtB8_9allocator12ArcAllocatorE12seek_forwardNtB16_21ChildEdgeParentPrefixEB18_(&v10,&v11,0);
  if (v37) {
    v32 = &v12;
    v31 = *(int *)a2[2];
    v30 = *(long *)*a2;
    v3 = ((char *)*a2)[8];
    v12 = *(long *)&a2[1][1];
    v21 = *(long *)((long)*a2 + 9);
    do {
      v20 = (long *)v32[v37 * 0xcUL + 10];
      if ((((*v20 != 1) || (v22 = v32[v37 * 0xcUL + 0xb], *(unsigned int *)&v20[0x143] <= v22)) || (*(int *)&v20[v22 * 10 + 0x148] != v31)) || ((v20[v22 * 10 + 0x144] != v30 || (*(char *)&v20[v22 * 10 + 0x145] != v3)))) break;
      if (v3) { // branch-flip
        if (*(long *)((long)v20 + v22 * 0x50 + 0xa31) != v12 || *(long *)((long)v20 + v22 * 0x50 + 0xa29) != v21) break;
      }
      else if ((*(long *)((long)v20 + v22 * 0x50 + 0xa29) != *(long *)((long)*a2 + 9) || *(long *)((long)v20 + v22 * 0x50 + 0xa31) != *(long *)&a2[1][1]) || *(int *)((long)v20 + v22 * 0x50 + 0xa39) != *(int *)&a2[1][9]) break;
      v25 = v20[v22 * 10 + 0x149];
      v4 = *(unsigned char *)&v20[v22 * 10 + 0x14a];
      v26 = *(long *)((long)v20 + v22 * 0x50 + 0xa51);
      v24 = *(long *)((long)v20 + v22 * 0x50 + 0xa59);
      v1 = *(unsigned int *)((long)v20 + v22 * 0x50 + 0xa64);
      v41 = (undefined3)((unsigned int)v1 >> 8);
      v40._0_3_ = (undefined3)*(unsigned int *)((long)v20 + v22 * 0x50 + 0xa61);
      ((char *)&v40)[3] = (char)v1;
      *(char *)&v59 = (char)(v24 >> 0x38);
      v9 = (char)v59;
      v58 = (undefined7)v24;
      v8 = v58;
      v57 = v26 >> 0x38;
      v7 = v57;
      v56 = (undefined7)v26;
      v6 = v56;
      v59._1_3_ = (undefined3)*(unsigned int *)((long)v20 + v22 * 0x50 + 0xa61);
      v60 = *(unsigned int *)((long)v20 + v22 * 0x50 + 0xa64);
      v2 = *(int *)&v20[v22 * 10 + 0x14d];
      v62 = (undefined7)((unsigned long)v20[v22 * 10 + 0x14d] >> 8);
      v61 = (char)v20[v22 * 10 + 0x14d];
      v11 = (char[8])v25;
      v55 = v4;
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17derive_inode_pathB7_(&v13,a1,&v11);
      if (v13 != -1) {
        v16 = (long *)v38;
        *(unsigned long *)v42 = (char[8])v13;
        v43 = v39;
        v17 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a1,&v13);
        if (v17) { // branch-flip
          v22 = *(unsigned long *)(v17 + 0x28);
          v20 = (long *)*(long *)(v17 + 0x20);
          if (*(unsigned long *)(v17 + 0x18) <= 1) {
            v22 = *(unsigned long *)(v17 + 0x18);
            v20 = (long *)(v17 + 0x20);
          }
          v17 = v22 * 0x58;
          v19 = (char (*)[16])&v20[-0xb];
          do {
            v23 = v19;
            if (!v17) goto label_105c5eb6c;
            v19 = (char (*)[16])&v23[5][8];
            v17 -= 0x58;
          } while (v23[10][8] != '\x01');
          v57 = v23[6][8];
          if (v57 == '\x02') goto label_105c5eb6c;
          v27 = *(unsigned long *)&v23[7][1];
          v63 = SUB168(*(char (*)[16])&v23[7][8],8);
          v62 = SUB167(*(char (*)[16])&v23[7][8],1);
          *(char *)&v59 = (char)((unsigned long)*(unsigned long *)&v23[6][9] >> 0x38);
          v58 = (undefined7)*(unsigned long *)&v23[6][9];
          v61 = (char)((unsigned long)v27 >> 0x38);
          v60 = (unsigned int)((unsigned long)v27 >> 0x18);
          v59._1_3_ = (undefined3)v27;
          *(unsigned __int128 *)v5 = *v19;
          v56 = SUB167(*(unsigned __int128 *)v5,9);
          v55 = SUB161(*(unsigned __int128 *)v5,8);
          v11 = SUB168(*(unsigned __int128 *)v5,0);
          v64 = v19;
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(v14,&v23[0xb],&v20[v22 * 0xb],&v11);
          if (v53 == '\x02') goto label_105c5eb6c;
          *(unsigned __int128 *)v5 = *(char (*)[16])(v54 + 8);
          v27 = *(unsigned long *)(v54 + 0x20);
          v46 = SUB167(*(unsigned __int128 *)v5,9);
          v45 = SUB161(*(unsigned __int128 *)v5,8);
          v44 = SUB168(*(unsigned __int128 *)v5,0);
          v48 = (undefined7)((unsigned long)*(unsigned long *)(v54 + 0x18) >> 8);
          v47 = (char)*(unsigned long *)(v54 + 0x18);
          v51 = (undefined3)((unsigned long)v27 >> 0x28);
          v50 = (unsigned long)v27 >> 8;
          v49 = (char)v27;
          v52 = *(unsigned long *)(v54 + 0x28);
          v18 = v45;
        }
        else {
label_105c5eb6c:
          v45 = 2;
          v18 = 2;
        }
        v17 = v34;
        v59._1_3_ = (undefined3)v40;
        v59 = CONCAT31(SUB43(v59,1),v9);
        v60 = CONCAT31(v41,((char *)&v40)[3]);
        if (((v18 != 2) && ((int)v52 == v2)) && ((v44 == v25 && (v18 == (v4 & 1))))) {
          if (v18 & 1) { // branch-flip
            if (CONCAT17(v49,v48) != v24 || CONCAT17(v47,v46) != v26) goto label_105c5ec2c;
          }
          else if ((CONCAT17(v47,v46) != v26 || CONCAT17(v49,v48) != v24) || v50 != v40) goto label_105c5ec2c;
          v56 = SUB167(*(unsigned __int128 *)v42,9);
          v55 = SUB161(*(unsigned __int128 *)v42,8);
          v58 = (undefined7)((unsigned long)v43 >> 8);
          v57 = v43;
          v11 = *(unsigned long *)v42;
          if (v34 == v15)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&v15);
          v19 = (char (*)[16])(v33 + v17 * 0x18);
          v5[8] = v55;
          *(unsigned long *)v5 = v11;
          memcpy(&v5[9],&v56,7);
          *v19 = *(unsigned __int128 *)v5;
          *(unsigned long *)v19[1] = CONCAT71(v58,v57);
          v34 = v17 + 1;
        }
        else {
label_105c5ec2c:
          v24 = *v16;
          *v16 = v24 + -1;
          LORelease();
          v11 = (char[8])v25;
          v55 = v4;
          v56 = v6;
          v57 = v7;
          v58 = v8;
          if (v24 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v16);
          }
        }
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeINtNtCs8Mbv00yxnRz_4core6option6OptionNtB15_12ChildEdgeKeyENtNtB7_9allocator12ArcAllocatorE4nextB17_(&v10);
    } while (v37);
  }
  *v29 = v15;
  v29[1] = v33;
  v29[2] = v34;
  return;
}

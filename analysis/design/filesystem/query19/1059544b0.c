// Generated c pseudocode; not original source.
// Address: 0x1059544b0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E27revert_pending_cycle_breakss_0Es_0EB16_(long *a0,unsigned long *a1,long a2,char *a3,long *a4) // return-dupe
{
  long v1; // stack - 0x120 | x9
  unsigned long v2; // d0 | stack - 0xc0
  unsigned long v3; // x1 | x8 | x9
  unsigned long v4; // x1
  unsigned long v5; // x1
  unsigned long v6; // x1
  unsigned long v7; // x1
  char v8; // w12 | w8
  unsigned long v9; // x9
  unsigned long *v10; // x10
  long v11; // x11
  char v12; // w12 | w8
  unsigned long v13; // x20
  long *v14; // x10 | x22 | x23 | x25
  long *v15; // x10 | x22 | x23 | x25
  long v16; // q1 | x24
  unsigned long v17; // d0 | q1 | stack - 0x108 | x11 | x21 | x26 | x27
  long v18; // q0 | x0 | x24 | x26 | x27
  long v19; // d1 | x26 | x28 | x9
  char v20 [16]; // q0 | stack - 0x120 | stack - 0x81 | stack - 0xc0 | stack - 0xf0
  char v21 [16]; // q1 | stack - 0xb0 | stack - 0xe0
  char v22; // stack - 0x118 | w9
  undefined7 v23; // stack - 0x117
  char v24; // stack - 0x110
  undefined7 v25; // stack - 0x10f
  char v26; // stack - 0x108
  int v27; // stack - 0x107 | w13
  undefined3 v28; // stack - 0x103
  long v29; // stack - 0x100 | w9 | x8
  long v30; // stack - 0xf0 | x8
  char v31; // stack - 0xe8 | w8
  undefined7 v32; // stack - 0xe7
  char v33; // stack - 0xe0
  long v34; // stack - 0xdf | x10 | x9
  int v35; // stack - 0xd7 | w12
  undefined3 v36; // stack - 0xd3
  long v37; // stack - 0xd0 | x8
  undefined7 v38; // stack - 0xb8
  char v39; // stack - 0xb1
  undefined7 v40; // stack - 0xb0
  long v41; // q0 | stack - 0xa9
  char v42; // stack - 0xa1
  long v43; // stack - 0xa0 | x8
  unsigned long v44; // d0 | stack - 0x90 | stack - 0xc0
  undefined7 v45; // stack - 0x88 | stack - 0xb8
  char v46; // stack - 0x81 | stack - 0xb1
  undefined7 v47; // stack - 0x80 | stack - 0xb0
  long v48; // q0 | stack - 0x79 | stack - 0xa9
  
  if (a2) { // branch-flip
    if (*a0 == 1) {
      v3 = *(unsigned int *)&a0[0xa3];
      v13 = *a1;
      if (v13 < v3) {
        v15 = &a0[v13 * 0x89 + 0xa4];
        if (!a4) {
          if (!(*(unsigned char *)&a0[v13 * 0x89 + 300] & 1)) {
            v9 = a0[v13 * 0x89 + 0xb0];
            v3 = a0[v13 * 0x89 + 0xa5];
            if (v9 <= 1)
              v3 = v9;
            if (v3) {
              v14 = (long *)*v15;
              if (v9 <= 1)
                v14 = v15;
              if (v3 != 1) { // branch-flip
                v18 = 0;
                v19 = (v3 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
                v17 = 1;
                v15 = v14;
                do {
                  v15 = &v15[0xc];
                  if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v14,v15) <= '\0') {
                    v18 = v17;
                    v14 = v15;
                  }
                  v17 += 1;
                  v19 -= 1;
                } while (v19);
              }
              else {
                v18 = 0;
              }
              a0[v13 * 0x89 + 0xb1] = v18;
            }
          }
          *a3 = 1;
          goto label_105954844;
        }
        v29 = a0[v13 * 0x89 + 299];
        v20 = *(char (*)[16])&a0[v13 * 0x89 + 0x127];
        v17 = a0[v13 * 0x89 + 0x12a];
        v23 = SUB167(v20,9);
        v22 = SUB161(v20,8);
        v1 = SUB168(v20,0);
        v25 = (undefined7)((unsigned long)a0[v13 * 0x89 + 0x129] >> 8);
        v24 = (char)a0[v13 * 0x89 + 0x129];
        v28 = (undefined3)(v17 >> 0x28);
        v27 = v17 >> 8;
        v26 = (char)v17;
        if (!(*(unsigned char *)&a0[v13 * 0x89 + 300] & 1)) {
          v9 = a0[v13 * 0x89 + 0xb0];
          v3 = a0[v13 * 0x89 + 0xa5];
          if (v9 <= 1)
            v3 = v9;
          if (v3) {
            v14 = (long *)*v15;
            if (v9 <= 1)
              v14 = v15;
            if (v3 != 1) { // branch-flip
              v18 = 0;
              v19 = (v3 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
              v17 = 1;
              v16 = (long)v14;
              do {
                v16 += 0x60;
                if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v14,v16) <= '\0') {
                  v18 = v17;
                  v14 = (long *)v16;
                }
                v17 += 1;
                v19 -= 1;
              } while (v19);
            }
            else {
              v18 = 0;
            }
            a0[v13 * 0x89 + 0xb1] = v18;
          }
        }
        *a3 = 1;
        v20 = *(char (*)[16])&a0[v13 * 0x89 + 0x127];
        v21 = *(char (*)[16])&a0[v13 * 0x89 + 0x129];
        v32 = SUB167(v20,9);
        v31 = SUB161(v20,8);
        v30 = SUB168(v20,0);
        v36 = SUB163(v21,0xd);
        v35 = SUB164(v21,9);
        v34 = SUB168(v21,1);
        v33 = SUB161(v21,0);
        v37 = a0[v13 * 0x89 + 299];
        if ((((int)v37 != (int)v29) || (v30 != v1)) || (v31 != v22)) {
label_1059547ec:
          v17 = a4[1];
          if (*a4 != 1) { // branch-flip
            __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6removeB1e_(v17 + 8,&v1);
            __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1e_(v17 + 8,&a0[v13 * 0x89 + 0x127],a0[1]);
          }
          else {
            __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6removeB1g_(v17 + 0x28,&v1);
            v20 = *(char (*)[16])&a0[v13 * 0x89 + 0x127];
            v21 = *(char (*)[16])&a0[v13 * 0x89 + 0x129];
            v39 = SUB161(v20,0xf);
            v38 = SUB167(v20,8);
            v2 = SUB168(v20,0);
            v42 = SUB161(v21,0xf);
            v41 = SUB168(v21,7);
            v40 = SUB167(v21,0);
            v43 = a0[v13 * 0x89 + 299];
            __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1g_(v17 + 0x28,&v2,a0[1]);
          }
        }
        else if (v31) { // branch-flip
          if (v34 != CONCAT17(v26,v25) || CONCAT17(v33,v32) != CONCAT17(v24,v23)) goto label_1059547ec;
        }
        else if ((CONCAT17(v33,v32) != CONCAT17(v24,v23) || v34 != CONCAT17(v26,v25)) || v35 != v27) goto label_1059547ec;
label_105954844:
        v3 = *(unsigned int *)&a0[2];
        if (v13 < v3) {
          v17 = a0[v13 * 0x89 + 0x127];
          v18 = a0[v13 * 0x89 + 0x128];
          v19 = a0[v13 * 0x89 + 0x129];
          v16 = a0[v13 * 0x89 + 0x12a];
          a0[v13 * 5 + 7] = a0[v13 * 0x89 + 299];
          a0[v13 * 5 + 5] = v19;
          a0[v13 * 5 + 6] = v16;
          a0[v13 * 5 + 3] = v17;
          a0[v13 * 5 + 4] = v18;
          return;
        }
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v13,v3,0x10992c560); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      goto label_10595489c;
    }
    v3 = *(unsigned int *)&a0[0xa3];
    v13 = *a1;
    if (v3 <= v13) goto label_1059548ac;
    v18 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1v_7history12WorktreeFileENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1v_(&a0[v13 + 0xa4]);
    __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E27revert_pending_cycle_breakss_0Es_0EB16_(v18,&a1[1],a2 + -1,a3,a4);
    v17 = v11; // branch-flip
    if (*(unsigned int *)(v18 + 0x10)) {
      v19 = *(unsigned int *)(v18 + 0x10) * 0x28UL;
      v10 = (unsigned long *)(v18 + 0x21);
      v12 = '\x02';
      do {
        while ((v8 = ((char *)v10)[-1], v12 == '\x02' || (v8 == '\x02'))) {
          if (v8 != '\x02') {
            v17 = *(long *)((long)v10 + -9);
            v2 = *v10;
            v38 = (undefined7)v10[1];
            v41 = *(long *)((long)v10 + 0x17);
            v40 = (undefined7)((unsigned long)*(unsigned long *)((long)v10 + 0xf) >> 8);
            v39 = (char)*(unsigned long *)((long)v10 + 0xf);
          }
          v44 = v2;
          v45 = v38;
          v48 = v41;
          v47 = v40;
          v46 = v39;
          v10 = &v10[5];
          v19 -= 0x28;
          v12 = v8;
          if (!v19) goto label_10595466c;
        }
        v17 = *(long *)((long)v10 + -9);
        v44 = *v10;
        v45 = (undefined7)v10[1];
        v20 = *(char (*)[16])((long)v10 + 0xf);
        v48 = SUB168(v20,8);
        v47 = SUB167(v20,1);
        v46 = SUB161(v20,0);
        v10 = &v10[5];
        v19 -= 0x28;
        v12 = v8;
      } while (v19);
    }
    else {
      v8 = '\x02';
    }
label_10595466c:
    v3 = *(unsigned int *)&a0[2];
    if (v13 < v3) {
      a0[v13 * 5 + 3] = v17;
      *(char *)&a0[v13 * 5 + 4] = v8;
      *(unsigned long *)((long)a0 + v13 * 0x28 + 0x21) = v44;
      *(unsigned long *)((long)a0 + v13 * 0x28 + 0x29) = CONCAT17(v46,v45);
      a0[v13 * 5 + 6] = CONCAT71(v47,v46);
      a0[v13 * 5 + 7] = v48;
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10992c500);
    v3 = v4;
label_10595489c:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v13,v3,0x10992c548);
    v3 = v5;
label_1059548ac:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v13,v3,0x10992c518);
    v3 = v6;
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v13,v3,0x10992c530);
  v3 = v7;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v13,v3,0x10992c560);
}

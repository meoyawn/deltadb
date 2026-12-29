// Generated c pseudocode; not original source.
// Address: 0x10595329c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E13resolve_cycle0Es_0EB16_(long *a0,unsigned long *a1,long a2,unsigned long *a3,long *a4,long *a5) // return-dupe
{
  char v1 [16]; // q0 | q1 | stack - 0x100 | stack - 0xd0 | stack - 0xf0 | stack - 0xf7 | stack - 0xf8
  char v2 [16]; // q1 | stack - 0xc0 | stack - 0xe3 | stack - 0xe7 | stack - 0xef | stack - 0xf0
  char v3 [16]; // q0 | stack - 0x100 | stack - 0x130 | stack - 0x81 | stack - 0xb8 | stack - 0xb9 | stack - 0xc0 | stack - 0xc1
  char v4 [16]; // q0 | stack - 0xa0 | stack - 0xa1
  long v5; // d0 | stack - 0x100 | stack - 0xd0
  long v6; // stack - 0x130 | x9
  long v7; // stack - 0x100 | x8
  long v8; // d0 | q0 | q1 | stack - 0x118 | tmp_ldxn | x11 | x20 | x22 | x25 | x8
  unsigned long *v9; // stack - 0x150 | x1 | x22 | x25 | x26 | x8
  unsigned long v10; // x1
  unsigned long v11; // x1
  unsigned long *v12; // x1
  char v13; // w12 | w23 | w8
  unsigned long *v14; // x25 | x26 | x8
  unsigned long v15; // x1 | x20 | x8 | x9
  long *v16; // x10 | x21 | x23 | x25 | x26 | x8
  long v17; // x11
  char (*v18)[16]; // x11
  char v19; // w12 | w8
  long v20; // x12 | x20
  long v21; // x12
  long v22; // x13 | x20 | x22
  long v23; // x13
  long v24; // x13
  long v25; // x13
  long v26; // x14 | x24
  long v27; // x14
  long v28; // x14
  long v29; // x14
  long v30; // stack - 0x158 | x15
  long v31; // x15
  long v32; // x15
  long *v33; // x0 | x19
  unsigned long v34; // x20
  unsigned long v35; // x10 | x20
  long *v36; // x21 | x25 | x26 | x8
  unsigned long *v37; // stack - 0x150 | x22 | x8
  long v38; // q0 | x0 | x22 | x25
  long *v39; // x23 | x5
  char v40; // w25
  unsigned long *v41; // x26 | x8
  unsigned long *v42; // x26 | x8
  long *v43; // x27
  long *v44; // x28
  long v45; // d1 | x28 | x9
  long v46; // q1
  long *v47; // stack - 0x148 | x11 | x12 | x21 | x25 | x26 | x8 | x9
  unsigned long *v48; // stack - 0x140 | x22 | x3 | x9
  unsigned long *v49; // stack - 0x138 | stack - 0x140 | x0 | x22 | x3 | x9
  char v50; // stack - 0x128 | w9
  undefined7 v51; // stack - 0x127
  char v52; // stack - 0x120
  undefined7 v53; // stack - 0x11f
  char v54; // stack - 0x118
  int v55; // stack - 0x117 | w13
  undefined3 v56; // stack - 0x113
  long v57; // stack - 0x110 | w9 | x8
  char v58; // stack - 0xf8 | w8
  undefined7 v59; // stack - 0xf7
  char v60; // stack - 0xf0
  long v61; // stack - 0xef | x10 | x9
  int v62; // stack - 0xe7 | w12
  undefined3 v63; // stack - 0xe3
  long v64; // stack - 0xb0 | stack - 0xe0 | x8
  undefined7 v65; // stack - 0xc8
  char v66; // stack - 0xc1
  undefined7 v67; // stack - 0xc0
  char v68; // stack - 0xb9
  undefined7 v69; // stack - 0xb8
  char v70; // stack - 0xb1
  undefined7 v71; // stack - 0xb0
  char v72; // stack - 0xa9
  undefined7 v73; // stack - 0xa8
  char v74; // stack - 0xa1
  char v75 [15]; // stack - 0xa0
  long v76; // d0 | stack - 0x90 | stack - 0xd0
  undefined7 v77; // stack - 0x88 | stack - 0xc8
  char v78; // stack - 0x81 | stack - 0xc1
  undefined7 v79; // stack - 0x80 | stack - 0xc0
  long v80; // q0 | stack - 0x79
  
  if (a2) { // branch-flip
    v43 = &v5;
    if (*a0 != 1) { // branch-flip
      v15 = *(unsigned int *)&a0[0xa3];
      v34 = *a1;
      if (v15 <= v34) goto label_10595382c;
      v38 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1v_7history12WorktreeFileENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1v_(&a0[v34 + 0xa4]);
      __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E13resolve_cycle0Es_0EB16_(v38,&a1[1],a2 + -1,a3,a4,a5);
      v8 = v17; // branch-flip
      if (*(unsigned int *)(v38 + 0x10)) {
        v45 = *(unsigned int *)(v38 + 0x10) * 0x28UL;
        v16 = (long *)(v38 + 0x21);
        v19 = '\x02';
        do {
          while ((v13 = ((char *)v16)[-1], v19 != '\x02' && (v13 != '\x02'))) {
            v8 = *(long *)((long)v16 + -9);
            v76 = *v16;
            v77 = (undefined7)v16[1];
            *(unsigned __int128 *)v3 = *(char (*)[16])((long)v16 + 0xf);
            v80 = SUB168(*(unsigned __int128 *)v3,8);
            v79 = SUB167(*(unsigned __int128 *)v3,1);
            v78 = SUB161(*(unsigned __int128 *)v3,0);
            v16 = &v16[5];
            v45 -= 0x28;
            v19 = v13;
            if (!v45) goto label_1059534c8;
          }
          if (v13 != '\x02') {
            v8 = *(long *)((long)v16 + -9);
            v5 = *v16;
            v65 = (undefined7)v16[1];
            v67 = (undefined7)((unsigned long)*(unsigned long *)((long)v16 + 0xf) >> 8);
            v66 = (char)*(unsigned long *)((long)v16 + 0xf);
            v69 = (undefined7)((unsigned long)*(unsigned long *)((long)v16 + 0x17) >> 8);
            v68 = (char)*(unsigned long *)((long)v16 + 0x17);
          }
          v76 = v5;
          v77 = v65;
          memcpy(&v3[1],&v67,7);
          v3[0] = v66;
          v3[8] = v68;
          memcpy(&v3[9],&v69,7);
          v80 = SUB168(*(unsigned __int128 *)v3,8);
          v79 = v67;
          v78 = v66;
          v16 = &v16[5];
          v45 -= 0x28;
          v19 = v13;
        } while (v45);
      }
      else {
        v13 = '\x02';
      }
label_1059534c8:
      v15 = *(unsigned int *)&a0[2];
      if (v34 < v15) {
        a0[v34 * 5 + 3] = v8;
        *(char *)&a0[v34 * 5 + 4] = v13;
        *(long *)((long)a0 + v34 * 0x28 + 0x21) = v76;
        *(unsigned long *)((long)a0 + v34 * 0x28 + 0x29) = CONCAT17(v78,v77);
        a0[v34 * 5 + 6] = CONCAT71(v79,v78);
        a0[v34 * 5 + 7] = v80;
        return;
      }
    }
    else {
      v49 = (unsigned long *)*a1;
      if (v49 < (unsigned long *)(unsigned long)*(unsigned int *)&a0[0xa3]) {
        v36 = &a0[(long)v49 * 0x89 + 0xa4];
        if (a5) {
          v57 = a0[(long)v49 * 0x89 + 299];
          *(unsigned __int128 *)v3 = *(char (*)[16])&a0[(long)v49 * 0x89 + 0x127];
          v8 = a0[(long)v49 * 0x89 + 0x12a];
          v51 = SUB167(*(unsigned __int128 *)v3,9);
          v50 = SUB161(*(unsigned __int128 *)v3,8);
          v6 = SUB168(*(unsigned __int128 *)v3,0);
          v53 = (undefined7)((unsigned long)a0[(long)v49 * 0x89 + 0x129] >> 8);
          v52 = (char)a0[(long)v49 * 0x89 + 0x129];
          v56 = (undefined3)((unsigned long)v8 >> 0x28);
          v55 = (unsigned long)v8 >> 8;
          v54 = (char)v8;
          v37 = (unsigned long *)&a0[(long)v49 * 0x89 + 0xb0];
          v35 = *v37;
          v47 = *v36;
          v41 = (unsigned long *)&a0[(long)v49 * 0x89 + 0xa5];
          v15 = *v41;
          if (v35 <= 1) {
            v15 = v35;
            v47 = v36;
          }
          v48 = a3;
          if (v15) {
            v38 = 0;
            v45 = v15 * 0x60;
            v8 = (long)v47;
            do {
              if (__RNvXsL_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v8,a4) & 1) {
                v18 = (char (*)[16])&a0[(long)v49 * 0x89 + 0x127];
                goto label_1059535b0;
              }
              v8 += 0x60;
              v38 += 1;
              v45 -= 0x60;
              v44 = NULL;
              v22 = v23;
              v26 = v27;
              v30 = v31;
            } while (v45);
          }
          v40 = *(char *)&a4[1];
          if (v40 != '\x02') {
            v44 = (long *)a4[9];
            v8 = *v44;
            *v44 = v8 + 1;
            if (v8 < 0) {
              (*(void *)SoftwareBreakpoint(1,0x105953860))(); // jump-as-call, return-dupe
              return;
            }
            v26 = a4[10];
            v22 = a4[0xb];
            v30 = *a4;
            v5 = *(long *)((long)a4 + 9);
            v65 = (undefined7)*(unsigned long *)((long)a4 + 0x11);
            v67 = (undefined7)((unsigned long)a4[3] >> 8);
            v66 = (char)a4[3];
            v69 = (undefined7)((unsigned long)a4[4] >> 8);
            v68 = (char)a4[4];
            v71 = (undefined7)((unsigned long)a4[5] >> 8);
            v70 = (char)a4[5];
            v73 = (undefined7)((unsigned long)a4[6] >> 8);
            v72 = (char)a4[6];
            v75._0_15_ = SUB1615(*(char (*)[16])&a4[7],1);
            v74 = SUB161(*(char (*)[16])&a4[7],0);
          }
          v9 = v41;
          if (v35 <= 1) {
            v35 = 1;
            v9 = v37;
          }
          v15 = *v9;
          v33 = a0;
          v39 = a5;
          if (v15 == v35) goto label_1059537c0;
          goto label_10595354c;
        }
        v9 = (unsigned long *)&a0[(long)v49 * 0x89 + 0xb0];
        v35 = *v9;
        v47 = (long *)*v36;
        v42 = (unsigned long *)&a0[(long)v49 * 0x89 + 0xa5];
        v15 = *v42;
        if (v35 <= 1) {
          v15 = v35;
          v47 = v36;
        }
        if (v15) {
          v44 = NULL;
          v8 = v15 * 0x60;
          v16 = v47;
          do {
            if (__RNvXsL_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v16,a4) & 1) goto label_1059536d4;
            v16 = &v16[0xc];
            v44 = (long *)((long)v44 + 1);
            v8 -= 0x60;
            v20 = v21;
            v22 = v24;
            v26 = v28;
          } while (v8);
        }
        v13 = *(char *)&a4[1];
        if (v13 != '\x02') {
          v44 = (long *)a4[9];
          v8 = *v44;
          *v44 = v8 + 1;
          if (v8 < 0) {
            (*(void *)SoftwareBreakpoint(1,0x105953860))();
            return;
          }
          v22 = a4[10];
          v20 = a4[0xb];
          v26 = *a4;
          v5 = *(long *)((long)a4 + 9);
          v65 = (undefined7)*(unsigned long *)((long)a4 + 0x11);
          v67 = (undefined7)((unsigned long)a4[3] >> 8);
          v66 = (char)a4[3];
          v69 = (undefined7)((unsigned long)a4[4] >> 8);
          v68 = (char)a4[4];
          v71 = (undefined7)((unsigned long)a4[5] >> 8);
          v70 = (char)a4[5];
          v73 = (undefined7)((unsigned long)a4[6] >> 8);
          v72 = (char)a4[6];
          v75._0_15_ = SUB1615(*(char (*)[16])&a4[7],1);
          v74 = SUB161(*(char (*)[16])&a4[7],0);
        }
        v14 = v42;
        if (v35 <= 1) {
          v35 = 1;
          v14 = v9;
        }
        v15 = *v14;
        if (v15 == v35) {
          __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_E21reserve_one_uncheckedBM_(v36);
          v47 = (long *)*v36;
          v15 = a0[(long)v49 * 0x89 + 0xa5];
          v14 = v42;
        }
        v47 = &v47[v15 * 0xc];
        *(long *)((long)v47 + 9) = v5;
        *(unsigned long *)((long)v47 + 0x11) = CONCAT17(v66,v65);
        *v47 = v26;
        *(char *)&v47[1] = v13;
        *(unsigned long *)((long)v47 + 0x19) = CONCAT17(v68,v67);
        *(unsigned long *)((long)v47 + 0x21) = CONCAT17(v70,v69);
        *(unsigned long *)((long)v47 + 0x29) = CONCAT17(v72,v71);
        *(unsigned long *)((long)v47 + 0x31) = CONCAT17(v74,v73);
        memcpy(&v4[1],&v75,0xf);
        v4[0] = v74;
        *(char (*)[16])&v47[7] = *(unsigned __int128 *)v4;
        v47[9] = (long)v44;
        v47[10] = v22;
        v47[0xb] = v20;
        *v14 = *v14 + 1;
        v15 = *v42;
        if (*v9 <= 1)
          v15 = *v9;
        v44 = (long *)(v15 - 1);
label_1059536d4:
        a0[(long)v49 * 0x89 + 0xb1] = (long)v44;
        *(char *)a3 = 1;
        goto label_105953768;
      }
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v49,(unsigned long *)(unsigned long)*(unsigned int *)&a0[0xa3],0x10992c548);
      v15 = v10;
label_10595382c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v34,v15,0x10992c518);
      v15 = v11;
      a3 = v37;
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v34,v15,0x10992c530);
    v9 = v12;
    v49 = a3;
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10992c500);
    v22 = v25;
    v26 = v29;
    v30 = v32;
label_1059537c0:
    v9 = v41;
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_E21reserve_one_uncheckedBM_(v36);
    v47 = *v36;
    v15 = v36[1];
    v41 = v9;
label_10595354c:
    v18 = (char (*)[16])&v36[0x83];
    v47 = (long *)((long)v47 + v15 * 0x60);
    *(long *)((long)v47 + 9) = v5;
    *(unsigned long *)((long)v47 + 0x11) = CONCAT17(v66,v65);
    *v47 = v30;
    *(char *)&v47[1] = v40;
    *(unsigned long *)((long)v47 + 0x19) = CONCAT17(v68,v67);
    *(unsigned long *)((long)v47 + 0x21) = CONCAT17(v70,v69);
    *(unsigned long *)((long)v47 + 0x29) = CONCAT17(v72,v71);
    *(unsigned long *)((long)v47 + 0x31) = CONCAT17(v74,v73);
    v8 = *(long *)((long)v43 + 0x37);
    v47[7] = *(long *)((long)v43 + 0x2f);
    v47[8] = v8;
    v47[9] = (long)v44;
    v47[10] = v26;
    v47[0xb] = v22;
    *v9 = *v9 + 1;
    v15 = *v41;
    if (*v37 <= 1)
      v15 = *v37;
    v38 = v15 - 1;
    a0 = v33;
    a5 = v39;
label_1059535b0:
    v36[0xd] = v38;
    *(char *)v48 = 1;
    *(unsigned __int128 *)v3 = *v18;
    *(unsigned __int128 *)v1 = v18[1];
    v59 = SUB167(*(unsigned __int128 *)v3,9);
    v58 = SUB161(*(unsigned __int128 *)v3,8);
    v7 = SUB168(*(unsigned __int128 *)v3,0);
    v63 = SUB163(*(unsigned __int128 *)v1,0xd);
    v62 = SUB164(*(unsigned __int128 *)v1,9);
    v61 = SUB168(*(unsigned __int128 *)v1,1);
    v60 = SUB161(*(unsigned __int128 *)v1,0);
    v64 = *(long *)v18[2];
    if ((((int)v64 != (int)v57) || (v7 != v6)) || (v58 != v50)) {
label_105953710:
      v8 = a5[1];
      if (*a5 != 1) { // branch-flip
        __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6removeB1e_(v8 + 8,&v6);
        __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1e_(v8 + 8,&v7,a0[1]);
      }
      else {
        __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6removeB1g_(v8 + 0x28,&v6);
        v1[8] = v58;
        *(unsigned long *)v1 = v7;
        memcpy(&v1[9],&v59,7);
        *(unsigned long *)&v2[1] = v61;
        v2[0] = v60;
        *(unsigned int *)&v2[9] = v62;
        memcpy(&v2[0xd],&v63,3);
        v66 = (char)((undefined7)v59 >> 0x30);
        v65 = SUB167(*(unsigned __int128 *)v1,8);
        v5 = v7;
        v70 = (char)((undefined3)v63 >> 0x10);
        v69 = SUB167(*(unsigned __int128 *)v2,8);
        v68 = (char)((unsigned long)v61 >> 0x30);
        v67 = CONCAT61((undefined6)v61,v60);
        v72 = (char)((unsigned long)v64 >> 0x38);
        v71 = (undefined7)v64;
        __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1g_(v8 + 0x28,&v5,a0[1]);
      }
    }
    else if (v58) { // branch-flip
      if (v61 != CONCAT17(v54,v53) || CONCAT17(v60,v59) != CONCAT17(v52,v51)) goto label_105953710;
    }
    else if ((CONCAT17(v60,v59) != CONCAT17(v52,v51) || v61 != CONCAT17(v54,v53)) || v62 != v55) goto label_105953710;
label_105953768:
    v9 = (unsigned long *)(unsigned long)*(unsigned int *)&a0[2];
    if (v49 < v9) {
      v8 = v36[0x83];
      v38 = v36[0x84];
      v45 = v36[0x85];
      v46 = v36[0x86];
      a0[(long)v49 * 5 + 7] = v36[0x87];
      a0[(long)v49 * 5 + 5] = v45;
      a0[(long)v49 * 5 + 6] = v46;
      a0[(long)v49 * 5 + 3] = v8;
      a0[(long)v49 * 5 + 4] = v38;
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v49,v9,0x10992c560);
  (*(void *)SoftwareBreakpoint(1,0x105953860))();
  return;
}

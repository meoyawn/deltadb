// Generated c pseudocode; not original source.
// Address: 0x105953860; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E14relocate_inode0Es_0EB16_(long *a0,unsigned long *a1,long a2,char (*a3)[16],long *a4) // return-dupe
{
  unsigned long *v1; // x25
  char v2 [16]; // q1 | stack - 0x103 | stack - 0x107 | stack - 0x10f | stack - 0x110 | stack - 0xe0
  char v3 [16]; // q0 | stack - 0x120 | stack - 0x81 | stack - 0xd8 | stack - 0xd9 | stack - 0xe0 | stack - 0xe1 | stack - 0xf0 | x1:x0
  long *v4; // q0 | stack - 0xa8 | x8
  long v5; // d0 | stack - 0x150 | x9
  long v6; // d0 | stack - 0x120 | stack - 0xf0
  long v7; // stack - 0x120 | x8
  unsigned long v8; // x1 | x10 | x23 | x26 | x27 | x28 | x8 | x9
  unsigned long v9; // x1
  unsigned long v10; // x1
  char v11; // w12 | w8
  char (*v12)[16]; // x8
  long *v13; // x10 | x21 | x23 | x24 | x25 | x26 | x27 | x28 | x8
  long v14; // x11
  char v15; // w12 | w8
  unsigned long v16; // x20
  unsigned long v17; // d0 | d1 | q0 | q1 | stack - 0x138 | tmp_ldxn | x11 | x19 | x20 | x24 | x26 | x27 | x8
  long *v18; // x21 | x25 | x26 | x27 | x28
  char (*v19)[16]; // x22 | x3
  unsigned long *v20; // x21 | x24 | x25 | x26 | x27 | x28 | x9
  long v21; // q1 | x24
  long *v22; // x21 | x25 | x26 | x27 | x28 | x8
  unsigned long *v23; // x25 | x27
  unsigned long *v24; // x21 | x25 | x26 | x27 | x28 | x9
  unsigned long v25; // x10 | x26 | x27
  unsigned long *v26; // x27
  long v27; // d1 | q0 | q1 | x0 | x19 | x20 | x24 | x25 | x26 | x27
  long v28; // d1 | q1 | x26 | x28 | x9
  unsigned long v29; // d1 | q0
  unsigned long v30; // d1 | q1
  unsigned long v31; // q1
  long *v32; // stack - 0x168 | x14 | x23 | x4
  unsigned long v33; // stack - 0x160 | x0
  long *v34; // stack - 0x158 | x0 | x19
  char v35; // stack - 0x148 | w9
  undefined7 v36; // stack - 0x147
  char v37; // stack - 0x140
  undefined7 v38; // stack - 0x13f
  char v39; // stack - 0x138
  int v40; // stack - 0x137 | w13
  undefined3 v41; // stack - 0x133
  long v42; // stack - 0x130 | w9 | x8
  char v43; // stack - 0x118 | w8
  undefined7 v44; // stack - 0x117
  char v45; // stack - 0x110
  long v46; // stack - 0x10f | x10 | x9
  int v47; // stack - 0x107 | w12
  undefined3 v48; // stack - 0x103
  unsigned long v49; // stack - 0x100 | x8
  char v50; // stack - 0x118 | stack - 0xe8 | w8
  undefined6 v51; // stack - 0xe7
  char v52; // stack - 0xe1
  undefined7 v53; // stack - 0xe0
  char v54; // stack - 0xd9
  undefined7 v55; // stack - 0xd8
  char v56; // stack - 0xd1
  unsigned long v57; // d0 | stack - 0x100 | stack - 0xd0 | x8
  unsigned long v58; // q0 | stack - 0xc8
  unsigned long v59; // d1 | stack - 0xc0
  unsigned long v60; // q1 | stack - 0xb8
  unsigned long v61; // d0 | stack - 0xb0
  unsigned long v62; // d1 | stack - 0xa0
  unsigned long v63; // q1 | stack - 0x98
  long v64; // d0 | stack - 0x90 | stack - 0xf0
  undefined7 v65; // stack - 0x88
  char v66; // stack - 0x81 | stack - 0xe1
  undefined7 v67; // stack - 0x80 | stack - 0xe0
  long v68; // q0 | stack - 0x79
  
  if (a2) { // branch-flip
    if (*a0 != 1) { // branch-flip
      v8 = *(unsigned int *)&a0[0xa3];
      v16 = *a1;
      if (v8 <= v16) goto label_105953f00;
      v27 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB1v_7history12WorktreeFileENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1v_(&a0[v16 + 0xa4]);
      __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB16_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMso_B6_INtB6_5BTreeB11_B2k_E6updateNtB14_7InodeIduNCNvMsg_B14_INtB14_8FileTreeB2k_B1P_E14relocate_inode0Es_0EB16_(v27,&a1[1],a2 + -1,a3,a4);
      v17 = v14; // branch-flip
      if (*(unsigned int *)(v27 + 0x10)) {
        v28 = *(unsigned int *)(v27 + 0x10) * 0x28UL;
        v13 = (long *)(v27 + 0x21);
        v15 = '\x02';
        do {
          while ((v11 = ((char *)v13)[-1], v15 != '\x02' && (v11 != '\x02'))) {
            v17 = *(long *)((long)v13 + -9);
            v64 = *v13;
            v65 = (undefined7)v13[1];
            *(unsigned __int128 *)v3 = *(char (*)[16])((long)v13 + 0xf);
            v68 = SUB168(*(unsigned __int128 *)v3,8);
            v67 = SUB167(*(unsigned __int128 *)v3,1);
            v66 = SUB161(*(unsigned __int128 *)v3,0);
            v13 = &v13[5];
            v28 -= 0x28;
            v15 = v11;
            if (!v28) goto label_105953aa4;
          }
          if (v11 != '\x02') {
            v17 = *(long *)((long)v13 + -9);
            v6 = *v13;
            v51 = (undefined6)((unsigned long)v13[1] >> 8);
            v50 = v13[1];
            v53 = (undefined7)((unsigned long)*(unsigned long *)((long)v13 + 0xf) >> 8);
            v52 = (char)*(unsigned long *)((long)v13 + 0xf);
            v55 = (undefined7)((unsigned long)*(unsigned long *)((long)v13 + 0x17) >> 8);
            v54 = (char)*(unsigned long *)((long)v13 + 0x17);
          }
          v65 = CONCAT61(v51,v50);
          v64 = v6;
          memcpy(&v3[1],&v53,7);
          v3[0] = v52;
          v3[8] = v54;
          memcpy(&v3[9],&v55,7);
          v68 = SUB168(*(unsigned __int128 *)v3,8);
          v67 = v53;
          v66 = v52;
          v13 = &v13[5];
          v28 -= 0x28;
          v15 = v11;
        } while (v28);
      }
      else {
        v11 = '\x02';
      }
label_105953aa4:
      v8 = *(unsigned int *)&a0[2];
      if (v16 < v8) {
        a0[v16 * 5 + 3] = v17;
        *(char *)&a0[v16 * 5 + 4] = v11;
        *(long *)((long)a0 + v16 * 0x28 + 0x21) = v64;
        *(unsigned long *)((long)a0 + v16 * 0x28 + 0x29) = CONCAT17(v66,v65);
        a0[v16 * 5 + 6] = CONCAT71(v67,v66);
        a0[v16 * 5 + 7] = v68;
        return;
      }
    }
    else {
      v33 = *a1;
      if (v33 < *(unsigned int *)&a0[0xa3]) {
        v18 = &a0[v33 * 0x89 + 0xa4];
        v34 = a0; // branch-flip
        if (a4) {
          v42 = a0[v33 * 0x89 + 299];
          v5 = a0[v33 * 0x89 + 0x127];
          v17 = a0[v33 * 0x89 + 0x12a];
          v36 = (undefined7)((unsigned long)a0[v33 * 0x89 + 0x128] >> 8);
          v35 = a0[v33 * 0x89 + 0x128];
          v38 = (undefined7)((unsigned long)a0[v33 * 0x89 + 0x129] >> 8);
          v37 = (char)a0[v33 * 0x89 + 0x129];
          v41 = (undefined3)(v17 >> 0x28);
          v40 = v17 >> 8;
          v39 = (char)v17;
          v57 = *(unsigned long *)a3[2];
          v58 = *(unsigned long *)&a3[2][8];
          v59 = *(unsigned long *)a3[3];
          v60 = *(unsigned long *)&a3[3][8];
          v61 = *(unsigned long *)a3[4];
          v4 = *(long **)&a3[4][8];
          v62 = *(unsigned long *)a3[5];
          v63 = *(unsigned long *)&a3[5][8];
          *(unsigned __int128 *)v3 = *a3;
          v25 = a0[v33 * 0x89 + 0xb0];
          v52 = SUB161(*(unsigned __int128 *)v3,0xf);
          v51 = SUB166(*(unsigned __int128 *)v3,9);
          v50 = SUB161(*(unsigned __int128 *)v3,8);
          v6 = SUB168(*(unsigned __int128 *)v3,0);
          v54 = (char)((unsigned long)*(unsigned long *)a3[1] >> 0x38);
          v53 = (undefined7)*(unsigned long *)a3[1];
          v56 = (char)((unsigned long)*(unsigned long *)&a3[1][8] >> 0x38);
          v55 = (undefined7)*(unsigned long *)&a3[1][8];
          v26 = (unsigned long *)&a0[v33 * 0x89 + 0xa5];
          v8 = *v26;
          v13 = (long *)*v18;
          if (v25 <= 1) {
            v8 = v25;
            v13 = v18;
          }
          v22 = &v13[-0xc];
          v17 = v8 * 0x60;
          do {
            v19 = a3;
            v32 = a4;
            if (!v17) {
              v23 = v26;
              if (v25 <= 1) {
                v25 = 1;
                v23 = (unsigned long *)&a0[v33 * 0x89 + 0xb0];
              }
              v8 = *v23;
              if (v8 != v25) goto label_105953af0;
              goto label_105953ed4;
            }
            v22 = &v22[0xc];
            v17 -= 0x60;
          } while (!(__RNvXsL_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v22,a3) & 1));
          if (v8) {
            if (v8 != 1) { // branch-flip
              v27 = 0;
              v28 = (v8 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
              v17 = 1;
              v22 = v13;
              do {
                v22 = &v22[0xc];
                if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v13,v22) <= '\0') {
                  v27 = v17;
                  v13 = v22;
                }
                v17 += 1;
                v28 -= 1;
              } while (v28);
            }
            else {
              v27 = 0;
            }
            a0[v33 * 0x89 + 0xb1] = v27;
            if (v50 != '\x02') {
              v17 = *v4;
              *v4 = v17 + -1;
              LORelease();
              if (v17 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v4);
              }
            }
            goto label_105953c90;
          }
        }
        else {
          v57 = *(unsigned long *)a3[2];
          v58 = *(unsigned long *)&a3[2][8];
          v59 = *(unsigned long *)a3[3];
          v60 = *(unsigned long *)&a3[3][8];
          v61 = *(unsigned long *)a3[4];
          v4 = *(long **)&a3[4][8];
          v62 = *(unsigned long *)a3[5];
          v63 = *(unsigned long *)&a3[5][8];
          *(unsigned __int128 *)v3 = *a3;
          v25 = a0[v33 * 0x89 + 0xb0];
          v52 = SUB161(*(unsigned __int128 *)v3,0xf);
          v51 = SUB166(*(unsigned __int128 *)v3,9);
          v50 = SUB161(*(unsigned __int128 *)v3,8);
          v6 = SUB168(*(unsigned __int128 *)v3,0);
          v54 = (char)((unsigned long)*(unsigned long *)a3[1] >> 0x38);
          v53 = (undefined7)*(unsigned long *)a3[1];
          v56 = (char)((unsigned long)*(unsigned long *)&a3[1][8] >> 0x38);
          v55 = (undefined7)*(unsigned long *)&a3[1][8];
          v23 = (unsigned long *)&a0[v33 * 0x89 + 0xa5];
          v8 = *v23;
          v13 = (long *)*v18;
          if (v25 <= 1) {
            v8 = v25;
            v13 = v18;
          }
          v17 = (long)v13 + -0x60;
          v27 = v8 * 0x60;
          do {
            if (!v27) {
              v1 = v23;
              if (v25 <= 1) {
                v25 = 1;
                v1 = (unsigned long *)&a0[v33 * 0x89 + 0xb0];
              }
              v8 = *v1;
              if (v8 != v25) // branch-flip
                v23 = v1;
              else {
                __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_E21reserve_one_uncheckedBM_(v18);
                v13 = *v18;
                v8 = a0[v33 * 0x89 + 0xa5];
              }
              v12 = (char (*)[16])((long)v13 + v8 * 0x60);
              v29 = *(unsigned long *)&a3[2][8];
              v30 = *(unsigned long *)a3[3];
              v31 = *(unsigned long *)&a3[3][8];
              *(unsigned long *)v12[2] = *(unsigned long *)a3[2];
              *(unsigned long *)&v12[2][8] = v29;
              *(unsigned long *)v12[3] = v30;
              *(unsigned long *)&v12[3][8] = v31;
              v29 = *(unsigned long *)&a3[4][8];
              v30 = *(unsigned long *)a3[5];
              v31 = *(unsigned long *)&a3[5][8];
              *(unsigned long *)v12[4] = *(unsigned long *)a3[4];
              *(unsigned long *)&v12[4][8] = v29;
              *(unsigned long *)v12[5] = v30;
              *(unsigned long *)&v12[5][8] = v31;
              v29 = *(unsigned long *)a3[1];
              v30 = *(unsigned long *)&a3[1][8];
              *v12 = *a3;
              *(unsigned long *)v12[1] = v29;
              *(unsigned long *)&v12[1][8] = v30;
              *v23 = *v23 + 1;
              v8 = a0[v33 * 0x89 + 0xa5];
              v13 = (long *)*v18;
              if ((unsigned long)a0[v33 * 0x89 + 0xb0] <= 1) {
                v8 = a0[v33 * 0x89 + 0xb0];
                v13 = v18;
              }
              if (!v8) {
                *(unsigned __int128 *)v3 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("locations must be non-emptyseal must contain at least one rangeseal ranges must be sorted and non-overlappingseal range could not be resolvedseal ranges must be non-empty and resolvablefragment indexes require parent tracking",0x1b,0x109931330); // return-dupe
                v8 = SUB168(*(unsigned __int128 *)v3,8);
                v33 = SUB168(*(unsigned __int128 *)v3,0);
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v33,v8,0x10992c560); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              if (v8 != 1) { // branch-flip
                v27 = 0;
                v28 = (v8 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
                v17 = 1;
                v21 = (long)v13;
                do {
                  v21 += 0x60;
                  if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v13,v21) <= '\0') {
                    v27 = v17;
                    v13 = (long *)v21;
                  }
                  v17 += 1;
                  v28 -= 1;
                } while (v28);
                a0[v33 * 0x89 + 0xb1] = v27;
              }
              else {
                a0[v33 * 0x89 + 0xb1] = 0;
              }
              goto label_105953de4;
            }
            v17 += 0x60;
            v27 -= 0x60;
          } while (!(__RNvXsL_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v17,a3) & 1));
          if (v8) {
            if (v8 != 1) { // branch-flip
              v27 = 0;
              v28 = (v8 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
              v17 = 1;
              v21 = (long)v13;
              do {
                v21 += 0x60;
                if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v13,v21) <= '\0') {
                  v27 = v17;
                  v13 = (long *)v21;
                }
                v17 += 1;
                v28 -= 1;
              } while (v28);
            }
            else {
              v27 = 0;
            }
            a0[v33 * 0x89 + 0xb1] = v27;
            if (v50 != '\x02') {
              v17 = *v4;
              *v4 = v17 + -1;
              LORelease();
              if (v17 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v4);
              }
            }
label_105953de4:
            **(char **)a3[6] = 1;
            goto label_105953e78;
          }
        }
        *(unsigned __int128 *)v3 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("locations must be non-emptyseal must contain at least one rangeseal ranges must be sorted and non-overlappingseal range could not be resolvedseal ranges must be non-empty and resolvablefragment indexes require parent tracking",0x1b,0x109931330);
        v8 = SUB168(*(unsigned __int128 *)v3,8);
        v33 = SUB168(*(unsigned __int128 *)v3,0);
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v33,v8,0x10992c560);
      }
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v33,(unsigned long)*(unsigned int *)&a0[0xa3],0x10992c548);
      v8 = v9;
label_105953f00:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v8,0x10992c518);
      v8 = v10;
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v8,0x10992c530);
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10992c500);
label_105953ed4:
    v23 = v26;
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_E21reserve_one_uncheckedBM_(v18);
    v13 = (long *)*v18;
    v8 = v18[1];
label_105953af0:
    v12 = (char (*)[16])&v13[v8 * 0xc];
    v17 = *(long *)&v19[2][8];
    v27 = *(long *)v19[3];
    v28 = *(long *)&v19[3][8];
    *(long *)v12[2] = *(long *)v19[2];
    ((long *)v12[2])[1] = v17;
    *(long *)v12[3] = v27;
    ((long *)v12[3])[1] = v28;
    v17 = *(long *)&v19[4][8];
    v27 = *(long *)v19[5];
    v28 = *(long *)&v19[5][8];
    *(long *)v12[4] = *(long *)v19[4];
    ((long *)v12[4])[1] = v17;
    *(long *)v12[5] = v27;
    ((long *)v12[5])[1] = v28;
    v17 = *(long *)v19[1];
    v27 = *(long *)&v19[1][8];
    *v12 = *v19;
    *(long *)v12[1] = v17;
    ((long *)v12[1])[1] = v27;
    *v23 = *v23 + 1;
    v8 = v18[1];
    v20 = (unsigned long *)*v18;
    if ((unsigned long)v18[0xc] <= 1) {
      v8 = v18[0xc];
      v20 = v18;
    }
    if (v8) {
      if (v8 != 1) { // branch-flip
        v27 = 0;
        v28 = (v8 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
        v17 = 1;
        v24 = v20;
        do {
          v24 = &v24[0xc];
          if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v20,v24) <= '\0') {
            v27 = v17;
            v20 = v24;
          }
          v17 += 1;
          v28 -= 1;
        } while (v28);
        v18[0xd] = v27;
      }
      else {
        v18[0xd] = 0;
      }
label_105953c90:
      **(char **)v19[6] = 1;
      *(unsigned __int128 *)v3 = *(char (*)[16])&v18[0x83];
      *(unsigned __int128 *)v2 = *(char (*)[16])&v18[0x85];
      v44 = SUB167(*(unsigned __int128 *)v3,9);
      v43 = SUB161(*(unsigned __int128 *)v3,8);
      v7 = SUB168(*(unsigned __int128 *)v3,0);
      v48 = SUB163(*(unsigned __int128 *)v2,0xd);
      v47 = SUB164(*(unsigned __int128 *)v2,9);
      v46 = SUB168(*(unsigned __int128 *)v2,1);
      v45 = SUB161(*(unsigned __int128 *)v2,0);
      v49 = v18[0x87];
      if ((((int)v49 != (int)v42) || (v7 != v5)) || (v43 != v35)) {
label_105953e20:
        v17 = v32[1];
        if (*v32 != 1) { // branch-flip
          __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6removeB1e_(v17 + 8,&v5);
          __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1e_(v17 + 8,&v7,v34[1]);
        }
        else {
          __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6removeB1g_(v17 + 0x28,&v5);
          *(unsigned long *)&v2[1] = v46;
          v2[0] = v45;
          *(unsigned int *)&v2[9] = v47;
          memcpy(&v2[0xd],&v48,3);
          v52 = (char)((undefined7)v44 >> 0x30);
          v51 = (undefined6)v44;
          v50 = v43;
          v6 = v7;
          v56 = (char)((undefined3)v48 >> 0x10);
          v55 = SUB167(*(unsigned __int128 *)v2,8);
          v54 = (char)((unsigned long)v46 >> 0x30);
          v53 = CONCAT61((undefined6)v46,v45);
          v57 = v49;
          __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1g_(v17 + 0x28,&v6,v34[1]);
        }
      }
      else if (v43) { // branch-flip
        if (v46 != CONCAT17(v39,v38) || CONCAT17(v45,v44) != CONCAT17(v37,v36)) goto label_105953e20;
      }
      else if ((CONCAT17(v45,v44) != CONCAT17(v37,v36) || v46 != CONCAT17(v39,v38)) || v47 != v40) goto label_105953e20;
label_105953e78:
      v8 = *(unsigned int *)&v34[2];
      if (v33 < v8) {
        v17 = v18[0x83];
        v27 = v18[0x84];
        v28 = v18[0x85];
        v21 = v18[0x86];
        v34[v33 * 5 + 7] = v18[0x87];
        v34[v33 * 5 + 5] = v28;
        v34[v33 * 5 + 6] = v21;
        v34[v33 * 5 + 3] = v17;
        v34[v33 * 5 + 4] = v27;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v33,v8,0x10992c560);
    }
  }
  *(unsigned __int128 *)v3 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("locations must be non-emptyseal must contain at least one rangeseal ranges must be sorted and non-overlappingseal range could not be resolvedseal ranges must be non-empty and resolvablefragment indexes require parent tracking",0x1b,0x109931330);
  v8 = SUB168(*(unsigned __int128 *)v3,8);
  v33 = SUB168(*(unsigned __int128 *)v3,0);
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v33,v8,0x10992c560);
}

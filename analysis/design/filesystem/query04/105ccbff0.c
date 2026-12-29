// Generated c pseudocode; not original source.
// Address: 0x105ccbff0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree6insert(long a0,char (*a1)[16],char (*a2)[16],long *a3,unsigned long a4,char a5,unsigned int *a6,unsigned long *a7) // return-dupe x2
{
  undefined16 v1 [2]; // q0 | stack - 0x1c0 | stack - 0x2d0 | stack - 0x2ef | stack - 0x2f0 | stack - 0x2f8 | stack - 0xa7 | stack - 0xa8 | stack - 0xb0 | w8 | x8
  long v2; // stack - 0x2f8 | stack - 0xb0 | x8
  long v3; // stack - 0x88 | x24
  long v4; // d0 | stack - 0x1c0 | stack - 0x2f8 | stack - 0xb0 | x8 | x9
  long v5; // stack - 0x2f8 | stack - 0xb0 | x8
  long *v6 [4]; // stack - 0x1e0 | x8
  long *v7 [2]; // stack - 0x2a0 | x8
  long v8; // tmp_ldxn | x27 | x8
  unsigned long *v9; // x25
  char v10 [16]; // q0 | stack - 0x1a8 | stack - 0x1c0 | stack - 0xa0
  char v11 [16]; // q1 | q2 | stack - 0x1b0 | stack - 0xb0
  unsigned char v12; // stack - 0x2f0 | stack - 0xa8 | w8
  undefined7 v13; // stack - 0x2ef | stack - 0xa7
  unsigned long v14; // d1 | stack - 0x2e8 | stack - 0xa0
  unsigned long v15; // q1 | stack - 0x2e0 | stack - 0x98
  unsigned long v16; // stack - 0x2d8 | x8
  unsigned long v17; // stack - 0x2b0 | stack - 0x2d8 | x8
  char v18; // stack - 0x290 | w8
  unsigned long v19; // stack - 0x288
  unsigned long v20; // stack - 0x268 | x8
  unsigned long v21; // stack - 0x260
  unsigned long v22; // stack - 0x240 | x8
  unsigned char v23; // stack - 0x1b8 | stack - 0x2f0 | stack - 0xa8 | w8
  undefined7 v24; // stack - 0x1b7 | stack - 0x2ef | stack - 0xa7
  char v25; // stack - 0x1b0 | stack - 0xa0
  undefined7 v26; // stack - 0x1af | stack - 0x9f
  char v27; // stack - 0x1a8 | stack - 0x98
  undefined7 v28; // stack - 0x1a7
  unsigned long v29; // stack - 0x1a0 | stack - 0x2d8 | x8
  long *v30; // d1 | stack - 0x198 | stack - 0x318 | stack - 0xd0 | x27 | x3
  unsigned long v31; // q1 | stack - 0x190 | stack - 0x310 | stack - 0xc8 | x25 | x4
  unsigned long v32; // d0 | stack - 0x188
  unsigned long v33; // q0 | stack - 0x180
  unsigned long v34; // d1 | stack - 0x178
  unsigned long v35; // q1 | stack - 0x170
  unsigned long v36; // d0 | stack - 0x168
  unsigned long v37; // q0 | stack - 0x160
  char v38 [16]; // q1 | stack - 0x158
  unsigned long v39; // d0 | stack - 0x148
  unsigned long v40; // q0 | stack - 0x140
  unsigned long v41; // d1 | stack - 0x138
  unsigned long v42; // q1 | stack - 0x130
  unsigned long v43; // stack - 0x128 | x9
  unsigned long v44; // d0 | stack - 0x120
  unsigned long v45; // q0 | stack - 0x118
  unsigned long v46; // d1 | stack - 0x110
  unsigned long v47; // q1 | stack - 0x108
  unsigned long v48; // stack - 0x100 | x8
  unsigned long v49; // d0 | stack - 0xf8
  unsigned long v50; // q0 | stack - 0xf0
  unsigned long v51; // d1 | stack - 0xe8
  unsigned long v52; // q1 | stack - 0xe0
  unsigned long v53; // stack - 0xd8 | x9
  long *v54; // stack - 0x198 | stack - 0x318 | stack - 0xd0 | x27 | x3
  unsigned long v55; // stack - 0x190 | stack - 0x310 | stack - 0xc8 | x25 | x4
  char v56; // stack - 0x304 | stack - 0xc0 | w24 | w5
  unsigned char v57; // stack - 0x2f0 | stack - 0xa8 | w8
  undefined7 v58; // stack - 0x2ef | stack - 0xa7
  char v59; // stack - 0x1b0 | stack - 0xa0
  undefined7 v60; // stack - 0x1af | stack - 0x9f
  char v61; // stack - 0x1a8 | stack - 0x98
  int v62; // stack - 0x97 | w12
  undefined3 v63; // stack - 0x93
  unsigned long v64; // stack - 0x2d8 | stack - 0x90 | x8
  long v65; // stack - 0x300 | stack - 0x80 | x8 | x9
  long v66; // stack - 0x78 | x8
  
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree5child(&v2,a0,a2,&a3[2]);
  if (v12 == 2) goto label_105ccc1a8;
  v58 = v13;
  v57 = v12;
  v5 = v2;
  v60 = (undefined7)((unsigned long)v14 >> 8);
  v59 = (char)v14;
  v63 = (undefined3)((unsigned long)v15 >> 0x28);
  v62 = (unsigned long)v15 >> 8;
  v61 = (char)v15;
  v64 = v16;
  if ((((int)v16 == *(int *)a1[2]) && (v2 == *(long *)*a1)) && (v12 == ((unsigned char *)*a1)[8])) {
    if (v12 & 1) { // branch-flip
      if (CONCAT17(v61,v60) == *(long *)&a1[1][1] && CONCAT17(v59,v13) == *(long *)((long)*a1 + 9)) goto label_105ccc1a8;
    }
    else if ((CONCAT17(v59,v13) == *(long *)((long)*a1 + 9) && CONCAT17(v61,v60) == *(long *)&a1[1][1]) && v62 == *(int *)&a1[1][9]) goto label_105ccc1a8;
  }
  v1[0][8] = v12;
  *(unsigned long *)v1[0] = v2;
  memcpy(&v1[0][9],&v13,7);
  v17 = v16;
  v24 = v13;
  v23 = v12;
  v4 = v2;
  v28 = (undefined7)((unsigned long)v15 >> 8);
  v29 = v16;
  v25 = v59;
  v26 = v60;
  v27 = v61;
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&v3,a0,&v4);
  if (v66) {
    v8 = v66 * 0x28;
    v9 = (unsigned long *)(v65 + 9);
    do {
      if (((unsigned char *)v9)[-1] == 2) break;
      v4 = *(long *)((long)v9 + -9);
      v25 = (char)((unsigned long)*v9 >> 0x38);
      v24 = (undefined7)*v9;
      v26 = (undefined7)v9[1];
      v10 = *(char (*)[16])((long)v9 + 0xf);
      v29 = SUB168(v10,8);
      v28 = SUB167(v10,1);
      v27 = SUB161(v10,0);
      v23 = ((unsigned char *)v9)[-1];
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a0,&v4);
      v9 = &v9[5];
      v8 -= 0x28;
    } while (v8);
  }
  if (v3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v3 * 0x28,8);
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a0,v1);
label_105ccc1a8:
  v8 = *a3;
  *a3 = v8 + 1;
  if (v8 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x105ccc378))(); // jump-as-call
    return;
  }
  v10 = *a2;
  v11 = a2[1];
  v24 = SUB167(v10,9);
  v23 = SUB161(v10,8);
  v4 = SUB168(v10,0);
  v28 = SUB167(v11,9);
  v27 = SUB161(v11,8);
  v26 = SUB167(v11,1);
  v25 = SUB161(v11,0);
  v29 = *(unsigned long *)a2[2];
  v30 = a3;
  v31 = a4;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtNtCshxvaOLs88l5_5alloc4sync3ArceEEBO_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBS_(v1,a0 + 0xe0,&v4,a1);
  if (*a6 & 1)
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapyNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBS_(&v4,a0 + 0x100,*(unsigned long *)&a6[2],a1);
  v44 = *(unsigned long *)*a1;
  v45 = ((unsigned long *)*a1)[1];
  v46 = *(unsigned long *)a1[1];
  v47 = *(unsigned long *)&a1[1][8];
  v11 = *a1;
  v49 = *(unsigned long *)*a2;
  v50 = ((unsigned long *)*a2)[1];
  v51 = *(unsigned long *)a2[1];
  v52 = *(unsigned long *)&a2[1][8];
  v4 = *(long *)a6;
  v24 = (undefined7)((unsigned long)*(unsigned long *)&a6[2] >> 8);
  v23 = (unsigned char)*(unsigned long *)&a6[2];
  v26 = (undefined7)((unsigned long)*(unsigned long *)&a6[4] >> 8);
  v25 = (char)*(unsigned long *)&a6[4];
  v28 = (undefined7)((unsigned long)*(unsigned long *)&a6[6] >> 8);
  v27 = (char)*(unsigned long *)&a6[6];
  v34 = a7[4];
  v35 = a7[5];
  v36 = a7[6];
  v37 = a7[7];
  v30 = (unsigned long)*a7;
  v31 = a7[1];
  v32 = a7[2];
  v33 = a7[3];
  v39 = a7[10];
  v40 = a7[0xb];
  v41 = a7[0xc];
  v42 = a7[0xd];
  *(unsigned __int128 *)v38 = *(char (*)[16])&a7[8];
  v48 = *(unsigned long *)a1[2];
  v53 = *(unsigned long *)a2[2];
  v29 = *(unsigned long *)&a6[8];
  v43 = a7[0xe];
  v10 = a1[1];
  v58 = SUB167(v11,9);
  v57 = SUB161(v11,8);
  v5 = SUB168(v11,0);
  v63 = SUB163(v10,0xd);
  v62 = SUB164(v10,9);
  v61 = SUB161(v10,8);
  v60 = SUB167(v10,1);
  v59 = SUB161(v10,0);
  v64 = *(unsigned long *)a1[2];
  v54 = a3;
  v55 = a4;
  v56 = a5;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBR_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v1,a0 + 0xc0,&v5,&v4);
  if (*(unsigned long *)v1[0] != 2) {
    v8 = *v6[0];
    *v6[0] = v8 + -1;
    LORelease();
    if (v8 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v6);
    }
    if (v22 > 1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v22 << 5,8);
    if ((v18 == '\x01') && (2 <= v20))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v20 << 5,8);
    v8 = *v7[0];
    *v7[0] = v8 + -1;
    LORelease();
    if (v8 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v7);
    return;
  }
  return;
}

// Generated c pseudocode; not original source.
// Address: 0x105ccc78c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree8relocate(long a0,long *a1,char (*a2)[16],long *a3,unsigned long a4) // return-dupe x2
{
  int v1; // w23
  unsigned char v2; // w10
  char v3 [16]; // q0 | q1 | stack - 0x110 | stack - 0xc8 | stack - 0xd0 | stack - 0xe0 | stack - 0xf3 | stack - 0xf7
  undefined9 v4; // tmp
  long v5; // stack - 0x110 | stack - 0x138 | x8
  char v6 [16]; // stack - 0xa0 | x8
  long v7; // stack - 0x110 | stack - 0x138 | stack - 0xe0 | x8 | x9
  long *v8; // stack - 0x148 | x22 | x23 | x3 | x8
  long v9; // stack - 0x78 | x24
  long *v10; // stack - 0x148 | stack - 0xb8 | x23 | x8
  long v11; // tmp_ldxn | x8
  long v12; // tmp_ldxn | x0 | x22 | x25 | x8
  long *v13; // x8
  long *v14; // stack - 0x148 | stack - 0x98 | stack - 0xb8 | x0 | x11 | x13 | x23
  bool v15; // w23
  unsigned long *v16; // x26
  unsigned long v17; // d1 | stack - 0x100 | stack - 0x140 | x24
  char v18 [16]; // q1 | stack - 0xd0
  unsigned long v19; // q1 | stack - 0xf8
  unsigned long v20; // stack - 0x140 | x23 | x24 | x4 | x9
  unsigned char v21; // stack - 0x108 | stack - 0x130 | w8
  undefined7 v22; // stack - 0x107 | stack - 0x12f
  unsigned long v23; // d1 | stack - 0x100 | stack - 0x128
  unsigned long v24; // q1 | stack - 0x120 | stack - 0xf8
  unsigned long v25; // stack - 0x118 | x8
  long v26; // stack - 0x110 | stack - 0x138 | stack - 0xe0 | x8
  unsigned char v27; // stack - 0x108 | stack - 0x130 | stack - 0xd8 | w8
  undefined7 v28; // stack - 0x107 | stack - 0x12f | stack - 0xd7
  char v29; // stack - 0x100 | stack - 0xd0
  undefined7 v30; // stack - 0xcf | stack - 0xff
  char v31; // stack - 0xc8 | stack - 0xf8
  int v32; // stack - 0xf7 | w12
  undefined3 v33; // stack - 0xf3
  unsigned long v34; // stack - 0x118 | stack - 0xc0 | stack - 0xf0 | x8 | x9
  unsigned char v35; // stack - 0x108 | stack - 0x130 | stack - 0xd8 | w8
  undefined7 v36; // stack - 0x107 | stack - 0x12f | stack - 0xd7
  char v37; // stack - 0x100 | stack - 0xd0
  undefined7 v38; // stack - 0xcf | stack - 0xff
  char v39; // stack - 0xc8 | stack - 0xf8
  undefined7 v40; // stack - 0xc7
  unsigned long v41; // stack - 0x118 | stack - 0xc0 | stack - 0xf0 | x10 | x8 | x9
  unsigned long v42; // stack - 0x140 | stack - 0xb0 | x24 | x8 | x9
  long *v43; // stack - 0x98 | x0 | x11 | x13
  char v44 [16]; // stack - 0x90 | x8
  unsigned long v45; // stack - 0x118 | stack - 0x80 | x8
  long v46; // stack - 0x70 | x22
  long v47; // stack - 0x68 | x8
  
  v8 = a3;
  v20 = a4;
  if (!__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a0 + 0xc0)) goto label_105ccc9a0;
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree5child(&v5,a0,a2,&a3[2],a4);
  if (v21 == 2) goto label_105ccca70;
  v28 = v22;
  v27 = v21;
  v26 = v5;
  v30 = (undefined7)((unsigned long)v23 >> 8);
  v29 = (char)v23;
  v33 = (undefined3)((unsigned long)v24 >> 0x28);
  v32 = (unsigned long)v24 >> 8;
  v31 = (char)v24;
  v34 = v25;
  v1 = *(int *)&a1[4];
  if ((((int)v25 != v1) || (v5 != *a1)) || (v21 != *(unsigned char *)&a1[1])) {
label_105ccc880:
    v36 = v22;
    v35 = v21;
    v7 = v5;
    v40 = (undefined7)((unsigned long)v24 >> 8);
    v41 = v25;
    v37 = v29;
    v38 = v30;
    v39 = v31;
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&v6,a0,&v7);
    if (v44) {
      v44 *= 0x28;
      v2 = *(unsigned char *)&a1[1];
      if (v2 & 1) { // branch-flip
        v14 = v43;
        do {
          if (((*(int *)&v14[4] == v1) && (*v14 == *a1)) && ((*(unsigned char *)&v14[1] == v2 && (*(long *)((long)v14 + 0x11) == *(long *)((long)a1 + 0x11) && *(long *)((long)v14 + 9) == *(long *)((long)a1 + 9))))) goto label_105ccc978;
          v14 = &v14[5];
          v44 -= 0x28;
        } while (v44);
      }
      else {
        v14 = v43;
        do {
          if (((*(int *)&v14[4] == v1) && (*v14 == *a1)) && ((*(unsigned char *)&v14[1] == v2 && ((*(long *)((long)v14 + 9) == *(long *)((long)a1 + 9) && *(long *)((long)v14 + 0x11) == *(long *)((long)a1 + 0x11)) && *(int *)((long)v14 + 0x19) == *(int *)((long)a1 + 0x19))))) goto label_105ccc978;
          v14 = &v14[5];
          v44 -= 0x28;
        } while (v44);
      }
    }
    v15 = 0;
    goto label_105ccc984;
  }
  if (v21 & 1) { // branch-flip
    if (CONCAT17(v31,v30) != *(long *)((long)a1 + 0x11) || CONCAT17(v29,v22) != *(long *)((long)a1 + 9)) goto label_105ccc880;
  }
  else if ((CONCAT17(v29,v22) != *(long *)((long)a1 + 9) || CONCAT17(v31,v30) != *(long *)((long)a1 + 0x11)) || v32 != *(int *)((long)a1 + 0x19)) goto label_105ccc880;
  goto label_105ccca70;
label_105ccc978:
  v15 = 1;
label_105ccc984:
  if (v6)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v6 * 0x28,8);
  if (v15) {
label_105ccc9a0:
    v12 = *a3;
    *a3 = v12 + -1;
    LORelease();
    if (v12 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v8);
    return;
  }
  v45 = v25;
  v36 = v22;
  v35 = v21;
  v7 = v5;
  v40 = (undefined7)((unsigned long)v24 >> 8);
  v39 = (char)v24;
  v38 = (undefined7)((unsigned long)v23 >> 8);
  v37 = (char)v23;
  v41 = v25;
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&v9,a0,&v7);
  if (v47) {
    v12 = v47 * 0x28;
    v16 = (unsigned long *)(v46 + 9);
    do {
      if (((unsigned char *)v16)[-1] == 2) break;
      v7 = *(long *)((long)v16 + -9);
      v37 = (char)((unsigned long)*v16 >> 0x38);
      v36 = (undefined7)*v16;
      v38 = (undefined7)v16[1];
      *(unsigned __int128 *)v3 = *(char (*)[16])((long)v16 + 0xf);
      v41 = SUB168(*(unsigned __int128 *)v3,8);
      v40 = SUB167(*(unsigned __int128 *)v3,1);
      v39 = SUB161(*(unsigned __int128 *)v3,0);
      v35 = ((unsigned char *)v16)[-1];
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a0,&v7);
      v16 = &v16[5];
      v12 -= 0x28;
    } while (v12);
  }
  if (v9)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v9 * 0x28,8);
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a0,&v6);
label_105ccca70:
  v12 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a0 + 0xc0,a1);
  if (v12) { // branch-flip
    if (*(char *)(v12 + 0xd0) != '\x02') {
      *(unsigned __int128 *)v3 = *(char (*)[16])(v12 + 200);
      v17 = *(unsigned long *)(void *)(v12 + 0xd8);
      v19 = *(unsigned long *)(v12 + 0xe0);
      v4 = *(void *)(v12 + 0xd8);
      v28 = SUB167(*(unsigned __int128 *)v3,9);
      v27 = SUB161(*(unsigned __int128 *)v3,8);
      v26 = SUB168(*(unsigned __int128 *)v3,0);
      v30 = (undefined7)((unsigned long)v17 >> 8);
      v29 = (char)v17;
      v33 = (undefined3)((unsigned long)v19 >> 0x28);
      v32 = (unsigned long)v19 >> 8;
      v31 = (char)v19;
      v34 = *(unsigned long *)(v12 + 0xe8);
      v11 = **(long **)(v12 + 0xf0);
      **(long **)(v12 + 0xf0) = v11 + 1;
      if (v11 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x105cccbd4))(); // jump-as-call, return-dupe
        return;
      }
      v14 = *(long **)(v12 + 0xf0);
      v42 = *(unsigned long *)(v12 + 0xf8);
      *(unsigned int *)&v3[9] = v32;
      memcpy(&v3,&v4,9);
      memcpy(&v3[0xd],&v33,3);
      v40 = SUB167(*(unsigned __int128 *)v3,9);
      v39 = (char)((undefined9)v4 >> 0x40);
      v38 = (undefined7)((undefined9)v4 >> 8);
      v37 = (char)v4;
      v7 = v26;
      v35 = v27;
      v36 = v28;
      v41 = v34;
      v10 = v14;
      __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtNtCshxvaOLs88l5_5alloc4sync3ArceEEBP_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBT_(&v6,a0 + 0xe0,&v7);
      v12 = *v14;
      *v14 = v12 + -1;
      LORelease();
      if (v12 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v10);
      }
    }
    v12 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a0 + 0xc0,a1);
    if (v12) {
      v17 = v20;
      v14 = v8;
      *(unsigned __int128 *)v3 = a2[1];
      *(char (*)[16])(v12 + 200) = *a2;
      *(char (*)[16])(v12 + 0xd8) = *(unsigned __int128 *)v3;
      *(unsigned long *)(v12 + 0xe8) = *(unsigned long *)a2[2];
      v11 = *v8;
      *v8 = v11 + 1;
      if (0 <= v11) {
        v13 = *(long **)(unsigned long *)(v12 + 0xf0);
        v11 = *v13;
        *v13 = v11 + -1;
        LORelease();
        if (v11 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((unsigned long *)(v12 + 0xf0));
        }
        *(long **)(v12 + 0xf0) = v14;
        *(unsigned long *)(v12 + 0xf8) = v17;
        *(unsigned __int128 *)v3 = *a2;
        v18 = a2[1];
        v36 = SUB167(*(unsigned __int128 *)v3,9);
        v35 = SUB161(*(unsigned __int128 *)v3,8);
        v7 = SUB168(*(unsigned __int128 *)v3,0);
        v40 = SUB167(v18,9);
        v39 = SUB161(v18,8);
        v38 = SUB167(v18,1);
        v37 = SUB161(v18,0);
        v41 = *(unsigned long *)a2[2];
        v10 = v8;
        v42 = v20;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtNtCshxvaOLs88l5_5alloc4sync3ArceEEBO_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBS_(&v6,a0 + 0xe0,&v7,a1);
        return;
      }
      (*(void *)SoftwareBreakpoint(1,0x105cccbd4))();
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("node presentwinning basename came from a valid pathinternal error: entered unreachable code: Equal/Delete should match up/created leaf should have a file versioncreated leaf should have a logical pathguarded above",0xc,0x109938020);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("node presentwinning basename came from a valid pathinternal error: entered unreachable code: Equal/Delete should match up/created leaf should have a file versioncreated leaf should have a logical pathguarded above",0xc,0x109938038);
  (*(void *)SoftwareBreakpoint(1,0x105cccbd4))();
  return;
}

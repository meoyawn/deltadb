// Generated c pseudocode; not original source.
// Address: 0x105c5d1a4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17derive_inode_pathB7_(unsigned long *a0,void *a1,char (*a2)[16]) // return-dupe x5
{
  long *v1; // x0 | x9
  unsigned long ***v2; // x25
  unsigned long ***v3; // x22
  char v4; // w8 | w9
  char v5 [15]; // stack - 0x100 | stack - 0x88 | stack - 0x89 | stack - 0x90
  char v6 [16]; // q1 | q3 | stack - 0x78 | stack - 0xa0 | stack - 0xd0 | stack - 0xf1
  unsigned long ****v7; // stack - 0x228 | x19 | x20 | x8
  long v8; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe0 | x0
  long v9; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe0 | x1
  unsigned long v10; // stack - 0x128 | x10 | x21 | x8 | x9
  char v11; // stack - 0x220
  long v12; // tmp_ldxn | x11
  unsigned long **v13; // tmp_ldxn | x8
  long v14; // stack - 0x238 | x0 | x8
  long *v15; // x0
  unsigned long v16; // d0 | q0 | stack - 0x81 | stack - 0xd8 | x1
  unsigned long v17; // x8
  unsigned long ****v18; // stack - 0x228 | x19 | x20 | x8
  unsigned long v19; // x8
  unsigned long v20; // x10 | x9
  unsigned long v21; // x0 | x9
  unsigned long *v22; // x9
  unsigned long *v23; // x10
  unsigned long v24; // stack - 0x200 | stack - 0x88 | x20 | x22 | x23
  unsigned long v25; // stack - 0x128 | x1 | x10 | x12 | x21 | x8 | x9
  char v26 [16]; // q0 | stack - 0xb0 | stack - 0xd1 | stack - 0xe0 | x1:x0
  undefined7 v27; // stack - 0x21f
  long v28; // stack - 0x200 | stack - 0x88 | x23
  unsigned long v29; // stack - 0x1f8
  long v30; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe0
  undefined7 v31; // stack - 0x118 | stack - 0xd8
  char v32; // stack - 0x111 | stack - 0xa1 | stack - 0xd1
  char v33 [15]; // stack - 0x110
  char v34; // stack - 0x101 | stack - 0x91
  char v35; // stack - 0x81 | stack - 0xf1
  char v36 [15]; // stack - 0xf0
  undefined7 v37; // stack - 0x118 | stack - 0xd8
  char v38; // stack - 0x111 | stack - 0xa1 | stack - 0xd1
  undefined7 v39; // stack - 0xa0 | stack - 0xd0
  char v40; // stack - 0x99 | stack - 0xc9
  undefined7 v41; // stack - 0x98 | stack - 0xc8
  char v42; // stack - 0xc1
  unsigned long v43; // stack - 0xc0 | x8
  char v44; // stack - 0xa8
  undefined6 v45; // stack - 0xa7
  char v46; // stack - 0x111 | stack - 0xa1 | stack - 0xd1
  undefined7 v47; // stack - 0xa0 | stack - 0xd0
  char v48; // stack - 0x99 | stack - 0xc9
  undefined7 v49; // stack - 0x98 | stack - 0xc8
  char v50; // stack - 0x91
  undefined7 v51; // stack - 0x90
  char v52; // stack - 0x89
  undefined7 v53; // stack - 0x88
  char v54; // stack - 0x81
  undefined7 v55; // stack - 0x80
  char v56; // stack - 0x79
  undefined7 v57; // stack - 0x78
  
  v26 = *a2;
  *(unsigned __int128 *)v6 = a2[1];
  v46 = SUB161(v26,0xf);
  v45 = SUB166(v26,9);
  v44 = SUB161(v26,8);
  v8 = SUB168(v26,0);
  v50 = SUB161(*(unsigned __int128 *)v6,0xf);
  v49 = SUB167(*(unsigned __int128 *)v6,8);
  v48 = SUB161(*(unsigned __int128 *)v6,7);
  v47 = SUB167(*(unsigned __int128 *)v6,0);
  v52 = (char)((unsigned long)*(unsigned long *)a2[2] >> 0x38);
  v51 = (undefined7)*(unsigned long *)a2[2];
  v24 = ((long *)a1)[5] + 0x10;
  v29 = 0;
  v11 = 2;
  v28 = v24;
  v14 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v7,&v8);
  if ((!v14) || (*(unsigned char *)(v14 + 0x440) & 1)) {
    *a0 = 0xffffffffffffffff;
    return;
  }
  v10 = 0;
  do {
    v26 = *a2;
    *(unsigned __int128 *)v6 = a2[1];
    v38 = SUB161(v26,0xf);
    v37 = SUB167(v26,8);
    v9 = SUB168(v26,0);
    v42 = SUB161(*(unsigned __int128 *)v6,0xf);
    v41 = SUB167(*(unsigned __int128 *)v6,8);
    v40 = SUB161(*(unsigned __int128 *)v6,7);
    v39 = SUB167(*(unsigned __int128 *)v6,0);
    v43 = *(unsigned long *)a2[2];
    v54 = (char)(v24 >> 0x38);
    v53 = (undefined7)v24;
    v56 = 0;
    v55 = 0;
    v44 = 2;
    v15 = (long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v8,&v9);
    if ((!v15) || (*(unsigned char *)&v15[0x88] & 1)) break;
    v20 = v15[0xc];
    v25 = v15[1];
    if (v20 <= 1)
      v25 = v20;
    if (!v25) break;
    v17 = v15[0xd];
    if (v25 <= v17) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v25,0x1099310d8);
      (*(void *)SoftwareBreakpoint(1,0x105c5d614))(); // jump-as-call, return-dupe
      return;
    }
    v1 = (long *)*v15;
    if (v20 <= 1)
      v1 = v15;
    v23 = &v1[v17 * 0xc];
    v4 = *(char *)&v23[1];
    if (v4 == '\x02') {
      v9 = 0;
      v38 = 0;
      v37 = 1;
      v40 = 0;
      v39 = 0;
      v25 = CONCAT71(v27,v11);
      v18 = v7;
      if (v10 <= 0x10) {
        v25 = v10;
        v18 = (unsigned long ****)&v7;
      }
      if (!v25) goto label_105c5d4a8;
      v18 = &v18[v25 * 2 + -1];
      v24 = v25 * -0x10;
      goto label_105c5d484;
    }
    v21 = *v23;
    v9 = *(long *)((long)v23 + 9);
    v16 = *(unsigned long *)((long)v23 + 0x11);
    v37 = (undefined7)v16;
    v26 = *(char (*)[16])&v23[3];
    v41 = SUB167(v26,9);
    v40 = SUB161(v26,8);
    v39 = SUB167(v26,1);
    v38 = SUB161(v26,0);
    v12 = *(long *)v23[9];
    *(long *)v23[9] = v12 + 1;
    if (v12 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x105c5d614))();
      return;
    }
    v2 = (unsigned long ***)v23[9];
    v3 = (unsigned long ***)v23[10];
    v8 = v9;
    v46 = v38;
    v45 = (undefined6)((unsigned long)v16 >> 8);
    v44 = (char)v16;
    v51 = (undefined7)((unsigned long)v23[5] >> 8);
    v50 = (char)v23[5];
    v53 = (undefined7)((unsigned long)v23[6] >> 8);
    v52 = (char)v23[6];
    v16 = v23[7];
    v55 = (undefined7)((unsigned long)v16 >> 8);
    v54 = (char)v16;
    v57 = (undefined7)((unsigned long)v23[8] >> 8);
    v56 = (char)v23[8];
    v5[7] = v52;
    memcpy(&v5,&v51,7);
    memcpy(&v5[8],&v53,7);
    memcpy(&v6[9],&v57,7);
    v6._0_9_ = *(void *)&v23[7];
    v36._0_15_ = SUB1615(*(unsigned __int128 *)v6,1);
    v34 = v50;
    v33._0_15_ = SUB1615(v26,1);
    v35 = v54;
    v30 = v9;
    v32 = v38;
    v31 = v37;
    *(unsigned long *)*a2 = v21;
    ((char *)*a2)[8] = v4;
    *(long *)((long)*a2 + 9) = v9;
    *(unsigned long *)&a2[1][1] = CONCAT17(v38,v37);
    *(char (*)[16])&a2[1][8] = v26;
    v18 = v7;
    if (v10 <= 0x10)
      v18 = (unsigned long ****)&v7;
    v12 = 8;
    v25 = v10;
    v22 = (unsigned long *)&v11;
    if (v10 <= 0x10) {
      v12 = 0x100;
      v25 = 0x10;
      v22 = &v10;
    }
    v20 = *(unsigned long *)((long)&v7 + v12);
    v47 = v39;
    v48 = v40;
    v49 = v41;
    if (v20 == v25) {
      __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCshxvaOLs88l5_5alloc4sync3ArceEj10_E21reserve_one_uncheckedCs3D23YHuNlAj_7deltadb(&v7);
      v20 = CONCAT71(v27,v11);
      v22 = (unsigned long *)&v11;
      v18 = v7;
    }
    v18[v20 * 2] = v2;
    (&v18[v20 * 2])[1] = v3;
    *v22 = *v22 + 1;
  } while ((v10 <= 0x10) || (CONCAT71(v27,v11) < 0x400));
  *a0 = 0xffffffffffffffff;
label_105c5d3c4:
  v25 = v10;
  if (v10 < 0x11) {
    if (!v10)
      return;
    v18 = (unsigned long ****)&v7;
    do {
      v13 = **v18;
      **v18 = (unsigned long **)((long)v13 + -1);
      LORelease();
      if (v13 == (unsigned long **)0x1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v18);
      }
      v18 = &v18[2];
      v25 -= 1;
    } while (v25);
    return;
  }
  v24 = CONCAT71(v27,v11);
  if (v24) {
    v18 = v7;
    do {
      v13 = **v18;
      **v18 = (unsigned long **)((long)v13 + -1);
      LORelease();
      if (v13 == (unsigned long **)0x1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v18);
      }
      v18 = &v18[2];
      v24 -= 1;
    } while (v24);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v25 << 4,8); // return-dupe
  return;
  while( true ) {
    v18 = &v18[-2];
    v24 += 0x10;
    if (!v24) break;
label_105c5d484:
    v8 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&v9,&v18[-1][2],*v18);
    if (v8) {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v8);
      *a0 = 0xffffffffffffffff;
      if (v9)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v38,v37),v9,1);
      goto label_105c5d3c4;
    }
  }
label_105c5d4a8:
  v4 = *(unsigned char *)(v14 + 0x70) - 2;
  if (*(unsigned char *)(v14 + 0x70) <= 1)
    v4 = '\x01';
  v44 = (char)v37;
  v45 = (undefined6)((undefined7)v37 >> 8);
  if (v4) { // branch-flip
    if (v4 != '\x01') { // branch-flip
      v46 = v38;
      v8 = v9;
      v48 = v40;
      v47 = v39;
      v26 = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(&v8);
      v16 = SUB168(v26,8);
      v21 = SUB168(v26,0);
      v19 = 2;
    }
    else {
      v46 = v38;
      v8 = v9;
      v48 = v40;
      v47 = v39;
      v26 = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(&v8);
      v16 = SUB168(v26,8);
      v21 = SUB168(v26,0);
      v19 = 0;
    }
  }
  else {
    v46 = v38;
    v8 = v9;
    v48 = v40;
    v47 = v39;
    v26 = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(&v8);
    v16 = SUB168(v26,8);
    v21 = SUB168(v26,0);
    v19 = 1;
  }
  v25 = v10;
  *a0 = v19;
  a0[1] = v21;
  a0[2] = v16;
  if (v10 < 0x11) {
    if (!v10)
      return;
    v18 = (unsigned long ****)&v7;
    do {
      v13 = **v18;
      **v18 = (unsigned long **)((long)v13 + -1);
      LORelease();
      if (v13 == (unsigned long **)0x1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v18);
      }
      v18 = &v18[2];
      v25 -= 1;
    } while (v25);
    return;
  }
  v24 = CONCAT71(v27,v11);
  if (v24) {
    v18 = v7;
    do {
      v13 = **v18;
      **v18 = (unsigned long **)((long)v13 + -1);
      LORelease();
      if (v13 == (unsigned long **)0x1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v18);
      }
      v18 = &v18[2];
      v24 -= 1;
    } while (v24);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v25 << 4,8);
  return;
}

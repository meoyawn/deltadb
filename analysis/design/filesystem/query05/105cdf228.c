// Generated c pseudocode; not original source.
// Address: 0x105cdf228; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvNtCs3D23YHuNlAj_7deltadb8worktree28ensure_no_case_fold_conflict(unsigned long a0,unsigned long a1,unsigned long a2,void *a3)
{
  void *v1; // stack - 0x120 | stack - 0x1b0 | x19 | x22 | x8
  unsigned short v2; // stack - 0x158
  void *v3; // stack - 0x110
  undefined8 v4; // stack - 0x160 | stack - 0x80 | x25
  undefined6 v5; // stack - 0x78
  unsigned short v6; // stack - 0x72
  unsigned short *v7; // stack - 0x128 | stack - 0x1b8 | x23
  void *v8; // stack - 0x120 | stack - 0x1b0 | x22
  long v9; // stack - 0xa0 | x1
  long v10; // stack - 0x198 | x1
  unsigned short *v11; // stack - 0x128 | stack - 0x1b8 | x23 | x9
  unsigned short v12; // stack - 0x158
  char v13 [16]; // stack - 0x160 | stack - 0x168 | x1 | x23 | x25 | x8
  char v14 [24]; // stack - 0x140
  long v15; // stack - 0x170 | x8
  long v16; // stack - 0xa0 | tmp_ldxn | x0 | x1 | x26 | x8
  void *v17; // stack - 0x1a0 | x0 | x22
  void *v18; // x0 | x1 | x25
  unsigned long v19; // stack - 0x98 | x2 | x25 | x27
  long *v20; // stack - 0x118 | x8 | x9
  unsigned long v21; // x1 | x19 | x24 | x8
  undefined8 v22; // stack - 0x168 | x0 | x1 | x20 | x23
  void *v23; // stack - 0x120 | stack - 0x1b0 | x19 | x21 | x22 | x8
  void *v24; // x27
  unsigned __int128 v25; // stack - 0x168 | x1:x0
  void *v26; // stack - 0x190
  unsigned long v27; // stack - 0x188 | x8
  char v28 [16]; // q0 | stack - 0x168 | stack - 0x180
  undefined6 v29; // stack - 0x156
  unsigned short v30; // stack - 0x150
  undefined6 v31; // stack - 0x14e
  unsigned short v32; // stack - 0x148 | w8
  undefined6 v33; // stack - 0x146
  void *v34; // stack - 0x120 | stack - 0x1b0 | x22
  unsigned long v35; // stack - 0x112 | stack - 0x118 | x8
  void *v36; // stack - 0x110
  char v37; // stack - 0x108
  unsigned int v38; // stack - 0x104
  char v39; // stack - 0x100
  unsigned int v40; // stack - 0xfc
  char v41; // stack - 0xf8
  unsigned int v42; // stack - 0xf4
  unsigned long v43; // stack - 0x98 | stack - 0xf0 | x25 | x27
  long v44; // stack - 0xe8 | x8
  unsigned long v45; // stack - 0xe0
  unsigned long v46; // stack - 0xd8
  char v47; // stack - 0xd0
  unsigned int v48; // stack - 0xc8
  unsigned short v49; // stack - 0xc4
  char v50 [16]; // q0 | stack - 0xc2
  unsigned short v51; // stack - 0xb2
  unsigned int v52; // stack - 0xa8
  char v53; // stack - 0xa4
  unsigned long v54; // stack - 0x160 | stack - 0x98 | x25 | x27
  long v55; // stack - 0x90 | x8
  unsigned short v56; // stack - 0x82
  unsigned long v57; // stack - 0x80
  undefined6 v58; // stack - 0x78
  unsigned short v59; // stack - 0x72 | w8
  
  v25 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(a1,a2);
  v21 = SUB168(v25,8);
  v17 = SUB168(v25,0);
  if (v17) { // branch-flip
    v25 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a1,a2);
    v16 = SUB168(v25,0);
    v22 = 0; // branch-flip
    if (v16)
      v22 = SUB168(v25,8);
    else {
      v16 = 1;
    }
    __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(&v9,v17,v21);
    v19 = v54;
    v44 = v54 + v55;
    v32 = 0;
    v31 = 0;
    v30 = 0;
    v29 = 0;
    v35 = (long *)((unsigned long)((unsigned short *)&v35)[3] << 0x30);
    v36 = (void *)(((unsigned long)v36 >> 8 & 0xffffff) << 8);
    v37 = 0;
    v38 = 0;
    v39 = 0;
    v40 = 0;
    v41 = 0;
    v42 = 0;
    v43 = v54;
    v11 = NULL;
    v48 = 0;
    v49 = 0;
    v45 = 0;
    v46 = 0;
    v47 = 0;
    *(unsigned __int128 *)v50 = ZEXT216(v12);
    v51 = 0;
    v52 = 0xffffffff;
    v53 = 0;
    __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtCshRqPpPxSssl_21unicode_normalization9recompose14RecompositionsNtNtNtBU_3str4iter5CharsEECs3D23YHuNlAj_7deltadb(&v10,&v11);
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v9,1);
    __RNvMsa_NtCs3D23YHuNlAj_7deltadb8worktreeINtNtB7_7history16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBF_12WorktreeFileE13child_entries(&v11,a0,v16,v22);
    v8 = v34;
    v7 = v11;
    v24 = &v34[(long)v35 * 0x18];
    v1 = v34; // branch-flip
    if (v35) {
      do {
        v23 = &v1[0x18];
        *(unsigned __int128 *)v28 = *(char (*)[16])&v1[8];
        if (*(long *)v1 == -1) {
          v22 = 0;
          goto label_105cdf54c;
        }
        *(unsigned long *)v13 = SUB168(*(unsigned __int128 *)v28,0);
        *(unsigned long *)&v13[8] = SUB168(*(unsigned __int128 *)v28,8);
        v15 = *(long *)v1;
        v25 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(*(unsigned long *)v13 + 0x10,*(unsigned long *)&v13[8]);
        v18 = SUB168(v25,0);
        if ((v18) && ((SUB168(v25,8) != v21 || (memcmp(v18,v17,v21))))) {
          __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(&v9,v18,SUB168(v25,8));
          v19 = v54;
          v44 = v54 + v55;
          v59 = 0;
          v58 = 0;
          v57 = 0;
          v20 = (long *)((unsigned long)v35 & 0xffff000000000000);
          v36 = (void *)(((unsigned long)v36 >> 8 & 0xffffff) << 8);
          v37 = 0;
          v38 = 0;
          v39 = 0;
          v40 = 0;
          v41 = 0;
          v42 = 0;
          v43 = v54;
          v11 = NULL;
          v48 = 0;
          v49 = 0;
          v45 = 0;
          v46 = 0;
          v47 = 0;
          *(unsigned __int128 *)v50 = ZEXT216(v56);
          v51 = 0;
          v52 = 0xffffffff;
          v53 = 0;
          __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtCshRqPpPxSssl_21unicode_normalization9recompose14RecompositionsNtNtNtBU_3str4iter5CharsEECs3D23YHuNlAj_7deltadb(&v12,&v11);
          if (v9)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v9,1);
          v19 = CONCAT62(v33,v32);
          if (v19 == v27) {
            v18 = (void *)CONCAT62(v31,v30);
            if (!memcmp(v18,v26,v19)) {
              if (CONCAT62(v29,v12))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,CONCAT62(v29,v12),1);
              v22 = *(unsigned long *)v13;
              v4 = *(unsigned long *)&v13[8];
              if (((a3) && (v19 = ((unsigned long *)a3)[2], v19 == *(unsigned long *)&v13[8])) && (v16 = ((long *)a3)[1], v18 = (void *)(*(unsigned long *)v13 + 0x10), !memcmp((void *)(v16 + 0x10),v18,v19))) goto label_105cdf4fc;
              v29 = (undefined6)((unsigned long)a1 >> 0x10);
              v12 = a1;
              v31 = (undefined6)((unsigned long)a2 >> 0x10);
              v30 = (unsigned short)a2;
              v16 = v22 + 0x10;
              v54 = v4;
              v11 = &v12;
              v34 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
              v20 = &v9;
              v36 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x109435088,&v11);
              v22 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v14);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb9file_tree9EntryPathEBF_(&v15);
              goto label_105cdf54c;
            }
          }
          if (CONCAT62(v29,v12))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v31,v30),CONCAT62(v29,v12),1);
        }
label_105cdf4fc:
        v16 = *(long *)*(unsigned long *)v13;
        *(long *)*(unsigned long *)v13 = v16 + -1;
        LORelease();
        if (v16 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v13);
        }
        v1 = v23;
      } while (v23 != v24);
      v22 = 0;
    }
    else {
      v22 = 0;
label_105cdf54c:
      v21 = (long)v24 - (long)v23;
      if (v21) {
        v21 /= 0x18;
        v23 = &v23[8];
        do {
          v16 = **(long **)v23;
          **(long **)v23 = v16 + -1;
          LORelease();
          if (v16 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v23);
          }
          v23 = &v23[0x18];
          v21 -= 1;
        } while (v21);
      }
    }
    if (v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,(long)v7 * 0x18,8);
    if (v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v10,1);
  }
  else {
    v22 = 0;
  }
  return v22;
}

// Generated c pseudocode; not original source.
// Address: 0x106116e70; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline12record_delta(void *a0,char (*a1)[16],void *a2)
{
  unsigned long *v1; // x8
  long v2; // x26
  long *v3; // x22 | x8
  unsigned char *v4; // x2 | x22
  unsigned long v5; // x2
  unsigned long v6; // stack - 0x100 | x9
  char v7; // w9
  unsigned long v8; // stack - 0x198 | stack - 0xf0 | x10 | x26 | x27 | x8
  unsigned char *v9; // x22
  char v10 [16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x90 | stack - 0xd8 | stack - 0xe0
  char v11 [16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x110 | stack - 0x80 | stack - 0xd8 | stack - 0xe0
  unsigned char v12; // stack - 0x108 | w20
  unsigned long *v13; // d0 | stack - 0x108 | stack - 0x110 | stack - 0x160 | stack - 0x180 | stack - 0x1a8 | stack - 0xf8 | x0 | x1 | x11 | x13 | x19 | x20 | x24 | x25 | x28 | x8
  char v14 [16]; // d0 | q0 | ram 0x1099441e0 | stack - 0x140 | x0
  unsigned long v15; // stack - 0x107 | stack - 0x108 | w10 | w20 | w8
  void *v16; // stack - 0x90 | x10 | x23
  unsigned long v17; // d0 | stack - 0x168 | stack - 0x198 | stack - 0x1b0 | stack - 0xf0 | x10 | x11 | x12 | x20 | x26 | x27 | x8
  unsigned long *v18; // stack - 0x180 | stack - 0x1a8 | stack - 0xf8 | x20 | x28 | x8
  char v19; // stack - 0x80
  char v20; // stack - 0x78
  unsigned long *v21; // d0 | d1 | stack - 0x110 | stack - 0x160 | x10 | x24
  int v22; // w0 | w8
  unsigned long *v23; // d0 | stack - 0x110 | stack - 0x160 | x0 | x19 | x24 | x25 | x8
  void *v24; // stack - 0x140 | x0 | x25
  unsigned long *v25; // stack - 0x110 | stack - 0x180 | stack - 0x1a8 | stack - 0xf8 | x0 | x10 | x13 | x19 | x20 | x28 | x8
  unsigned long v26; // x1
  unsigned int v27; // w11 | w14 | w8 | w9
  unsigned long *v28; // stack - 0x100 | stack - 0x1c0 | stack - 0xe8 | x19 | x8 | x9
  long v29; // stack - 0x178 | stack - 0x1b8 | stack - 0xf8 | x1 | x19 | x21 | x8 | x9
  unsigned long *v30; // x9
  long v31; // stack - 0x108 | x0 | x10 | x20 | x9
  unsigned long *v32; // x10
  unsigned long *v33; // x10
  unsigned long *v34; // stack - 0x100 | stack - 0x1c0 | stack - 0xe8 | x10 | x19 | x8 | x9
  unsigned int v35; // w11 | w14
  long v36; // stack - 0x78 | stack - 0x80 | x1 | x14 | x25 | x26 | x8
  unsigned long v37; // stack - 0x168 | stack - 0x1b0 | x1 | x11 | x14 | x15 | x19 | x20 | x8
  unsigned long v38; // stack - 0x168 | stack - 0x1b0 | x11 | x20 | x8
  long *v39; // x22
  void *v40; // stack - 0x190 | stack - 0x90 | x22 | x23 | x9
  unsigned long v41; // stack - 0x198 | stack - 0xf0 | x10 | x2 | x24 | x26 | x27 | x8
  char (*v42)[16]; // stack - 0x1c8 | stack - 0xf8 | x1 | x20 | x22 | x26
  void *v43; // stack - 0x1a0 | x0 | x27
  void *v44; // stack - 0x1d0 | x2 | x28
  unsigned long *v45; // stack - 0x180 | stack - 0x1a8 | stack - 0xf8 | x20 | x28 | x8
  unsigned long v46; // d0 | stack - 0x108 | stack - 0x120 | x10 | x19 | x21 | x8 | x9
  long v47; // stack - 0x178 | stack - 0x1b8 | x20 | x21 | x9
  unsigned long v48; // stack - 0x168 | stack - 0x1b0 | x11 | x20 | x8
  unsigned long *v49; // stack - 0x180 | stack - 0x1a8 | stack - 0xf8 | x19 | x20 | x28 | x8
  long v50; // q0 | stack - 0x138 | stack - 0x178 | stack - 0x1b8 | x21 | x9
  unsigned long v51; // d1 | stack - 0x130 | stack - 0x170
  unsigned long v52; // q1 | stack - 0x128 | stack - 0x168 | stack - 0x1b0 | x11 | x20 | x8
  char *v53; // q0 | q1 | stack - 0x108 | stack - 0x158 | x11
  unsigned long v54; // d1 | d2 | stack - 0x100 | stack - 0x150
  unsigned long v55; // q1 | q2 | stack - 0x148 | stack - 0xf8
  char v56 [16]; // d1 | q1 | ram 0x1099441f0 | stack - 0x130 | stack - 0x148 | stack - 0x150
  unsigned long v57; // stack - 0x120 | x10 | x19 | x8 | x9
  char v58; // stack - 0x100
  unsigned int v59; // stack - 0xff
  unsigned int v60; // stack - 0xfb
  int v61; // stack - 0xf7 | w14
  undefined3 v62; // stack - 0xf3
  unsigned long *v63; // q0 | stack - 0x100 | stack - 0x1c0 | stack - 0xe8 | x19 | x8 | x9
  long v64; // d1 | stack - 0xe0 | x11
  unsigned long v65; // q1 | stack - 0x168 | stack - 0x1b0 | stack - 0xd8 | x11 | x20 | x8
  long v66; // d0 | stack - 0xd0
  long v67; // q0 | stack - 0xc8
  long v68; // d0 | d1 | stack - 0xc0
  long v69; // q0 | q1 | stack - 0xb8
  long v70; // d0 | stack - 0xb0
  long v71; // q0 | stack - 0xa8
  long v72; // d0 | d1 | stack - 0xa0
  long v73; // q0 | q1 | stack - 0x98
  unsigned char v74; // stack - 0x88 | w8 | w9
  undefined7 v75; // stack - 0x87
  undefined7 v76; // stack - 0x7f
  int v77; // stack - 0x77 | w13
  undefined3 v78; // stack - 0x73
  
  v29 = *(long *)a1[1];
  if (v29) {
    v13 = ((unsigned long **)*a1)[1];
    v31 = v29 * 0x110;
    v27 = ((unsigned int *)a0)[0xa4];
    v25 = v13;
    do {
      v37 = *v25 ^ 0x8000000000000000;
      if (0 <= (long)*v25)
        v37 = 0x12;
      v35 = v27; // branch-flip
      if (v37) {
        if (v37 == 0xc) {
          v36 = 8;
label_106116ed4:
          v35 = *(unsigned int *)((long)v25 + v36);
          if (*(unsigned int *)((long)v25 + v36) <= v27)
            v35 = v27;
          goto label_106116ee0;
        }
        if (v37 == 0xd) {
          v36 = 0x78;
          goto label_106116ed4;
        }
      }
      else {
label_106116ee0:
        ((unsigned int *)a0)[0xa4] = v35;
        v27 = v35;
      }
      v25 = &v25[0x22];
      v31 -= 0x110;
    } while (v31);
    memcpy(&v14,&dat_1099441e0,0x10);
    memcpy(&v56,&dat_1099441f0,0x10);
    v15._1_7_ = (undefined7)((unsigned long)&v13[v29 * 0x22] >> 8);
    *(unsigned char *)&v15 = (unsigned char)&v13[v29 * 0x22];
    v59 = 0;
    v58 = 0;
    v62 = (undefined3)((unsigned long)a1 >> 0x28);
    v61 = (unsigned long)a1 >> 8;
    ((unsigned char *)&v60)[3] = (unsigned char)a1;
    v60 = (unsigned int)((unsigned char *)&v60)[3] << 0x18;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_10filter_map9FilterMapINtNtB8_9enumerate9EnumerateINtNtNtBc_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEENCNvMsi_B2l_NtB2l_17HistoryDeltaBatch20revised_worktree_ids0ENCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB4f_7HashSetNtB2l_10WorktreeIdINtNtBc_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtBa_6traits7collect6ExtendB4Y_E6extendBX_E0ENtNtB6q_8iterator8Iterator4folduNCINvNvB79_8for_each4callTB4Y_uENCINvXs1i_NtB4h_3mapINtB8l_7HashMapB4Y_uB5g_EIB6m_B84_E6extendBN_E0E0EB2n_(&v13,v14);
    v18 = (unsigned long *)*(unsigned long *)v14;
    v50 = *(unsigned long *)&v14[8];
    v51 = *(unsigned long *)v56;
    v52 = *(unsigned long *)&v56[8];
    *(unsigned __int128 *)v14 = *(char (*)[16])&a1[1][8];
    *(unsigned __int128 *)v56 = *(char (*)[16])&a1[2][8];
    __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch13causal_parent(&v13,a1);
    v25 = v13;
    v9 = (unsigned char *)CONCAT71(SUB87(v15,1),(unsigned char)v15);
    v4 = (unsigned char *)&v15;
    if (!(int)v13)
      v4 = v9;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe((long)a0 + 0x268,v14,v4);
    if ((v25) && ((unsigned long *)0x2 <= v63))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,(long)v63 << 5,8);
    v37 = v52;
    v29 = v50;
    v25 = v18;
    v49 = v18;
    v28 = &v18[1];
    v46 = *v18;
    v47 = v50;
    v21 = *(unsigned long **)&a1[1][8];
    v53 = *(char **)a1[2];
    v54 = *(unsigned long *)&a1[2][8];
    v55 = *(unsigned long *)a1[3];
    v48 = v52;
    if (v52) {
      v46 = CONCAT17(-(0 <= (long)v46),CONCAT16(-('\0' <= (char)(v46 >> 0x30)),CONCAT15(-('\0' <= (char)(v46 >> 0x28)),CONCAT14(-('\0' <= (char)(v46 >> 0x20)),CONCAT13(-('\0' <= (char)(v46 >> 0x18)),CONCAT12(-('\0' <= (char)(v46 >> 0x10)),CONCAT11(-('\0' <= (char)(v46 >> 8)),-('\0' <= (char)v46)))))))) & 0x8080808080808080;
      v34 = v28;
      v45 = v18;
      v38 = v52;
      do {
        while (!v46) {
          v23 = &v34[1];
          v46 = *v34;
          v45 = &v45[-0x20];
          v46 = CONCAT17(-(0 <= (long)v46),CONCAT16(-('\0' <= (char)(v46 >> 0x30)),CONCAT15(-('\0' <= (char)(v46 >> 0x28)),CONCAT14(-('\0' <= (char)(v46 >> 0x20)),CONCAT13(-('\0' <= (char)(v46 >> 0x18)),CONCAT12(-('\0' <= (char)(v46 >> 0x10)),CONCAT11(-('\0' <= (char)(v46 >> 8)),-('\0' <= (char)v46)))))))) & 0x8080808080808080;
          v34 = v23;
        }
        v8 = (v46 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v46 >> 7 & 0xff00ff00ff00ff) << 8;
        v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
        v8 = LZCOUNT(v8 >> 0x20 | v8 << 0x20) & 0x78;
        *(unsigned __int128 *)v10 = *(char (*)[16])((long)v45 + v8 * -4 + -0x20);
        *(unsigned __int128 *)v11 = *(char (*)[16])((long)v45 + v8 * -4 + -0x10);
        v75 = SUB167(*(unsigned __int128 *)v10,9);
        v74 = SUB161(*(unsigned __int128 *)v10,8);
        v16 = SUB168(*(unsigned __int128 *)v10,0);
        v78 = SUB163(*(unsigned __int128 *)v11,0xd);
        v77 = SUB164(*(unsigned __int128 *)v11,9);
        v20 = SUB161(*(unsigned __int128 *)v11,8);
        v76 = SUB167(*(unsigned __int128 *)v11,1);
        v19 = SUB161(*(unsigned __int128 *)v11,0);
        if (v74 == 2) break;
        v31 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1d_16WorktreeSnapshotNtNtB8_9allocator12ArcAllocatorNtB1d_12WorktreeFileEB2k_E7get_mutB1b_EB1f_((long)a0 + 0x260,&v16);
        if (v31) {
          v23 = v21;
          v13 = v21;
          v15._1_7_ = (undefined7)((unsigned long)v53 >> 8);
          *(unsigned char *)&v15 = (unsigned char)v53;
          v12 = v15;
          v60._0_3_ = (undefined3)((unsigned long)v54 >> 0x28);
          v59 = (unsigned int)((unsigned long)v54 >> 8);
          v58 = (char)v54;
          v62 = (undefined3)((unsigned long)v55 >> 0x28);
          v61 = (unsigned long)v55 >> 8;
          ((char *)&v60)[3] = (char)v55;
          v8 = *(unsigned long *)(v31 + 0x1c8);
          v40 = *(void **)(v31 + 0x1c0);
          if (*(unsigned long *)(v31 + 0x1e0) <= 1) {
            v8 = *(unsigned long *)(v31 + 0x1e0);
            v40 = (void *)(v31 + 0x1c0);
          }
          if (v8) {
            v36 = 0;
            if (v8 != 1) {
              v41 = v8;
              do {
                v2 = (v41 >> 1) + v36;
                v1 = (unsigned long *)((long)v40 + v2 * 0x20);
                v30 = (unsigned long *)*v1;
                v27 = v23 < v30;
                if (v30 < v23)
                  v27 = 0xffffffff;
                if (v30 == v23) {
                  v27 = (unsigned int)*(unsigned char *)&v1[1] - (unsigned int)v12;
                  if (!v27) {
                    v5 = 0x10;
                    if (!*(unsigned char *)&v1[1])
                      v5 = 0x14;
                    v22 = memcmp((void *)((long)v1 + 9),(void *)((long)&v15 + 1),v5);
                    v27 = 0 < v22;
                    if (v22 <= -1)
                      v27 = 0xffffffff;
                  }
                }
                if ((v27 & 0xff) != 1)
                  v36 = v2;
                v41 -= v41 >> 1;
              } while (2 <= v41);
            }
            v1 = (unsigned long *)((long)v40 + v36 * 0x20);
            if (((unsigned long *)*v1 == v23) && (*(unsigned char *)&v1[1] == (unsigned char)v15)) {
              v41 = 0x10;
              if (!*(unsigned char *)&v1[1])
                v41 = 0x14;
              if (!memcmp((void *)((long)v1 + 9),(void *)((long)&v15 + 1),v41)) goto label_106116fec;
            }
          }
          v41 = v8 << 5;
          if (2 <= v8) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v23 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v41,8);
            if (!v23) {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v41);
              goto label_1061178a4;
            }
            memcpy(v23,v40,v41);
            v13 = v23;
            v23 = &v15;
            v17 = v8;
          }
          else {
            memcpy(&v13,v40,v41);
            v23 = &v17;
          }
          *v23 = v8;
          *(unsigned long *)&v14[8] = (unsigned long)v53;
          *(unsigned long *)v14 = (unsigned long)v21;
          *(unsigned long *)&v56[8] = v55;
          *(unsigned long *)v56 = v54;
          __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe((void *)(v31 + 0x1c0),v14,&v13);
          if (2 <= v17)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v17 << 5,8);
        }
label_106116fec:
        v46 = v46 - 1 & v46;
        v38 -= 1;
      } while (v38);
    }
    if (((unsigned int *)a0)[0x128] < ((unsigned int *)a0)[0xa4])
      __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline31report_serialized_version_error(a0,((unsigned int *)a0)[0xa4],((unsigned int *)a0)[0x128]);
    v39 = (long *)&a1[3][8];
    v46 = *(unsigned long *)a1[4];
    v3 = (long *)*v39;
    if (*(unsigned long *)&a1[5][8] <= 1) {
      v46 = *(unsigned long *)&a1[5][8];
      v3 = v39;
    }
    v40 = (void *)(v46 << 5);
    if (v46 <= 1) {
      memcpy(v14,v3,(unsigned long)v40);
      v7 = ((char *)a0)[0x4a5];
      v34 = v32;
label_1061172d4:
      if (v7 == '\x02') {
        v31 = 2;
        if (a2) { // branch-flip
          v46 = *v25;
          if (v29) { // branch-flip
            v31 = v29 * 0x21 + 0x29;
            v34 = &v25[v29 * -4 + -4];
            v13 = (unsigned long *)0x8;
          }
          else {
            v13 = NULL;
          }
          v17 = CONCAT17(-(0 <= (long)v46),CONCAT16(-('\0' <= (char)(v46 >> 0x30)),CONCAT15(-('\0' <= (char)(v46 >> 0x28)),CONCAT14(-('\0' <= (char)(v46 >> 0x20)),CONCAT13(-('\0' <= (char)(v46 >> 0x18)),CONCAT12(-('\0' <= (char)(v46 >> 0x10)),CONCAT11(-('\0' <= (char)(v46 >> 8)),-('\0' <= (char)v46)))))))) & 0x8080808080808080;
          v15._1_7_ = (undefined7)((unsigned long)v31 >> 8);
          *(unsigned char *)&v15 = (unsigned char)v31;
          v64 = (long)v25 + v29 + 1;
          v60._0_3_ = (undefined3)((unsigned long)v34 >> 0x28);
          v59 = (unsigned int)((unsigned long)v34 >> 8);
          v58 = SUB81(v34,0);
          v62 = (undefined3)((unsigned long)v25 >> 0x28);
          v61 = (unsigned long)v25 >> 8;
          ((char *)&v60)[3] = SUB81(v25,0);
          v65 = v37;
          v63 = v28;
          __RINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB1F_4iter6traits7collect6ExtendTBP_uEE6extendINtNtNtB32_8adapters3map3MapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set8IntoIterBP_ENCINvXs8_NtB9_3setINtB5o_7HashSetBP_B1A_EIB2W_BP_E6extendINtB4i_7HashSetBP_B1A_EE0EEBT_(a2,&v13);
          __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEE6retainNCNvMsf_NtB1F_6clientNtB2G_8Timeline25emit_history_delta_change0EB1F_((long)a0 + 0x18,v14);
        }
        else {
          __RINvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB6_8Timeline21emit_worktree_changesINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB8_7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB8_(a0,&v18);
          __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEE6retainNCNvMsf_NtB1F_6clientNtB2G_8Timeline25emit_history_delta_change0EB1F_((long)a0 + 0x18,v14);
        }
        if (2 <= v57)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v14,v57 << 5,8);
        if (2 <= *(unsigned long *)&a1[5][8]) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v39,*(unsigned long *)&a1[5][8] << 5,8);
          v29 = *(long *)a1[1];
        }
        else {
          v29 = *(long *)a1[1];
        }
        if (v29) {
          v31 = ((long *)*a1)[1];
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v31);
            v31 += 0x110;
            v29 -= 1;
          } while (v29);
        }
        if (!*(long *)*a1)
          return;
        v29 = *(long *)*a1 * 0x110;
        v25 = ((unsigned long **)*a1)[1];
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v29,8); // return-dupe
        return;
      }
      if (!a2) {
        __RINvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB6_8Timeline21emit_worktree_changesINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB8_7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB8_(a0,&v18);
        v70 = ((long *)a0)[0x12];
        v71 = ((long *)a0)[0x13];
        v72 = ((long *)a0)[0x14];
        v73 = ((long *)a0)[0x15];
        v17 = *(unsigned long *)a1[2];
        v63 = *(unsigned long **)&a1[2][8];
        v64 = *(long *)a1[3];
        v65 = *(unsigned long *)&a1[3][8];
        v66 = *(long *)a1[4];
        v67 = *(long *)&a1[4][8];
        v68 = *(long *)a1[5];
        v69 = *(long *)&a1[5][8];
        *(unsigned __int128 *)v11 = *a1;
        *(unsigned __int128 *)v10 = a1[1];
        v15._1_7_ = SUB167(*(unsigned __int128 *)v11,9);
        *(unsigned char *)&v15 = SUB161(*(unsigned __int128 *)v11,8);
        v13 = SUB168(*(unsigned __int128 *)v11,0);
        v62 = SUB163(*(unsigned __int128 *)v10,0xd);
        v61 = SUB164(*(unsigned __int128 *)v10,9);
        v60 = SUB164(*(unsigned __int128 *)v10,5);
        v59 = SUB164(*(unsigned __int128 *)v10,1);
        v58 = SUB161(*(unsigned __int128 *)v10,0);
        v29 = ((long *)a0)[8];
        if (v29 == *(long *)((long)a0 + 0x30))
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1S_15HistorySnapshotNtNtB1U_7storage16StorageAllocatorNtB1S_19DurableWorktreeFileEEE8grow_oneB1U_((long *)((long)a0 + 0x30));
        v3 = (long *)(((long *)a0)[7] + v29 * 0x80);
        v3[8] = v66;
        v3[9] = v67;
        v3[10] = v68;
        v3[0xb] = v69;
        v3[0xc] = v70;
        v3[0xd] = v71;
        v3[0xe] = v72;
        v3[0xf] = v73;
        *v3 = (long)v13;
        v3[1] = CONCAT71(SUB87(v15,1),(unsigned char)v15);
        v3[2] = CONCAT35((undefined3)v60,CONCAT41(v59,v58));
        v3[3] = CONCAT35(v62,CONCAT41(v61,((char *)&v60)[3]));
        v3[4] = v17;
        v3[5] = (long)v63;
        *(unsigned long *)&v10[8] = v65;
        *(unsigned long *)v10 = v64;
        *(char (*)[16])&v3[6] = *(unsigned __int128 *)v10;
        ((long *)a0)[8] = v29 + 1;
        __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEE6retainNCNvMsf_NtB1F_6clientNtB2G_8Timeline25emit_history_delta_change0EB1F_((long)a0 + 0x18,v14);
        if (v57 <= 1)
          return;
        v29 = v57 << 5;
        v25 = (unsigned long *)*(unsigned long *)v14;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v29,8);
        return;
      }
      v29 = (long)v25 + v29 + 1;
      v46 = *v25;
      v46 = CONCAT17(-(0 <= (long)v46),CONCAT16(-('\0' <= (char)(v46 >> 0x30)),CONCAT15(-('\0' <= (char)(v46 >> 0x28)),CONCAT14(-('\0' <= (char)(v46 >> 0x20)),CONCAT13(-('\0' <= (char)(v46 >> 0x18)),CONCAT12(-('\0' <= (char)(v46 >> 0x10)),CONCAT11(-('\0' <= (char)(v46 >> 8)),-('\0' <= (char)v46)))))))) & 0x8080808080808080;
      v13 = v25;
      v15._1_7_ = (undefined7)(v46 >> 8);
      *(unsigned char *)&v15 = (unsigned char)v46;
      v60._0_3_ = (undefined3)((unsigned long)v28 >> 0x28);
      v59 = (unsigned int)((unsigned long)v28 >> 8);
      v58 = SUB81(v28,0);
      v62 = (undefined3)((unsigned long)v29 >> 0x28);
      v61 = (unsigned long)v29 >> 8;
      ((char *)&v60)[3] = (char)v29;
      v17 = v37;
      v46 = 0;
      if (((long *)a2)[3])
        v46 = v37 >> 1;
      v37 -= v46;
      v42 = a1;
      v43 = a0;
      v44 = a2;
      if (((unsigned long *)a2)[2] < v37) goto label_106117884;
      goto label_106117320;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v24 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,8);
    if (v24) {
      memcpy(v24,v3,(unsigned long)v40);
      *(unsigned long *)v14 = (unsigned long)v24;
      v7 = ((char *)a0)[0x4a5];
      v57 = v46;
      v34 = v33;
      goto label_1061172d4;
    }
label_1061178bc:
    v25 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v40);
label_1061178c8:
    if (!v13) goto label_1061178e0;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(SUB87(v15,1),(unsigned char)v15),v13,1);
    goto label_1061178e0;
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("history deltas must contain at least one payloadhistory delta serialization failedcoalescible unsaved delta existsbuffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x61,0x109946850);
  v37 = v26;
label_106117884:
  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v44,v37,(long)v44 + 0x20,1);
label_106117320:
  __RINvXsU_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_4KeysNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB1B_8adapters6copied9copy_foldBL_uNCINvNtB2D_3map8map_foldBL_TBL_uEuNCINvXs8_NtB8_3setINtB3U_7HashSetBL_INtNtB1D_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB1z_7collect6ExtendBL_E6extendINtB2B_6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterBL_EEE0NCINvNvB1v_8for_each4callB3E_NCINvXs1i_B6_INtB6_7HashMapBL_uB4l_EIB5s_B3E_E6extendINtB3i_3MapB60_B3L_EE0E0E0E0EBP_(&v13,v44);
  v13 = NULL;
  memset((char *)&v15 + 1,0,7);
  *(unsigned char *)&v15 = 1;
  v60 &= 0xff000000;
  v59 = 0;
  v58 = 0;
  v25 = (unsigned long *)__RINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB7_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v42,&v13);
  if (v25) goto label_1061178c8;
  v25 = (unsigned long *)CONCAT71(SUB87(v15,1),(unsigned char)v15);
  if (v13 == (unsigned long *)0xffffffffffffffff) goto label_1061178e0;
  v37 = CONCAT35((undefined3)v60,CONCAT41(v59,v58));
  if (v13)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v13,1);
  if ((((!v48) && (((unsigned long *)v44)[4] < ((unsigned long *)v43)[8])) && (v29 = ((long *)v43)[7] + ((unsigned long *)v43)[8] * 0x80, *(long *)(v29 + -0x20) == ((long *)v43)[0x12])) && (*(char *)(v29 + -0x18) == ((char *)v43)[0x98])) {
    if (*(char *)(v29 + -0x18)) { // branch-flip
      if (*(long *)(v29 + -0xf) == *(long *)((long)v43 + 0xa1) && *(long *)(v29 + -0x17) == *(long *)((long)v43 + 0x99)) {
label_106117590:
        v36 = v29 + -0x80;
        v40 = *(void **)(v29 + -0x78);
        v31 = *(long *)(v29 + -0x70) * 0x110;
        v75 = (undefined7)((unsigned long)(void *)((long)v40 + v31) >> 8);
        v74 = (unsigned char)(void *)((long)v40 + v31);
        v53 = &v19;
        v21 = (unsigned long *)&v20;
        v76 = 0;
        v19 = 0;
        v78 = (undefined3)((unsigned long)v36 >> 0x28);
        v77 = (unsigned long)v36 >> 8;
        v20 = (char)v36;
        v16 = v40;
        if (*(long *)(v29 + -0x70)) {
          v36 = 0;
          do {
            __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtBW_17HistoryDeltaBatch20revised_worktree_ids0INtB7_5FnMutTTjRNtBW_12HistoryDeltaEEE8call_mutBY_(&v13,&v21,v36,v40);
            v36 = CONCAT71(v76,v19) + 1;
            v76 = (undefined7)((unsigned long)v36 >> 8);
            v19 = (char)v36;
            if ((unsigned char)v15 != 2) goto label_10611776c;
            v40 = &((char *)v40)[0x110];
            v31 -= 0x110;
          } while (v31);
        }
        __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch16first_payload_id(&v16,v42);
        v31 = *(long *)(v29 + -0x68);
        if (v31 == -1) {
label_1061178a4:
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("delta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x20,0x10994bde0);
          goto label_1061178bc;
        }
        v15._1_7_ = (undefined7)((unsigned long)*(unsigned long *)(v29 + -0x60) >> 8);
        *(unsigned char *)&v15 = (unsigned char)*(unsigned long *)(v29 + -0x60);
        v59 = (unsigned int)((unsigned long)*(unsigned long *)(v29 + -0x58) >> 8);
        v58 = (char)*(unsigned long *)(v29 + -0x58);
        v61 = (unsigned long)*(unsigned long *)(v29 + -0x53) >> 0x20;
        v60 = (unsigned int)*(unsigned long *)(v29 + -0x53);
        if ((v16 == (void *)(v31 + 1)) && (v74 == (unsigned char)v15)) {
          if (v74 & 1) { // branch-flip
            if (CONCAT17(v20,v76) == CONCAT44(v60,v59) && CONCAT17(v19,v75) == CONCAT17(v58,SUB87(v15,1))) {
label_10611769c:
              v13 = *(unsigned long **)(long *)(v29 + -0x68);
              v15._1_7_ = (undefined7)((unsigned long)*(unsigned long *)(v29 + -0x60) >> 8);
              *(unsigned char *)&v15 = (unsigned char)*(unsigned long *)(v29 + -0x60);
              *(unsigned __int128 *)v11 = *(char (*)[16])(v29 + -0x58);
              v62 = SUB163(*(unsigned __int128 *)v11,0xd);
              v61 = SUB164(*(unsigned __int128 *)v11,9);
              v60 = SUB164(*(unsigned __int128 *)v11,5);
              v59 = SUB164(*(unsigned __int128 *)v11,1);
              v58 = SUB161(*(unsigned __int128 *)v11,0);
              v17 = 1;
              v22 = __RNvXsB_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqBM_(v39,&v13);
              v38 = ((unsigned long *)v44)[5];
              v46 = v38 + v37;
              if (CARRY8(v38,v37))
                v46 = 0xffffffffffffffff;
              if ((v22) && (v46 <= 0x40000)) {
                if (!((long *)v43)[8]) {
                  while( true ) {
                    v25 = (unsigned long *)__RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("coalescible unsaved delta existsbuffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x20,0x109946880);
label_1061178e0:
                    v13 = v25;
                    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("history delta serialization failedcoalescible unsaved delta existsbuffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x22,&v13,0x109945f08,0x109946868);
                  }
                }
                v29 = ((long *)v43)[7] + ((long *)v43)[8] * 0x80;
                *(unsigned __int128 *)v11 = *(char (*)[16])&v42[1][8];
                *(char (*)[16])(v29 + -0x58) = *(char (*)[16])&v42[2][8];
                *(char (*)[16])(v29 + -0x68) = *(unsigned __int128 *)v11;
                v6 = *(unsigned long *)*v42;
                v13 = ((unsigned long **)*v42)[1];
                v25 = &v13[*(long *)v42[1] * 0x22];
                v15._1_7_ = (undefined7)((unsigned long)v13 >> 8);
                *(unsigned char *)&v15 = (unsigned char)v13;
                v60._0_3_ = (undefined3)((unsigned long)v6 >> 0x28);
                v59 = (unsigned int)((unsigned long)v6 >> 8);
                v58 = (char)v6;
                v62 = (undefined3)((unsigned long)v25 >> 0x28);
                v61 = (unsigned long)v25 >> 8;
                ((char *)&v60)[3] = SUB81(v25,0);
                __RNvXs0_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB7_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEINtB5_10SpecExtendBU_INtNtB7_9into_iter8IntoIterBU_EE11spec_extendBY_(v29 + -0x80,&v13);
                ((long *)v44)[5] = v38 + v37;
                __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEE6retainNCNvMsf_NtB1F_6clientNtB2G_8Timeline25emit_history_delta_change0EB1F_((long)v43 + 0x18,v14);
                if (2 <= v57)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v14,v57 << 5,8);
                __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v18);
                if (*(unsigned long *)&v42[5][8] <= 1)
                  return;
                v29 = *(unsigned long *)&v42[5][8] << 5;
                v25 = (unsigned long *)*v39;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v29,8);
                return;
              }
            }
          }
          else if ((CONCAT17(v19,v75) == CONCAT17(v58,SUB87(v15,1)) && CONCAT17(v20,v76) == CONCAT44(v60,v59)) && v77 == v61) goto label_10611769c;
        }
      }
    }
    else if ((*(long *)(v29 + -0x17) == *(long *)((long)v43 + 0x99) && *(long *)(v29 + -0xf) == *(long *)((long)v43 + 0xa1)) && *(int *)(v29 + -7) == *(int *)((long)v43 + 0xa9)) goto label_106117590;
  }
label_10611776c:
  ((unsigned long *)v44)[5] = v37;
  v70 = ((long *)v43)[0x12];
  v71 = ((long *)v43)[0x13];
  v72 = ((long *)v43)[0x14];
  v73 = ((long *)v43)[0x15];
  v17 = *(unsigned long *)v42[2];
  v63 = *(unsigned long **)&v42[2][8];
  v64 = *(long *)v42[3];
  v65 = *(unsigned long *)&v42[3][8];
  v66 = *(long *)v42[4];
  v67 = *(long *)&v42[4][8];
  v68 = *(long *)v42[5];
  v69 = *(long *)&v42[5][8];
  *(unsigned __int128 *)v11 = *v42;
  *(unsigned __int128 *)v10 = v42[1];
  v15._1_7_ = SUB167(*(unsigned __int128 *)v11,9);
  *(unsigned char *)&v15 = SUB161(*(unsigned __int128 *)v11,8);
  v13 = SUB168(*(unsigned __int128 *)v11,0);
  v62 = SUB163(*(unsigned __int128 *)v10,0xd);
  v61 = SUB164(*(unsigned __int128 *)v10,9);
  v60 = SUB164(*(unsigned __int128 *)v10,5);
  v59 = SUB164(*(unsigned __int128 *)v10,1);
  v58 = SUB161(*(unsigned __int128 *)v10,0);
  v29 = ((long *)v43)[8];
  if (v29 == *(long *)((long)v43 + 0x30))
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1S_15HistorySnapshotNtNtB1U_7storage16StorageAllocatorNtB1S_19DurableWorktreeFileEEE8grow_oneB1U_((long *)((long)v43 + 0x30));
  v3 = (long *)(((long *)v43)[7] + v29 * 0x80);
  v3[8] = v66;
  v3[9] = v67;
  v3[10] = v68;
  v3[0xb] = v69;
  v3[0xc] = v70;
  v3[0xd] = v71;
  v3[0xe] = v72;
  v3[0xf] = v73;
  *v3 = (long)v13;
  v3[1] = CONCAT71(SUB87(v15,1),(unsigned char)v15);
  v3[2] = CONCAT35((undefined3)v60,CONCAT41(v59,v58));
  v3[3] = CONCAT35(v62,CONCAT41(v61,((char *)&v60)[3]));
  v3[4] = v17;
  v3[5] = (long)v63;
  *(unsigned long *)&v11[8] = v65;
  *(unsigned long *)v11 = v64;
  *(char (*)[16])&v3[6] = *(unsigned __int128 *)v11;
  ((long *)v43)[8] = v29 + 1;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEE6retainNCNvMsf_NtB1F_6clientNtB2G_8Timeline25emit_history_delta_change0EB1F_((long)v43 + 0x18,v14);
  if (2 <= v57)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v14,v57 << 5,8);
  if (!v47)
    return;
  v29 = v47 * 0x21 + 0x29;
  if (!v29)
    return;
  v25 = &v49[v47 * -4 + -4];
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v29,8);
  return;
}

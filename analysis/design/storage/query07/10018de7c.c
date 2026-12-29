// Generated c pseudocode; not original source.
// Address: 0x10018de7c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction13reclaim_spaceNCNCNvNtCsf6Ugp14WWaS_9delta_app9workspace31drain_history_reclamation_queue00ECs8hsSsqM5tuH_9delta_app(char *a0,long *a1,unsigned long a2,unsigned long a3) // return-dupe x3
{
  unsigned int *v1; // x13 | x14
  unsigned long *v2; // x9
  unsigned int v3; // w27 | w8
  long v4; // x8
  unsigned int v5; // w27
  unsigned long v6; // x20 | x24 | x8
  unsigned char *v7; // tmp
  char v8 [16]; // d0 | q0 | stack - 0x108 | stack - 0x10b | stack - 0x1c0 | stack - 0xcb | stack - 0xd0 | x1:x0
  int v9; // stack - 0xd0
  char v10 [16]; // q0 | stack - 0x150 | stack - 0x178 | stack - 0xab | stack - 0xb0 | x1
  char v11 [16]; // q1 | stack - 0x140 | stack - 0x168 | stack - 0x9b | stack - 0xa0 | stack - 0xa3 | stack - 0xa8 | x1 | x2
  char v12 [5]; // stack - 0xc8
  char v13 [5]; // stack - 0xc8
  undefined3 v14; // stack - 0xc3
  undefined3 v15; // stack - 0xc3
  int v16; // stack - 0x118 | stack - 0xd0 | w8 | w9
  int v17; // stack - 0x118 | stack - 0xd0 | w8 | w9
  unsigned long v18; // stack - 0x1a8 | x19 | x8
  long *v19; // stack - 0x120 | x0 | x8
  long v20; // stack - 0x190 | x10 | x23
  long v21; // stack - 0x188 | x1 | x8
  bool v22; // tmpzr | w19 | w22 | zr
  unsigned int *v23; // stack - 0x1a0 | stack - 0x1c8 | x0 | x24 | x8 | x9
  int v24; // w8
  unsigned long v25; // x8
  unsigned long v26; // stack - 0x198 | x11 | x20 | x21 | x9
  unsigned int *v27; // x0 | x23 | x9
  unsigned long v28; // stack - 0x100 | x0 | x19 | x8 | x9
  char v29; // w10 | w21
  unsigned int *v30; // x10 | x11
  unsigned long v31; // d0 | d1 | d8 | ram 0x106fee010 | stack - 0x1c0 | x0 | x11 | x20
  unsigned long v32; // stack - 0x1d0 | x10 | x11 | x19 | x20 | x8
  unsigned int *v33; // x11
  unsigned long v34; // x11
  unsigned char v35; // b0 | d0 | h0 | s0 | w13
  unsigned int *v36; // tmp_ldxn | x13 | x14 | x9
  unsigned long v37; // d0 | stack - 0x198 | stack - 0x1a8 | x11 | x14 | x19 | x21 | x23 | x8
  unsigned int *v38; // stack - 0x1a0 | x0 | x20 | x23 | x24 | x8 | x9
  long *v39; // x21 | x8
  long v40; // tmp_ldxn | x22 | x8
  unsigned long v41; // x12 | x24
  int *v42; // x1 | x24
  long *v43; // x1 | x25
  long *v44; // x25
  unsigned long v45; // d0 | q1 | x0 | x20 | x26 | x27
  unsigned long v46; // x12 | x13 | x26
  long v47; // d0 | stack - 0x190 | tmp_ldxn | x20 | x23 | x8
  unsigned long v48; // d0 | d3
  unsigned char v49; // b1
  unsigned char v50; // h1
  unsigned char v51; // s1
  unsigned char v52; // s1
  unsigned char v53; // d1
  unsigned char v54; // d1
  unsigned char v55; // d1
  unsigned char v56; // d1
  unsigned long v57; // q3
  unsigned long v58; // d5
  unsigned long v59; // q5
  unsigned long v60; // d7
  unsigned long v61; // q7
  unsigned long v62; // q0 | stack - 0x1b8
  unsigned int *v63; // stack - 0x1a0 | x0 | x20 | x24 | x8
  unsigned long v64; // stack - 0x198 | x21 | x23
  unsigned long v65; // stack - 0x180 | x0
  int v66; // stack - 0x158 | w8
  unsigned int v67; // stack - 0x114 | stack - 0xcc | w8 | w9
  unsigned char v68; // stack - 0x110 | w19
  unsigned int v69; // stack - 0x10f
  undefined3 v70; // stack - 0x10b
  undefined5 v71; // stack - 0x108
  undefined3 v72; // stack - 0x103
  undefined5 v73; // stack - 0x100 | x10
  undefined3 v74; // stack - 0xfb | x10
  undefined5 v75; // stack - 0xf8
  undefined3 v76; // stack - 0xf3
  undefined5 v77; // stack - 0xf0
  undefined3 v78; // stack - 0xeb
  undefined5 v79; // stack - 0xe8
  undefined3 v80; // stack - 0xe3
  undefined5 v81; // stack - 0xe0
  undefined3 v82; // stack - 0xdb
  unsigned int v83; // stack - 0xd8
  unsigned int v84; // stack - 0xd4 | w10
  unsigned int v85; // stack - 0x113 | stack - 0x114 | stack - 0xcb | stack - 0xcc | w9
  char v86 [5]; // stack - 0x10f | stack - 0x110 | stack - 0xc8
  undefined3 v87; // stack - 0x10b | stack - 0xc3
  undefined5 v88; // stack - 0x108 | stack - 0xc0
  undefined3 v89; // stack - 0x103 | stack - 0xbb
  undefined5 v90; // stack - 0x100 | stack - 0xb8 | x10
  undefined3 v91; // stack - 0xb3 | stack - 0xfb | x10
  undefined5 v92; // stack - 0xb0 | stack - 0xf8
  undefined3 v93; // stack - 0xab | stack - 0xf3
  undefined5 v94; // stack - 0xa8 | stack - 0xf0
  undefined3 v95; // stack - 0xa3 | stack - 0xeb
  undefined5 v96; // stack - 0xa0 | stack - 0xe8
  undefined3 v97; // stack - 0x9b | stack - 0xe3
  undefined5 v98; // stack - 0x98 | stack - 0xe0
  undefined3 v99; // stack - 0x93 | stack - 0xdb
  unsigned int v100; // stack - 0x90 | stack - 0xd8
  unsigned int v101; // stack - 0x8c | stack - 0xd4 | w10
  
  v42 = &v16;
  v40 = *a1;
  (**(void **)(*(long *)(v40 + 0x38) + 0x218))(&v16,*(unsigned long *)(v40 + 0x30));
  v14 = v87;
  memcpy(&v12,&v86,5);
  v9 = CONCAT13(v68,SUB43(v67,1));
  v31 = CONCAT44(v69,v9);
  memcpy(&v8[8],&v70,3);
  *(unsigned long *)v8 = v31;
  memcpy(&v8[0xb],&v71,5);
  if (v16 != -1) { // branch-flip
    v90 = v73;
    v89 = v72;
    v92 = v75;
    v91 = v74;
    v94 = v77;
    v93 = v76;
    v96 = v79;
    v95 = v78;
    v98 = v81;
    v97 = v80;
    v100 = v83;
    v99 = v82;
    v101 = v84;
    v88 = v71;
    v87 = v70;
    v86._0_5_ = (undefined5)((unsigned long)v31 >> 0x18);
    memcpy((char *)&v85 + 1,(char *)&v67 + 1,3);
label_10018e0f4:
    v85 = CONCAT31(SUB43(v85,1),(char)v67);
    v17 = v16;
  }
  else {
    v86._0_5_ = SUB165(*(unsigned __int128 *)v8,8); // branch-flip
    memcpy(&v13,&v86,5);
    v87 = (undefined3)((undefined5)v71 >> 0x10);
    v15 = v87;
    if (v67 & 1) {
      v17 = v9;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8hsSsqM5tuH_9delta_app(&a1[1],&v17);
      v17 = v9;
      memcpy(&v86,&v13,5);
      v87 = v15;
      __RNvNtCs3D23YHuNlAj_7deltadb7history21reclaim_history_batch(&v16,a1,&v17,a2);
      v37 = v68;
      if (v68 == 2) {
        *(unsigned long *)&a0[8] = CONCAT44(v67,v16);
        goto label_10018e9b0;
      }
label_10018df74:
      v45 = CONCAT44(v67,v16);
      v22 = 1;
      if (!(v37 & 1)) goto label_10018e038;
      v17 = v9;
      memcpy(&v86,&v13,5);
      v87 = v15;
      (**(void **)(*(long *)(*a1 + 0x38) + 0x220))(&v16,*(unsigned long *)(*a1 + 0x30),&v17);
      if (v16 != -1) {
        v93 = v76;
        v92 = v75;
        v95 = v78;
        v94 = v77;
        v97 = v80;
        v96 = v79;
        v99 = v82;
        v98 = v81;
        v101 = v84;
        v100 = v83;
        v86._0_5_ = (undefined5)CONCAT41(v69,v68);
        v85 = v67;
        v17 = v16;
        v87 = v70;
        v91 = v74;
        v90 = v73;
        v89 = v72;
        v88 = v71;
        goto label_10018e0fc;
      }
      (**(void **)(*(long *)(*a1 + 0x38) + 0x218))(&v16,*(unsigned long *)(*a1 + 0x30));
      if (v16 != -1) {
        v86._0_5_ = SUB85(CONCAT44(v69,CONCAT13(v68,SUB43(v67,1))) >> 0x18,0);
        memcpy((char *)&v85 + 1,(char *)&v67 + 1,3);
        v88 = v71;
        v87 = v70;
        v90 = v73;
        v89 = v72;
        v92 = v75;
        v91 = v74;
        v94 = v77;
        v93 = v76;
        v96 = v79;
        v95 = v78;
        v100 = v83;
        v99 = v82;
        v98 = v81;
        v97 = v80;
        v101 = v84;
        goto label_10018e0f4;
      }
      if (v67 & 1) goto label_10018e038;
      v40 = *a1;
      if (0x7fffffffffffffff <= *(unsigned long *)(v40 + 0xe8)) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1094fec10); // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1094fec28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if (*(long *)(v40 + 0x108)) {
label_10018e038:
        v62 = SUB168(*(unsigned __int128 *)v8,8);
        *(unsigned long *)&a0[3] = v31;
        *(unsigned long *)&a0[0xb] = v62;
        *a0 = 1;
        a0[1] = v37;
        a0[2] = v22;
        *(unsigned long *)&a0[0x18] = v45;
        return;
      }
      (**(void **)(*(long *)(v40 + 0x38) + 0x150))(&v16,*(unsigned long *)(v40 + 0x30),1);
      if (v16 == -1) {
        v40 = CONCAT35(v70,CONCAT41(v69,v68));
        v22 = CONCAT35(v74,v73) != 0;
        if (v40)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v72,v71),v40 << 3,8);
        goto label_10018e038;
      }
label_10018e9f4:
      v93 = (undefined3)((unsigned long)*(unsigned long *)&v42[8] >> 0x28);
      v92 = (undefined5)*(unsigned long *)&v42[8];
      v95 = (undefined3)((unsigned long)*(unsigned long *)&v42[10] >> 0x28);
      v94 = (undefined5)*(unsigned long *)&v42[10];
      v97 = (undefined3)((unsigned long)*(unsigned long *)&v42[0xc] >> 0x28);
      v96 = (undefined5)*(unsigned long *)&v42[0xc];
      v99 = (undefined3)((unsigned long)*(unsigned long *)&v42[0xe] >> 0x28);
      v98 = (undefined5)*(unsigned long *)&v42[0xe];
      v101 = v84;
      v100 = v83;
      *(char (*)[16])&v42[0x14] = *(char (*)[16])&v42[2];
      v90 = v73;
      v91 = v74;
    }
    else {
      if (!a3) goto label_10018e894;
      memcpy(&v86,&v12,5);
      v87 = v14;
      (**(void **)(*(long *)(v40 + 0x38) + 0x150))(&v16,*(unsigned long *)(v40 + 0x30),a3);
      if (v16 != -1) {
        v95 = v78;
        v94 = v77;
        v99 = v82;
        v98 = v81;
        v101 = v84;
        v100 = v83;
        v17 = v16;
        v85 = v67;
        v89 = v72;
        v88 = v71;
        v91 = v74;
        v90 = v73;
        v31 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCs8hsSsqM5tuH_9delta_app(&v17);
label_10018e9ac:
        *(unsigned long *)&a0[8] = v31;
        goto label_10018e9b0;
      }
      v37 = CONCAT35(v74,v73);
      v43 = (long *)(v37 << 4);
      if (v74 >> 0x13) {
        v45 = 0;
label_10018df68:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v45,v43);
        goto label_10018df74;
      }
      v47 = CONCAT35(v70,CONCAT41(v69,v68));
      v38 = (unsigned int *)CONCAT35(v72,v71);
      if (v37) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = 8;
        v23 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v43,8);
        if (!v23) goto label_10018df68;
        v26 = v37 * 8 - 8;
        if ((0x48 <= v26) && ((&v38[v37 * 2] <= v23 || (&v23[v37 * 4] <= v38)))) {
          v32 = (v26 >> 3) + 1;
          v26 = v32 & 0x3ffffffffffffff8;
          v27 = &v38[v26 * 2];
          v46 = v32 & 0x3ffffffffffffff8;
          v30 = &v38[8];
          v36 = &v23[0x10];
          do {
            v48 = *(unsigned long *)&v30[-8];
            v57 = *(unsigned long *)&v30[-6];
            v58 = *(unsigned long *)&v30[-4];
            v59 = *(unsigned long *)&v30[-2];
            v33 = &v30[0x10];
            v60 = *(unsigned long *)v30;
            v61 = *(unsigned long *)&v30[2];
            v31 = *(unsigned long *)&v30[4];
            v45 = *(unsigned long *)&v30[6];
            v36[-0x10] = 0;
            v36[-0xf] = 0;
            *(unsigned long *)&v36[-0xe] = v48;
            v36[-0xc] = 0;
            v36[-0xb] = 0;
            *(unsigned long *)&v36[-10] = v57;
            v36[-8] = 0;
            v36[-7] = 0;
            *(unsigned long *)&v36[-6] = v58;
            v36[-4] = 0;
            v36[-3] = 0;
            *(unsigned long *)&v36[-2] = v59;
            v1 = &v36[0x20];
            v36[0] = 0;
            v36[1] = 0;
            *(unsigned long *)&v36[2] = v60;
            v36[4] = 0;
            v36[5] = 0;
            *(unsigned long *)&v36[6] = v61;
            v36[8] = 0;
            v36[9] = 0;
            *(unsigned long *)&v36[10] = v31;
            v36[0xc] = 0;
            v36[0xd] = 0;
            *(unsigned long *)&v36[0xe] = v45;
            v46 -= 8;
            v30 = v33;
            v36 = v1;
          } while (v46);
          if (v32 == v26) goto label_10018e114;
        }
        else {
          v26 = 0;
          v27 = v38;
        }
        v30 = &v23[v26 * 4 + 2];
        do {
          v36 = &v27[2];
          v31 = *(unsigned long *)v27;
          v30[-2] = 0;
          v30[-1] = 0;
          *(unsigned long *)v30 = v31;
          v26 += 1;
          v30 = &v30[4];
          v27 = v36;
        } while (v36 != &v38[v37 * 2]);
      }
      else {
        v26 = 0;
        v23 = (unsigned int *)0x8;
      }
label_10018e114:
      if (v47)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v47 << 3,8);
      v31 = dat_106fee010;
      v32 = 0;
      v18 = v37;
      v63 = v23;
      v64 = v26;
      do {
        v37 = v64;
        if (!v64) {
          v37 = *(unsigned long *)(v40 + 0xe8);
          if (0x7fffffffffffffff <= v37) {
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1094fec70);
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1094fec10);
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1094fec28);
          }
          *(unsigned long *)(v40 + 0xe8) = v37 + 1;
          v26 = a3 - v32;
          if (!v26) {
label_10018e840:
            *(unsigned long *)(v40 + 0xe8) = v37;
            break;
          }
          v37 = 0;
          v39 = *(long **)(v40 + 0xf0);
          v47 = *v39;
          v41 = *(unsigned long *)(v40 + 0x108);
          v46 = CONCAT17(-(0 <= v47),CONCAT16(-('\0' <= (char)((unsigned long)v47 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v47 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v47 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v47 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v47 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v47 >> 8)),-('\0' <= (char)v47)))))))) & 0x8080808080808080;
          v43 = &v39[1];
          do {
            if (!v41) {
              *(long *)(v40 + 0xe8) = *(long *)(v40 + 0xe8) + -1;
              if (v37) goto label_10018e260;
              goto label_10018e844;
            }
            while (!v46) {
              v44 = &v43[1];
              v47 = *v43;
              v39 = &v39[-8];
              v46 = CONCAT17(-(0 <= v47),CONCAT16(-('\0' <= (char)((unsigned long)v47 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v47 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v47 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v47 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v47 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v47 >> 8)),-('\0' <= (char)v47)))))))) & 0x8080808080808080;
              v43 = v44;
            }
            v26 -= 1;
            v6 = (v46 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v46 >> 7 & 0xff00ff00ff00ff) << 8;
            v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
            v41 -= 1;
            v45 = *(unsigned long *)((long)v39 + (0xfffffffffffffff8 - (LZCOUNT(v6 >> 0x20 | v6 << 0x20) & 0x78U)));
            if (v37 == v18) {
              v6 = v26;
              if (v41 <= v26)
                v6 = v41;
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v18,v37,v6 + 1,8,0x10);
            }
            v46 = v46 - 1 & v46;
            v38 = &v63[v37 * 4];
            v38[0] = 1;
            v38[1] = 0;
            *(unsigned long *)&v38[2] = v45;
            v37 += 1;
            v64 = v37;
          } while (v26);
          *(long *)(v40 + 0xe8) = *(long *)(v40 + 0xe8) + -1;
        }
label_10018e260:
        v64 = 0;
        v23 = &v63[v37 * 4];
        v32 = v32 + (v37 * 0x10 - 0x10 >> 4) + 1;
        v38 = v63;
        do {
          v5 = *v38;
          v47 = *(long *)&v38[2];
          v20 = v47;
          (**(void **)(*(long *)(v40 + 0x38) + 0x118))(&v17,*(unsigned long *)(v40 + 0x30),v47);
          if (v17 != -1) {
            v31 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCs8hsSsqM5tuH_9delta_app(&v17);
label_10018e994:
            if (v18)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v18 << 4,8);
            goto label_10018e9ac;
          }
          v21 = CONCAT35(v87,v86._0_5_);
          v65 = CONCAT35(v89,v88);
          memcpy(&v10[8],&v92,5);
          *(unsigned long *)v10 = CONCAT35(v91,v90);
          memcpy(&v10[0xd],&v93,3);
          memcpy(&v11[5],&v95,3);
          memcpy(&v11,&v94,5);
          memcpy(&v11[8],&v96,5);
          memcpy(&v11[0xd],&v97,3);
          if (v21 == -1) {
            v85 = (unsigned long)&v20 >> 0x20;
            v17 = (int)&v20;
            v87 = 0;
            v86._0_5_ = 0x1062fd594;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v16,0x109363e0f,&v17);
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v17);
            v31 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&v16,&v17);
            goto label_10018e994;
          }
          v66 = (int)v98;
          v3 = v5;
          if (!v66)
            v3 = 1;
          if (v3 != 1) {
            v85 = (unsigned long)&v20 >> 0x20;
            v17 = (int)&v20;
            v87 = 0;
            v86._0_5_ = 0x1062fd594;
            v31 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10934ec3a,&v17);
label_10018e96c:
            if (v21)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v21,1);
            if (*(unsigned long *)&v10[8])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v11,*(unsigned long *)&v10[8],1);
            goto label_10018e994;
          }
          *(unsigned __int128 *)v8 = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry17node_type_by_name(v65,CONCAT35(v91,v90));
          v42 = SUB168(*(unsigned __int128 *)v8,8);
          if (!(SUB168(*(unsigned __int128 *)v8,0) & 1)) {
            v85 = (unsigned long)&v20 >> 0x20;
            v17 = (int)&v20;
            v87 = 0;
            v86._0_5_ = 0x1062fd594;
            v89 = (undefined3)((unsigned long)&v21 >> 0x28);
            v88 = SUB85(&v21,0);
            v91 = 0;
            v90 = 0x100e0b154;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v16,0x109363de1,&v17);
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v17);
            v31 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&v16,&v17);
            goto label_10018e96c;
          }
          if (*(long *)(v40 + 0x20)) {
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1094fecd0);
label_10018e7dc:
            v85 = (unsigned long)&v20 >> 0x20;
            v17 = (int)&v20;
            v87 = 0;
            v86._0_5_ = 0x1062fd594;
            v31 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10934ebf6,&v17);
label_10018e7fc:
            *v43 = *v43 + 1;
label_10018e80c:
            v40 = *v19;
            *v19 = v40 + -1;
            LORelease();
            if (v40 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v19);
            }
            goto label_10018e96c;
          }
          *(unsigned long *)(v40 + 0x20) = 0xffffffffffffffff;
          v45 = *(unsigned long *)(v40 + 0x28);
          v19 = (long *)__RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState28create_node_handle_with_type(v45,v20,v42);
          *(long *)(v40 + 0x20) = *(long *)(v40 + 0x20) + 1;
          *(unsigned __int128 *)v8 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(&v19,v40);
          v43 = SUB168(*(unsigned __int128 *)v8,8);
          v27 = SUB168(*(unsigned __int128 *)v8,0);
          if (v5 & 1) {
            if ((!(*v27 & 1)) || (v27[1])) goto label_10018e7dc;
            if (!*(long *)(v40 + 0xe8)) {
              v28 = 0;
              *(unsigned long *)(v40 + 0xe8) = 0xffffffffffffffff;
              v4 = *(long *)(v40 + 0xf0);
              v26 = *(unsigned long *)(v40 + 0xf8);
              v35 = (unsigned long)(v20 * 0x517cc1b727220a95) >> 0x39;
              v46 = v20 * 0x517cc1b727220a95 & v26;
              v7 = (unsigned char *)(v4 + v46);
              v49 = *v7;
              v50 = v7[1];
              v51 = v7[2];
              v52 = v7[3];
              v53 = v7[4];
              v54 = v7[5];
              v55 = v7[6];
              v56 = v7[7];
              v37 = CONCAT17(-(v56 == v35),CONCAT16(-(v55 == v35),CONCAT15(-(v54 == v35),CONCAT14(-(v53 == v35),CONCAT13(-(v52 == v35),CONCAT12(-(v51 == v35),CONCAT11(-(v50 == v35),-(v49 == v35)))))))) & 0x8080808080808080;
              while( true ) {
                if (!v37) {
                  if (!(NEON_umaxv(CONCAT17(-(v56 == 0xff),CONCAT16(-(v55 == 0xff),CONCAT15(-(v54 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v52 == 0xff),CONCAT12(-(v51 == 0xff),CONCAT11(-(v50 == 0xff),-(v49 == 0xff)))))))),1) & 1)) {
                    v28 += 8;
                    v46 = v46 + v28 & v26;
                    v7 = (unsigned char *)(v4 + v46);
                    v49 = *v7;
                    v50 = v7[1];
                    v51 = v7[2];
                    v52 = v7[3];
                    v53 = v7[4];
                    v54 = v7[5];
                    v55 = v7[6];
                    v56 = v7[7];
                    v37 = CONCAT17(-(v56 == v35),CONCAT16(-(v55 == v35),CONCAT15(-(v54 == v35),CONCAT14(-(v53 == v35),CONCAT13(-(v52 == v35),CONCAT12(-(v51 == v35),CONCAT11(-(v50 == v35),-(v49 == v35)))))))) & 0x8080808080808080;
                    continue;
                  }
                  *(unsigned long *)(v40 + 0xe8) = 0;
                  v28 = *(long *)&v27[4];
                  goto label_10018e480;
                }
                v41 = (v37 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v37 >> 7 & 0xff00ff00ff00ff) << 8;
                v41 = (v41 & 0xffff0000ffff0000) >> 0x10 | (v41 & 0xffff0000ffff) << 0x10;
                v41 = v46 + ((unsigned long)LZCOUNT(v41 >> 0x20 | v41 << 0x20) >> 3) & v26;
                if (v20 == *(long *)(v4 + v41 * -8 + -8)) {
                  v2 = (unsigned long *)(v4 + (v41 - 8 & v26));
                  v45 = *v2;
                  v48 = *(unsigned long *)(v4 + v41);
                  v37 = CONCAT17(-((char)((unsigned long)v48 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v48 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v48 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v48 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v48 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v48 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v48 >> 8) == '\xff'),-((char)v48 == '\xff'))))))));
                  v37 = (v37 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v37 & 0x5555555555555555) << 1;
                  v37 = (v37 & 0xcccccccccccccccc) >> 2 | (v37 & 0x3333333333333333) << 2;
                  v37 = (v37 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v37 & 0xf0f0f0f0f0f0f0f) << 4;
                  v37 = (v37 & 0xff00ff00ff00ff00) >> 8 | (v37 & 0xff00ff00ff00ff) << 8;
                  v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
                  if (8 <= ((unsigned long)LZCOUNT(v37 >> 0x20 | v37 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v45 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v45 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v45 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v45 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v45 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v45 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v45 >> 8) == '\xff'),-((char)v45 == '\xff'))))))))) >> 3)) // branch-flip
                    v29 = 0x80;
                  else {
                    *(long *)(v40 + 0x100) = *(long *)(v40 + 0x100) + 1;
                    v29 = 0xff;
                  }
                  *(char *)(v4 + v41) = v29;
                  *(char *)&v2[1] = v29;
                  *(long *)(v40 + 0x108) = *(long *)(v40 + 0x108) + -1;
                  *(long *)(v40 + 0xe8) = *(long *)(v40 + 0xe8) + 1;
                  if (!*(long *)&v27[4]) goto label_10018e484;
                  goto label_10018e4fc;
                }
                v37 = v37 - 1 & v37;
              }
            }
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1094fec88);
label_10018e9e8:
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1094fecb8);
            a0 = (char *)(unsigned long)v5;
            v16 = v24;
            goto label_10018e9f4;
          }
          *(unsigned long *)v27 = v31;
          v28 = *(long *)&v27[4];
label_10018e480:
          if (!v28) {
label_10018e484:
            v28 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle15load_from_bytes(v27,*(unsigned long *)v11,*(unsigned long *)&v11[8]);
            if (!v28) {
              *v43 = *v43 + 1;
              if (*(long *)(v40 + 0x20)) goto label_10018e9e8;
              *(unsigned long *)(v40 + 0x20) = 0xffffffffffffffff;
              __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState12clock_insert(*(unsigned long *)(v40 + 0x28),&v19);
              *(long *)(v40 + 0x20) = *(long *)(v40 + 0x20) + 1;
              goto label_10018e508;
            }
            v85 = (unsigned long)&v20 >> 0x20;
            v17 = (int)&v20;
            v87 = 0;
            v86._0_5_ = 0x1062fd594;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v16,0x10935270f,&v17);
            v74 = (undefined3)(v28 >> 0x28);
            v73 = (undefined5)v28;
            v85 = 0xffffffff;
            v17 = -1;
            v31 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs8hsSsqM5tuH_9delta_app(&v16,&v17);
            goto label_10018e7fc;
          }
label_10018e4fc:
          *v43 = *v43 + 1;
label_10018e508:
          *(unsigned __int128 *)v8 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(&v19,v40);
          v43 = SUB168(*(unsigned __int128 *)v8,8);
          if (*(long *)(v40 + 0x20)) {
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1094feca0);
            v37 = v25;
            v32 = v34;
            goto label_10018e840;
          }
          *(unsigned long *)(v40 + 0x20) = 0xffffffffffffffff;
          __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState11remove_node(*(unsigned long *)(v40 + 0x28),SUB168(*(unsigned __int128 *)v8,0));
          *(long *)(v40 + 0x20) = *(long *)(v40 + 0x20) + 1;
          v29 = *(char *)(v40 + 0x138);
          *(char *)(v40 + 0x138) = 1;
          __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle6unload(SUB168(*(unsigned __int128 *)v8,0));
          *(char *)(v40 + 0x138) = v29;
          *v43 = *v43 + 1;
          if (!(v5 & 1)) {
            (**(void **)(*(long *)(v40 + 0x38) + 0x168))(&v16,*(unsigned long *)(v40 + 0x30),v47,*(unsigned long *)(v40 + 0x110),v42);
            if (v16 == -1) {
              v39 = (long *)(*(long *)(v40 + 0x118) + 0x58);
              *v39 = *v39 + 1;
              goto label_10018e5a0;
            }
            v93 = v76;
            v92 = v75;
            v95 = v78;
            v94 = v77;
            v97 = v80;
            v96 = v79;
            v99 = v82;
            v98 = v81;
            v101 = v84;
            v100 = v83;
            v87 = v70;
            *(unsigned int *)&v86[1] = v69;
            v86[0] = v68;
            v85 = v67;
            v17 = v16;
            v91 = v74;
            v90 = v73;
            v89 = v72;
            v88 = v71;
            v31 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCs8hsSsqM5tuH_9delta_app(&v17);
            goto label_10018e80c;
          }
label_10018e5a0:
          v47 = *v19;
          *v19 = v47 + -1;
          LORelease();
          if (v47 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v19);
          }
          if (v21)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v21,1);
          if (*(unsigned long *)&v10[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v11,*(unsigned long *)&v10[8],1);
          v38 = &v38[4];
        } while (v38 != v23);
      } while (v32 < a3);
label_10018e844:
      if (v18)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v18 << 4,8);
      if (!v32) {
label_10018e894:
        *a0 = 0;
        return;
      }
      v40 = *a1;
      if (0x7fffffffffffffff <= *(unsigned long *)(v40 + 0xe8)) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1094fec28);
      }
      if (*(long *)(v40 + 0x108)) {
        v22 = 1;
label_10018e930:
        *a0 = 2;
        a0[1] = v22;
        *(unsigned long *)&a0[8] = v32;
        return;
      }
      (**(void **)(*(long *)(v40 + 0x38) + 0x150))(&v16,*(unsigned long *)(v40 + 0x30),1);
      if (v16 == -1) {
        v40 = CONCAT35(v70,CONCAT41(v69,v68));
        v22 = CONCAT35(v74,v73) != 0;
        if (v40)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v72,v71),v40 << 3,8);
        goto label_10018e930;
      }
      v86._0_5_ = (undefined5)CONCAT41(v69,v68);
      v93 = v76;
      v92 = v75;
      v95 = v78;
      v94 = v77;
      v97 = v80;
      v96 = v79;
      v99 = v82;
      v98 = v81;
      v101 = v84;
      v100 = v83;
      v89 = v72;
      v88 = v71;
      v87 = v70;
      v90 = v73;
      v91 = v74;
    }
    v17 = v16;
    v85 = v67;
  }
label_10018e0fc:
  *(unsigned long *)&a0[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCs8hsSsqM5tuH_9delta_app(&v17);
label_10018e9b0:
  *a0 = 0xff;
  return;
}

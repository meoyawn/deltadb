// Generated c pseudocode; not original source.
// Address: 0x101cffae4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction13reclaim_spaceNCNCNvNtCsf6Ugp14WWaS_9delta_app9workspace31drain_history_reclamation_queue00EB1o_(char *a0,long *a1,unsigned long a2,unsigned long a3) // return-dupe x3
{
  unsigned int *v1; // x13 | x14
  unsigned int v2; // w27 | w8
  unsigned int v3; // w27
  char v4; // w19
  unsigned long v5; // x20 | x24 | x8
  char v6 [16]; // d0 | q0 | stack - 0x108 | stack - 0x10b | stack - 0x1c0 | stack - 0xcb | stack - 0xd0 | x1:x0
  int v7; // stack - 0xd0
  char v8 [16]; // q0 | stack - 0x150 | stack - 0x178 | stack - 0xab | stack - 0xb0 | x1
  char v9 [16]; // q1 | stack - 0x140 | stack - 0x168 | stack - 0x9b | stack - 0xa0 | stack - 0xa3 | stack - 0xa8 | x1 | x2
  char v10 [5]; // stack - 0xc8
  char v11 [5]; // stack - 0xc8
  undefined3 v12; // stack - 0xc3
  undefined3 v13; // stack - 0xc3
  int v14; // stack - 0x118 | stack - 0xd0 | w8 | w9
  int v15; // stack - 0x118 | stack - 0xd0 | w8 | w9
  unsigned long v16; // stack - 0x1a8 | x19 | x8
  long *v17; // stack - 0x120 | x0 | x8
  long v18; // stack - 0x190 | x23 | x8
  long v19; // stack - 0x188 | x1 | x8
  bool v20; // tmpzr | w19 | w22 | zr
  unsigned int *v21; // stack - 0x1a0 | x0 | x21 | x24
  unsigned long v22; // stack - 0x100 | x0 | x19
  int v23; // w8
  unsigned long v24; // x8
  unsigned long v25; // stack - 0x198 | x20 | x21 | x9
  unsigned int *v26; // x0 | x23 | x26 | x9
  unsigned int *v27; // x10 | x11
  unsigned long v28; // d0 | d1 | d8 | ram 0x106fee010 | stack - 0x1c0 | x0 | x11 | x20
  unsigned long v29; // stack - 0x1c8 | x10 | x11 | x19 | x20 | x8
  unsigned int *v30; // x11
  unsigned long v31; // x11
  unsigned int *v32; // tmp_ldxn | x13 | x14 | x9
  unsigned long v33; // stack - 0x198 | stack - 0x1a8 | x19 | x21 | x23 | x8
  unsigned int *v34; // stack - 0x1a0 | x0 | x20 | x23 | x24 | x8 | x9
  long *v35; // x21 | x8
  long v36; // tmp_ldxn | x22 | x8
  unsigned long v37; // x24
  int *v38; // x1 | x24
  long *v39; // x1 | x25
  long *v40; // x25
  unsigned long v41; // q1 | x0 | x20 | x26 | x27
  unsigned long v42; // x12 | x26
  long v43; // d0 | stack - 0x190 | tmp_ldxn | x2 | x20 | x23 | x8
  unsigned long v44; // d3
  unsigned long v45; // q3
  unsigned long v46; // d5
  unsigned long v47; // q5
  unsigned long v48; // d7
  unsigned long v49; // q7
  unsigned long v50; // q0 | stack - 0x1b8
  unsigned int *v51; // stack - 0x1a0 | x0 | x20 | x24 | x8
  unsigned long v52; // stack - 0x198 | x21 | x23
  unsigned long v53; // stack - 0x180 | x0
  int v54; // stack - 0x158 | w8
  unsigned int v55; // stack - 0x114 | stack - 0xcc | w8 | w9
  unsigned char v56; // stack - 0x110 | w19
  unsigned int v57; // stack - 0x10f
  undefined3 v58; // stack - 0x10b
  undefined5 v59; // stack - 0x108
  undefined3 v60; // stack - 0x103
  undefined5 v61; // stack - 0x100 | x10
  undefined3 v62; // stack - 0xfb | x10
  undefined5 v63; // stack - 0xf8
  undefined3 v64; // stack - 0xf3
  undefined5 v65; // stack - 0xf0
  undefined3 v66; // stack - 0xeb
  undefined5 v67; // stack - 0xe8
  undefined3 v68; // stack - 0xe3
  undefined5 v69; // stack - 0xe0
  undefined3 v70; // stack - 0xdb
  unsigned int v71; // stack - 0xd8
  unsigned int v72; // stack - 0xd4 | w10
  unsigned int v73; // stack - 0x113 | stack - 0x114 | stack - 0xcb | stack - 0xcc | w9
  char v74 [5]; // stack - 0x10f | stack - 0x110 | stack - 0xc8
  undefined3 v75; // stack - 0x10b | stack - 0xc3
  undefined5 v76; // stack - 0x108 | stack - 0xc0
  undefined3 v77; // stack - 0x103 | stack - 0xbb
  undefined5 v78; // stack - 0x100 | stack - 0xb8 | x10
  undefined3 v79; // stack - 0xb3 | stack - 0xfb | x10
  undefined5 v80; // stack - 0xb0 | stack - 0xf8
  undefined3 v81; // stack - 0xab | stack - 0xf3
  undefined5 v82; // stack - 0xa8 | stack - 0xf0
  undefined3 v83; // stack - 0xa3 | stack - 0xeb
  undefined5 v84; // stack - 0xa0 | stack - 0xe8
  undefined3 v85; // stack - 0x9b | stack - 0xe3
  undefined5 v86; // stack - 0x98 | stack - 0xe0
  undefined3 v87; // stack - 0x93 | stack - 0xdb
  unsigned int v88; // stack - 0x90 | stack - 0xd8
  unsigned int v89; // stack - 0x8c | stack - 0xd4 | w10
  
  v38 = &v14;
  v36 = *a1;
  (**(void **)(*(long *)(v36 + 0x38) + 0x218))(&v14,*(unsigned long *)(v36 + 0x30));
  v12 = v75;
  memcpy(&v10,&v74,5);
  v7 = CONCAT13(v56,SUB43(v55,1));
  v28 = CONCAT44(v57,v7);
  memcpy(&v6[8],&v58,3);
  *(unsigned long *)v6 = v28;
  memcpy(&v6[0xb],&v59,5);
  if (v14 != -1) { // branch-flip
    v78 = v61;
    v77 = v60;
    v80 = v63;
    v79 = v62;
    v82 = v65;
    v81 = v64;
    v84 = v67;
    v83 = v66;
    v86 = v69;
    v85 = v68;
    v88 = v71;
    v87 = v70;
    v89 = v72;
    v76 = v59;
    v75 = v58;
    v74._0_5_ = (undefined5)((unsigned long)v28 >> 0x18);
    memcpy((char *)&v73 + 1,(char *)&v55 + 1,3);
label_101cffd5c:
    v73 = CONCAT31(SUB43(v73,1),(char)v55);
    v15 = v14;
  }
  else {
    v74._0_5_ = SUB165(*(unsigned __int128 *)v6,8); // branch-flip
    memcpy(&v11,&v74,5);
    v75 = (undefined3)((undefined5)v59 >> 0x10);
    v13 = v75;
    if (v55 & 1) {
      v15 = v7;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsf6Ugp14WWaS_9delta_app(&a1[1],&v15);
      v15 = v7;
      memcpy(&v74,&v11,5);
      v75 = v13;
      __RNvNtCs3D23YHuNlAj_7deltadb7history21reclaim_history_batch(&v14,a1,&v15,a2);
      v33 = v56;
      if (v56 == 2) {
        *(unsigned long *)&a0[8] = CONCAT44(v55,v14);
        goto label_101d00524;
      }
label_101cffbd8:
      v41 = CONCAT44(v55,v14);
      v20 = 1;
      if (!(v33 & 1)) goto label_101cffc9c;
      v15 = v7;
      memcpy(&v74,&v11,5);
      v75 = v13;
      (**(void **)(*(long *)(*a1 + 0x38) + 0x220))(&v14,*(unsigned long *)(*a1 + 0x30),&v15);
      if (v14 != -1) {
        v81 = v64;
        v80 = v63;
        v83 = v66;
        v82 = v65;
        v85 = v68;
        v84 = v67;
        v87 = v70;
        v86 = v69;
        v89 = v72;
        v88 = v71;
        v74._0_5_ = (undefined5)CONCAT41(v57,v56);
        v73 = v55;
        v15 = v14;
        v75 = v58;
        v79 = v62;
        v78 = v61;
        v77 = v60;
        v76 = v59;
        goto label_101cffd64;
      }
      (**(void **)(*(long *)(*a1 + 0x38) + 0x218))(&v14,*(unsigned long *)(*a1 + 0x30));
      if (v14 != -1) {
        v74._0_5_ = SUB85(CONCAT44(v57,CONCAT13(v56,SUB43(v55,1))) >> 0x18,0);
        memcpy((char *)&v73 + 1,(char *)&v55 + 1,3);
        v76 = v59;
        v75 = v58;
        v78 = v61;
        v77 = v60;
        v80 = v63;
        v79 = v62;
        v82 = v65;
        v81 = v64;
        v84 = v67;
        v83 = v66;
        v88 = v71;
        v87 = v70;
        v86 = v69;
        v85 = v68;
        v89 = v72;
        goto label_101cffd5c;
      }
      if (v55 & 1) goto label_101cffc9c;
      v36 = *a1;
      if (0x7fffffffffffffff <= *(unsigned long *)(v36 + 0xe8)) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a28); // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a40); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if (*(long *)(v36 + 0x108)) {
label_101cffc9c:
        v50 = SUB168(*(unsigned __int128 *)v6,8);
        *(unsigned long *)&a0[3] = v28;
        *(unsigned long *)&a0[0xb] = v50;
        *a0 = 1;
        a0[1] = v33;
        a0[2] = v20;
        *(unsigned long *)&a0[0x18] = v41;
        return;
      }
      (**(void **)(*(long *)(v36 + 0x38) + 0x150))(&v14,*(unsigned long *)(v36 + 0x30),1);
      if (v14 == -1) {
        v36 = CONCAT35(v58,CONCAT41(v57,v56));
        v20 = CONCAT35(v62,v61) != 0;
        if (v36)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v60,v59),v36 << 3,8);
        goto label_101cffc9c;
      }
label_101d00568:
      v81 = (undefined3)((unsigned long)*(unsigned long *)&v38[8] >> 0x28);
      v80 = (undefined5)*(unsigned long *)&v38[8];
      v83 = (undefined3)((unsigned long)*(unsigned long *)&v38[10] >> 0x28);
      v82 = (undefined5)*(unsigned long *)&v38[10];
      v85 = (undefined3)((unsigned long)*(unsigned long *)&v38[0xc] >> 0x28);
      v84 = (undefined5)*(unsigned long *)&v38[0xc];
      v87 = (undefined3)((unsigned long)*(unsigned long *)&v38[0xe] >> 0x28);
      v86 = (undefined5)*(unsigned long *)&v38[0xe];
      v89 = v72;
      v88 = v71;
      *(char (*)[16])&v38[0x14] = *(char (*)[16])&v38[2];
      v78 = v61;
      v79 = v62;
    }
    else {
      if (!a3) goto label_101d00408;
      memcpy(&v74,&v10,5);
      v75 = v12;
      (**(void **)(*(long *)(v36 + 0x38) + 0x150))(&v14,*(unsigned long *)(v36 + 0x30),a3);
      if (v14 != -1) {
        v83 = v66;
        v82 = v65;
        v87 = v70;
        v86 = v69;
        v89 = v72;
        v88 = v71;
        v15 = v14;
        v73 = v55;
        v77 = v60;
        v76 = v59;
        v79 = v62;
        v78 = v61;
        v28 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
label_101d00520:
        *(unsigned long *)&a0[8] = v28;
        goto label_101d00524;
      }
      v33 = CONCAT35(v62,v61);
      v39 = (long *)(v33 << 4);
      if (v62 >> 0x13) {
        v41 = 0;
label_101cffbcc:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v41,v39);
        goto label_101cffbd8;
      }
      v43 = CONCAT35(v58,CONCAT41(v57,v56));
      v34 = (unsigned int *)CONCAT35(v60,v59);
      if (v33) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v41 = 8;
        v21 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,8);
        if (!v21) goto label_101cffbcc;
        v25 = v33 * 8 - 8;
        if ((0x48 <= v25) && ((&v34[v33 * 2] <= v21 || (&v21[v33 * 4] <= v34)))) {
          v29 = (v25 >> 3) + 1;
          v25 = v29 & 0x3ffffffffffffff8;
          v26 = &v34[v25 * 2];
          v42 = v29 & 0x3ffffffffffffff8;
          v27 = &v34[8];
          v32 = &v21[0x10];
          do {
            v44 = *(unsigned long *)&v27[-8];
            v45 = *(unsigned long *)&v27[-6];
            v46 = *(unsigned long *)&v27[-4];
            v47 = *(unsigned long *)&v27[-2];
            v30 = &v27[0x10];
            v48 = *(unsigned long *)v27;
            v49 = *(unsigned long *)&v27[2];
            v28 = *(unsigned long *)&v27[4];
            v41 = *(unsigned long *)&v27[6];
            v32[-0x10] = 0;
            v32[-0xf] = 0;
            *(unsigned long *)&v32[-0xe] = v44;
            v32[-0xc] = 0;
            v32[-0xb] = 0;
            *(unsigned long *)&v32[-10] = v45;
            v32[-8] = 0;
            v32[-7] = 0;
            *(unsigned long *)&v32[-6] = v46;
            v32[-4] = 0;
            v32[-3] = 0;
            *(unsigned long *)&v32[-2] = v47;
            v1 = &v32[0x20];
            v32[0] = 0;
            v32[1] = 0;
            *(unsigned long *)&v32[2] = v48;
            v32[4] = 0;
            v32[5] = 0;
            *(unsigned long *)&v32[6] = v49;
            v32[8] = 0;
            v32[9] = 0;
            *(unsigned long *)&v32[10] = v28;
            v32[0xc] = 0;
            v32[0xd] = 0;
            *(unsigned long *)&v32[0xe] = v41;
            v42 -= 8;
            v27 = v30;
            v32 = v1;
          } while (v42);
          if (v29 == v25) goto label_101cffd7c;
        }
        else {
          v25 = 0;
          v26 = v34;
        }
        v27 = &v21[v25 * 4 + 2];
        do {
          v32 = &v26[2];
          v28 = *(unsigned long *)v26;
          v27[-2] = 0;
          v27[-1] = 0;
          *(unsigned long *)v27 = v28;
          v25 += 1;
          v27 = &v27[4];
          v26 = v32;
        } while (v32 != &v34[v33 * 2]);
      }
      else {
        v25 = 0;
        v21 = (unsigned int *)0x8;
      }
label_101cffd7c:
      if (v43)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v43 << 3,8);
      v28 = dat_106fee010;
      v29 = 0;
      v16 = v33;
      v51 = v21;
      v52 = v25;
      do {
        v33 = v52;
        if (!v52) {
          v33 = *(unsigned long *)(v36 + 0xe8);
          if (0x7fffffffffffffff <= v33) {
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a88);
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a28);
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a40);
          }
          *(unsigned long *)(v36 + 0xe8) = v33 + 1;
          v25 = a3 - v29;
          if (!v25) {
label_101d003b4:
            *(unsigned long *)(v36 + 0xe8) = v33;
            break;
          }
          v33 = 0;
          v35 = *(long **)(v36 + 0xf0);
          v43 = *v35;
          v37 = *(unsigned long *)(v36 + 0x108);
          v42 = CONCAT17(-(0 <= v43),CONCAT16(-('\0' <= (char)((unsigned long)v43 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v43 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v43 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v43 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v43 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v43 >> 8)),-('\0' <= (char)v43)))))))) & 0x8080808080808080;
          v39 = &v35[1];
          do {
            if (!v37) {
              *(long *)(v36 + 0xe8) = *(long *)(v36 + 0xe8) + -1;
              if (v33) goto label_101cffecc;
              goto label_101d003b8;
            }
            while (!v42) {
              v40 = &v39[1];
              v43 = *v39;
              v35 = &v35[-8];
              v42 = CONCAT17(-(0 <= v43),CONCAT16(-('\0' <= (char)((unsigned long)v43 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v43 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v43 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v43 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v43 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v43 >> 8)),-('\0' <= (char)v43)))))))) & 0x8080808080808080;
              v39 = v40;
            }
            v25 -= 1;
            v5 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
            v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
            v37 -= 1;
            v41 = *(unsigned long *)((long)v35 + (0xfffffffffffffff8 - (LZCOUNT(v5 >> 0x20 | v5 << 0x20) & 0x78U)));
            if (v33 == v16) {
              v5 = v25;
              if (v37 <= v25)
                v5 = v37;
              v43 = 1;
              if (v25)
                v43 = v5 + 1;
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&v16,v33,v43,8,0x10);
            }
            v42 = v42 - 1 & v42;
            v34 = &v51[v33 * 4];
            v34[0] = 1;
            v34[1] = 0;
            *(unsigned long *)&v34[2] = v41;
            v33 += 1;
            v52 = v33;
          } while (v25);
          *(long *)(v36 + 0xe8) = *(long *)(v36 + 0xe8) + -1;
        }
label_101cffecc:
        v52 = 0;
        v21 = &v51[v33 * 4];
        v29 = v29 + (v33 * 0x10 - 0x10 >> 4) + 1;
        v34 = v51;
        do {
          v3 = *v34;
          v43 = *(long *)&v34[2];
          v18 = v43;
          (**(void **)(*(long *)(v36 + 0x38) + 0x118))(&v15,*(unsigned long *)(v36 + 0x30),v43);
          if (v15 != -1) {
            v28 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
label_101d00508:
            if (v16)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v16 << 4,8);
            goto label_101d00520;
          }
          v19 = CONCAT35(v75,v74._0_5_);
          v53 = CONCAT35(v77,v76);
          memcpy(&v8[8],&v80,5);
          *(unsigned long *)v8 = CONCAT35(v79,v78);
          memcpy(&v8[0xd],&v81,3);
          memcpy(&v9[5],&v83,3);
          memcpy(&v9,&v82,5);
          memcpy(&v9[8],&v84,5);
          memcpy(&v9[0xd],&v85,3);
          if (v19 == -1) {
            v73 = (unsigned long)&v18 >> 0x20;
            v15 = (int)&v18;
            v75 = 0;
            v74._0_5_ = 0x1062fd594;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v14,0x10938488d,&v15);
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v15);
            v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECsf6Ugp14WWaS_9delta_app(&v14,&v15);
            goto label_101d00508;
          }
          v54 = (int)v86;
          v2 = v3;
          if (!v54)
            v2 = 1;
          if (v2 != 1) {
            v73 = (unsigned long)&v18 >> 0x20;
            v15 = (int)&v18;
            v75 = 0;
            v74._0_5_ = 0x1062fd594;
            v28 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10934ec3a,&v15);
label_101d004e0:
            if (v19)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v19,1);
            if (*(unsigned long *)&v8[8])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v8[8],1);
            goto label_101d00508;
          }
          *(unsigned __int128 *)v6 = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry17node_type_by_name(v53,CONCAT35(v79,v78));
          v38 = SUB168(*(unsigned __int128 *)v6,8);
          if (!(SUB168(*(unsigned __int128 *)v6,0) & 1)) {
            v73 = (unsigned long)&v18 >> 0x20;
            v15 = (int)&v18;
            v75 = 0;
            v74._0_5_ = 0x1062fd594;
            v77 = (undefined3)((unsigned long)&v19 >> 0x28);
            v76 = SUB85(&v19,0);
            v79 = 0;
            v78 = 0x101e5cf88;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v14,0x109384834,&v15);
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v15);
            v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECsf6Ugp14WWaS_9delta_app(&v14,&v15);
            goto label_101d004e0;
          }
          if (*(long *)(v36 + 0x20)) {
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0ae8);
label_101d00350:
            v73 = (unsigned long)&v18 >> 0x20;
            v15 = (int)&v18;
            v75 = 0;
            v74._0_5_ = 0x1062fd594;
            v28 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10934ebf6,&v15);
label_101d00370:
            *v39 = *v39 + 1;
label_101d00380:
            v36 = *v17;
            *v17 = v36 + -1;
            LORelease();
            if (v36 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v17);
            }
            goto label_101d004e0;
          }
          *(unsigned long *)(v36 + 0x20) = 0xffffffffffffffff;
          v41 = *(unsigned long *)(v36 + 0x28);
          v17 = (long *)__RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState28create_node_handle_with_type(v41,v18,v38);
          *(long *)(v36 + 0x20) = *(long *)(v36 + 0x20) + 1;
          *(unsigned __int128 *)v6 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(&v17,v36);
          v39 = SUB168(*(unsigned __int128 *)v6,8);
          v26 = SUB168(*(unsigned __int128 *)v6,0);
          if (v3 & 1) { // branch-flip
            if ((!(*v26 & 1)) || (v26[1])) goto label_101d00350;
            if (*(long *)(v36 + 0xe8)) {
              __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0aa0);
label_101d0055c:
              __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0ad0);
              a0 = (char *)(unsigned long)v3;
              v14 = v23;
              goto label_101d00568;
            }
            *(unsigned long *)(v36 + 0xe8) = 0xffffffffffffffff;
            __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_uE0ECsf6Ugp14WWaS_9delta_app(v36 + 0xf0,v18 * 0x517cc1b727220a95,&v18);
            *(long *)(v36 + 0xe8) = *(long *)(v36 + 0xe8) + 1;
            if (!*(long *)&v26[4]) goto label_101d00024;
label_101d00070:
            *v39 = *v39 + 1;
          }
          else {
            *(unsigned long *)v26 = v28;
            if (*(long *)&v26[4]) goto label_101d00070;
label_101d00024:
            v22 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle15load_from_bytes(v26,*(unsigned long *)v9,*(unsigned long *)&v9[8]);
            if (v22) {
              v73 = (unsigned long)&v18 >> 0x20;
              v15 = (int)&v18;
              v75 = 0;
              v74._0_5_ = 0x1062fd594;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v14,0x109384862,&v15);
              v62 = (undefined3)(v22 >> 0x28);
              v61 = (undefined5)v22;
              v73 = 0xffffffff;
              v15 = -1;
              v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsf6Ugp14WWaS_9delta_app(&v14,&v15);
              goto label_101d00370;
            }
            *v39 = *v39 + 1;
            if (*(long *)(v36 + 0x20)) goto label_101d0055c;
            *(unsigned long *)(v36 + 0x20) = 0xffffffffffffffff;
            __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState12clock_insert(*(unsigned long *)(v36 + 0x28),&v17);
            *(long *)(v36 + 0x20) = *(long *)(v36 + 0x20) + 1;
          }
          *(unsigned __int128 *)v6 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(&v17,v36);
          v39 = SUB168(*(unsigned __int128 *)v6,8);
          if (*(long *)(v36 + 0x20)) {
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0ab8);
            v33 = v24;
            v29 = v31;
            goto label_101d003b4;
          }
          *(unsigned long *)(v36 + 0x20) = 0xffffffffffffffff;
          __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState11remove_node(*(unsigned long *)(v36 + 0x28),SUB168(*(unsigned __int128 *)v6,0));
          *(long *)(v36 + 0x20) = *(long *)(v36 + 0x20) + 1;
          v4 = *(char *)(v36 + 0x138);
          *(char *)(v36 + 0x138) = 1;
          __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle6unload(SUB168(*(unsigned __int128 *)v6,0));
          *(char *)(v36 + 0x138) = v4;
          *v39 = *v39 + 1;
          if (!(v3 & 1)) {
            (**(void **)(*(long *)(v36 + 0x38) + 0x168))(&v14,*(unsigned long *)(v36 + 0x30),v43,*(unsigned long *)(v36 + 0x110),v38);
            if (v14 != -1) {
              v81 = v64;
              v80 = v63;
              v83 = v66;
              v82 = v65;
              v85 = v68;
              v84 = v67;
              v87 = v70;
              v86 = v69;
              v89 = v72;
              v88 = v71;
              v75 = v58;
              *(unsigned int *)&v74[1] = v57;
              v74[0] = v56;
              v73 = v55;
              v15 = v14;
              v79 = v62;
              v78 = v61;
              v77 = v60;
              v76 = v59;
              v28 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
              goto label_101d00380;
            }
            v35 = (long *)(*(long *)(v36 + 0x118) + 0x58);
            *v35 = *v35 + 1;
          }
          v43 = *v17;
          *v17 = v43 + -1;
          LORelease();
          if (v43 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v17);
          }
          if (v19)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v19,1);
          if (*(unsigned long *)&v8[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v8[8],1);
          v34 = &v34[4];
        } while (v34 != v21);
      } while (v29 < a3);
label_101d003b8:
      if (v16)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v16 << 4,8);
      if (!v29) {
label_101d00408:
        *a0 = 0;
        return;
      }
      v36 = *a1;
      if (0x7fffffffffffffff <= *(unsigned long *)(v36 + 0xe8)) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a40);
      }
      if (*(long *)(v36 + 0x108)) {
        v20 = 1;
label_101d004a4:
        *a0 = 2;
        a0[1] = v20;
        *(unsigned long *)&a0[8] = v29;
        return;
      }
      (**(void **)(*(long *)(v36 + 0x38) + 0x150))(&v14,*(unsigned long *)(v36 + 0x30),1);
      if (v14 == -1) {
        v36 = CONCAT35(v58,CONCAT41(v57,v56));
        v20 = CONCAT35(v62,v61) != 0;
        if (v36)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v60,v59),v36 << 3,8);
        goto label_101d004a4;
      }
      v74._0_5_ = (undefined5)CONCAT41(v57,v56);
      v81 = v64;
      v80 = v63;
      v83 = v66;
      v82 = v65;
      v85 = v68;
      v84 = v67;
      v87 = v70;
      v86 = v69;
      v89 = v72;
      v88 = v71;
      v77 = v60;
      v76 = v59;
      v75 = v58;
      v78 = v61;
      v79 = v62;
    }
    v15 = v14;
    v73 = v55;
  }
label_101cffd64:
  *(unsigned long *)&a0[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
label_101d00524:
  *a0 = 0xff;
  return;
}

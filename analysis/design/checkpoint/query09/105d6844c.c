// Generated c pseudocode; not original source.
// Address: 0x105d6844c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory27install_checkpoint_snapshot(char *a0,void *a1,char (*a2)[16],unsigned long *a3,unsigned long a4) // return-dupe
{
  long **v1; // x11 | x12
  unsigned char v2; // tmp
  unsigned long *v3; // x0 | x9
  undefined8 v4; // stack - 0xf0 | x24
  char v5 [16]; // q0 | stack - 0xf0
  char v6 [24]; // stack - 0x240
  char v7 [8]; // q0 | stack - 0x1d0 | x11 | x8
  long **v8; // stack - 0x208 | x10 | x20 | x8
  long *v9; // d0 | stack - 0x228 | x0 | x26
  long **v10; // q0 | stack - 0x220
  unsigned long v11; // d0 | stack - 0x200
  long *v12; // d0 | stack - 0x1b0 | stack - 0x228 | x10 | x26 | x27 | x8
  char v13 [16]; // q0 | stack - 0xc0 | w9 | x8
  char v14 [16]; // q0 | stack - 0xf0 | x24 | x9
  char v15 [8]; // d0 | q1 | stack - 0x1c0 | x12
  long **v16 [13]; // stack - 0x158 | stack - 0x188 | stack - 0x190 | stack - 0x208 | x20 | x8
  unsigned long *v17; // stack - 0x1c0 | x0 | x10 | x11 | x19 | x2 | x9
  void *v18; // stack - 0x1d0 | x0 | x25 | x26
  long **v19; // stack - 0x188 | stack - 0x208 | x0 | x10 | x20 | x23 | x8 | x9
  long ***v20; // x20 | x25 | x27 | x8
  unsigned long v21; // d0 | x16 | x8
  long *v22; // x8
  char v23; // stack - 0x1c8 | w13 | w9
  char v24; // w9
  long *v25; // stack - 0x1b0 | stack - 0x248 | x0 | x10 | x12 | x26 | x27 | x8 | x9
  char *v26; // x10
  char *v27; // x10 | x28
  long v28; // d0 | x11
  long v29; // x11
  undefined8 v30; // stack - 0x1d0 | x11
  long v31; // d0 | d1 | x12 | x17 | x22
  undefined8 v32; // stack - 0x1c0 | x12
  long *v33; // x12
  long **v34; // x13
  unsigned long v35; // x14
  unsigned long v36; // x15
  char v37; // w20
  long **v38; // stack - 0x188 | x20
  unsigned long v39; // d1 | x12 | x13 | x15 | x21
  unsigned long v40; // x10 | x11 | x14 | x23
  long **v41; // x23
  char *v42; // stack - 0x258 | x28 | x8
  char *v43; // stack - 0x258 | x28 | x8
  unsigned long v44; // stack - 0x1b8 | stack - 0x250 | x9
  long *v45; // stack - 0x248 | x0 | x9
  unsigned long v46; // d1 | stack - 0x218
  unsigned long v47; // q1 | stack - 0x210
  unsigned long v48; // q0 | stack - 0x1f8
  unsigned long v49; // d1 | stack - 0x1f0
  unsigned long v50; // q1 | stack - 0x1e8
  char v51 [16]; // q0 | stack - 0x1e0
  void *v52; // stack - 0x1c8 | w9
  void *v53; // q0 | stack - 0x1b8
  long **v54; // q0 | stack - 0x1a8 | stack - 0x220 | x13
  unsigned long v55; // d1 | stack - 0x1a0 | stack - 0x218
  unsigned long v56; // q1 | stack - 0x198 | stack - 0x210
  unsigned long v57; // stack - 0x128
  char v58 [16]; // q1 | stack - 0xe0
  long **v59; // stack - 0xd0 | x23
  char v60 [16]; // q1 | stack - 0xb0
  
  *(long **)v7 = (long *)(a4 + 0x20);
  v40 = *(unsigned long *)(a4 + 0x28);
  v25 = (long *)*(long *)*(long **)v7;
  if (*(unsigned long *)(a4 + 0x40) <= 1) {
    v40 = *(unsigned long *)(a4 + 0x40);
    v25 = (long *)*(long **)v7;
  }
  v39 = a3[1];
  v17 = (unsigned long *)*a3;
  if ((unsigned long)a3[4] <= 1) {
    v39 = a3[4];
    v17 = a3;
  }
  if (v40 != v39) {
label_105d68550:
    v52 = __RNvXs1w_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v53 = (long **)__RNvXs1w_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    *(unsigned long *)v15 = (char[8])a3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109435870,v7);
    *(unsigned long *)&a0[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v6);
    *a0 = 1;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtBE_19DurableWorktreeFileEEBG_(a4);
    goto label_105d68a64;
  }
  if (v40) {
    v31 = 0;
    do {
      if ((*(long *)((long)v25 + v31) != *(long *)((long)v17 + v31)) || (v23 = ((char *)v25)[v31 + 8], v23 != ((char *)v17)[v31 + 8])) goto label_105d68550;
      if (v23) { // branch-flip
        if (*(long *)((long)v25 + v31 + 0x11) != *(long *)((long)v17 + v31 + 0x11) || *(long *)((long)v25 + v31 + 9) != *(long *)((long)v17 + v31 + 9)) goto label_105d68550;
      }
      else if ((*(long *)((long)v25 + v31 + 9) != *(long *)((long)v17 + v31 + 9) || *(long *)((long)v25 + v31 + 0x11) != *(long *)((long)v17 + v31 + 0x11)) || *(int *)((long)v25 + v31 + 0x19) != *(int *)((long)v17 + v31 + 0x19)) goto label_105d68550;
      v31 += 0x20;
      v40 -= 1;
    } while (v40);
  }
  __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory35initialize_recent_snapshot_versions(a1);
  *(unsigned __int128 *)v7 = *a2;
  *(unsigned __int128 *)v15 = a2[1];
  v42 = a0;
  if (!((long *)a1)[0x3d]) goto label_105d68b04;
  v17 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x3d] + 0x90,v7);
  if (v17) {
    v19 = (long **)v17[1];
    v3 = (unsigned long *)*v17;
    if ((long **)v17[4] <= (long **)0x1) {
      v19 = (long **)v17[4];
      v3 = v17;
    }
    v40 = (long)v19 << 5;
    if (v19 <= (long **)0x1) {
      v20 = &v8;
      memcpy(&v9,v3,v40);
label_105d68634:
      *v20 = v19;
      v44 = 1;
      goto label_105d68640;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,8);
    if (v25) {
      v20 = &v10;
      memcpy(v25,v3,v40);
      v9 = v25;
      v8 = v19;
      goto label_105d68634;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v40); // return-dupe
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a4); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v44 = 0;
label_105d68640:
  v42 = v7;
  v38 = (long **)&v7[8];
  __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(&v11,(long)a1 + 0x270,a2);
  v25 = (long *)a3[1];
  v17 = (unsigned long *)*a3;
  if ((long *)a3[4] <= (long *)0x1) {
    v25 = (long *)a3[4];
    v17 = a3;
  }
  v40 = (long)v25 << 5;
  if (2 <= v25) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,8);
    if (!v18) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v40);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a4);
    }
    memcpy(v18,v17,v40);
    *(unsigned long *)v7 = (char[8])v18;
    v19 = (long **)&v7[8];
    v12 = v25;
  }
  else {
    memcpy(v7,v17,v40);
    v19 = &v12;
  }
  *v19 = v25;
  __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory15insert_snapshot(a1,v7,a4);
  v25 = (long *)a3[1];
  v17 = (unsigned long *)*a3;
  if ((long *)a3[4] <= (long *)0x1) {
    v25 = (long *)a3[4];
    v17 = a3;
  }
  a4 = (long)v25 << 5;
  if (2 <= v25) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,8);
    if (!v18) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a4);
    }
    memcpy(v18,v17,a4);
    *(unsigned long *)v7 = (char[8])v18;
    v12 = v25;
  }
  else {
    memcpy(v7,v17,a4);
    v38 = &v12;
  }
  *v38 = v25;
  *(unsigned __int128 *)v13 = *a2;
  *(unsigned __int128 *)v60 = a2[1];
  v19 = (long **)__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag18install_checkpoint((long)a1 + 0x158,v13,v7);
  v25 = &((long *)a1)[0xd];
  v43 = a0;
  if (*v25 == -1) goto label_105d68b1c;
  v37 = SUB81(v19,0);
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionE6retainNCNvMsD_BH_NtBH_13StoredHistory27install_checkpoint_snapshots_0EBJ_(v25,a3);
  v45 = v25;
  if (!((unsigned long)v19 & 1)) goto label_105d68860;
  *(unsigned __int128 *)v13 = *a2;
  *(unsigned __int128 *)v60 = a2[1];
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtB13_7history20LocalCheckpointStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB13_(v7,(long)a1 + 0x250,v13);
  if ((char)v52 != '\x02') {
    v27 = v13;
    v13._0_7_ = SUB167(*(unsigned __int128 *)v7,9);
    v25 = (long *)*v12;
    v40 = v12[1];
    v39 = v40 & (unsigned long)v54;
    v31 = *(long *)((long)v25 + v39);
    v21 = CONCAT17(-(v31 < 0),CONCAT16(-((char)((unsigned long)v31 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v31 >> 8) < '\0'),-((char)v31 < '\0'))))))));
    v30 = *(unsigned long *)v7;
    v23 = (char)v52;
    if (!v21) goto label_105d68b34;
    goto label_105d687dc;
  }
  v32 = *(unsigned long *)v15;
label_105d6885c:
  v37 = SUB81(v19,0);
  *(long *)((long)v32 + -8) = 0;
label_105d68860:
  v38 = v16[1];
  v40 = 0;
  v12 = v9;
  v54 = v10;
  v55 = v46;
  v56 = v47;
  *(unsigned long *)&v42[0x48] = v11;
  *(unsigned long *)&v42[0x50] = v48;
  *(unsigned long *)&v42[0x58] = v49;
  *(unsigned long *)&v42[0x60] = v50;
  *(char (*)[16])&v42[0x68] = *(unsigned __int128 *)v51;
  v53 = (long **)v44;
  *(unsigned long *)v15 = 2;
  v16[0] = v8;
  v16[7] = (long **)0x2;
  v57 = 2;
  v42 = v14;
  while( true ) {
    v31 = v40 + 1;
    v19 = *(long ***)&v15[v40 * 0x30 + 8];
    if (v19) { // branch-flip
      v20 = (long ***)&v15[v40 * 0x30 + 8];
      if (v19 == (long **)0x2) {
        if (v31 != 2) {
          v20 = &v16[1];
          v39 = 1;
          do {
            if ((*v20) && ((long **)0x2 <= v20[5]))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20[1],(long)v20[5] << 5,8);
            v21 = v39 ^ v40;
            v39 += 1;
            v20 = &v20[6];
          } while (v21 != 1);
        }
        goto label_105d68a54;
      }
    }
    else {
      if ((v31 == 2) || (!((unsigned long)v38 & 0xfffffffffffffffd))) goto label_105d68a54;
      v31 = 2;
      v20 = &v16[1];
    }
    *(unsigned __int128 *)v14 = *(char (*)[16])&v20[1];
    memcpy(&v5,&v14,0x10);
    *(unsigned __int128 *)v58 = *(char (*)[16])&v20[3];
    v41 = v20[5];
    v59 = v41;
    v4 = *(unsigned long *)v14;
    v19 = (long **)*(unsigned long *)&v14[8];
    v27 = (char *)*(unsigned long *)v14;
    if (v41 <= (long **)0x1) {
      v19 = v41;
      v27 = v42;
    }
    v1 = (long **)a3[1];
    v17 = (unsigned long *)*a3;
    if ((long **)a3[4] <= (long **)0x1) {
      v1 = (long **)a3[4];
      v17 = a3;
    }
    memcpy(&v14,&v5,0x10);
    if (v19 != v1) { // branch-flip
label_105d689d8:
      if ((!(__RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory30snapshot_has_non_evolution_pin(a1,v14) & 1)) && (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_((long)a1 + 0x290,v14) & 1))) {
        __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1c_15HistorySnapshotNtNtB1e_7storage16StorageAllocatorNtB1c_19DurableWorktreeFileEB2m_E6removeB1e_(v13,(long)a1 + 0x248,v14);
        if (*(unsigned long *)v13)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtBE_19DurableWorktreeFileEEBG_(v13);
        if (*v45 == -1) goto label_105d68aec;
        __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionE6retainNCNvMsD_BH_NtBH_13StoredHistory27install_checkpoint_snapshots_0EBJ_(v45,v14);
      }
    }
    else if (v19) {
      v28 = 0;
      do {
        if ((*(long *)&v27[v28] != *(long *)((long)v17 + v28)) || (v27[v28 + 8] != ((char *)v17)[v28 + 8])) goto label_105d689d8;
        if (v27[v28 + 8]) { // branch-flip
          if (*(long *)&v27[v28 + 0x11] != *(long *)((long)v17 + v28 + 0x11) || *(long *)&v27[v28 + 9] != *(long *)((long)v17 + v28 + 9)) goto label_105d689d8;
        }
        else if ((*(long *)&v27[v28 + 9] != *(long *)((long)v17 + v28 + 9) || *(long *)&v27[v28 + 0x11] != *(long *)((long)v17 + v28 + 0x11)) || *(int *)&v27[v28 + 0x19] != *(int *)((long)v17 + v28 + 0x19)) goto label_105d689d8;
        v28 += 0x20;
        v19 = (long **)((long)v19 + -1);
      } while (v19);
    }
    if ((long **)0x2 <= v41)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,(long)v41 << 5,8);
    v40 = 1;
    if (v31 == 2) goto label_105d68a54;
  }
label_105d68aec:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("recent snapshot versions are initializedmerge preview requires a worktree mergemerge preview base is missing its worktreemerge preview incoming side is missing its worktreemerge preview target was not materializedmerge preview target is missing its worktreemerge preview result is missing its worktreetimeline runtime state was initialized above",0x28,0x1099398e8);
label_105d68b04:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
label_105d68b1c:
  v19 = v38;
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("recent snapshot versions are initializedmerge preview requires a worktree mergemerge preview base is missing its worktreemerge preview incoming side is missing its worktreemerge preview target was not materializedmerge preview target is missing its worktreemerge preview result is missing its worktreetimeline runtime state was initialized above",0x28,0x1099398d0);
  v12 = v22;
  v27 = v26;
  v30 = (char[8])v29;
  v25 = v33;
  v54 = v34;
  v40 = v35;
  v39 = v36;
  v23 = v24;
label_105d68b34:
  v31 = 8;
  do {
    v39 = v39 + v31 & v40;
    v28 = *(long *)((long)v25 + v39);
    v21 = CONCAT17(-(v28 < 0),CONCAT16(-((char)((unsigned long)v28 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v28 >> 8) < '\0'),-((char)v28 < '\0'))))))));
    v31 += 8;
  } while (!v21);
label_105d687dc:
  v21 = (v21 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v21 & 0x5555555555555555) << 1;
  v21 = (v21 & 0xcccccccccccccccc) >> 2 | (v21 & 0x3333333333333333) << 2;
  v21 = (v21 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v21 & 0xf0f0f0f0f0f0f0f) << 4;
  v21 = (v21 & 0xff00ff00ff00ff00) >> 8 | (v21 & 0xff00ff00ff00ff) << 8;
  v21 = (v21 & 0xffff0000ffff0000) >> 0x10 | (v21 & 0xffff0000ffff) << 0x10;
  v21 = v39 + ((unsigned long)LZCOUNT(v21 >> 0x20 | v21 << 0x20) >> 3) & v40;
  v39 = ((char *)v25)[v21];
  if ('\0' <= ((char *)v25)[v21]) {
    v31 = *v25;
    v39 = CONCAT17(-(v31 < 0),CONCAT16(-((char)((unsigned long)v31 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v31 >> 8) < '\0'),-((char)v31 < '\0'))))))));
    v39 = (v39 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v39 & 0x5555555555555555) << 1;
    v39 = (v39 & 0xcccccccccccccccc) >> 2 | (v39 & 0x3333333333333333) << 2;
    v39 = (v39 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v39 & 0xf0f0f0f0f0f0f0f) << 4;
    v39 = (v39 & 0xff00ff00ff00ff00) >> 8 | (v39 & 0xff00ff00ff00ff) << 8;
    v39 = (v39 & 0xffff0000ffff0000) >> 0x10 | (v39 & 0xffff0000ffff) << 0x10;
    v21 = (unsigned long)LZCOUNT(v39 >> 0x20 | v39 << 0x20) >> 3;
    v39 = ((unsigned char *)v25)[v21];
  }
  v2 = (unsigned long)v54 >> 0x38;
  ((unsigned char *)v25)[v21] = v2 >> 1;
  ((unsigned char *)v25)[(v21 - 8 & v40) + 8] = v2 >> 1;
  v32 = (long *)&v25[v21 * -0x11];
  *(char (*)[8])((long)v32 + -0x88) = v30;
  *(char *)((long)v32 + -0x80) = v23;
  *(unsigned int *)((long)v32 + -0x7f) = *(unsigned int *)v13;
  *(unsigned int *)((long)v32 + -0x7c) = *(unsigned int *)&v27[3];
  *(char (*)[8])((long)v32 + -0x78) = *(unsigned long *)v15;
  *(long ***)((long)v32 + -0x70) = v53;
  *(long *)((long)v32 + -0x68) = 0;
  *(long *)((long)v32 + -0x38) = 0;
  *(long *)((long)v32 + -8) = 0;
  v12[2] = v12[2] - (v39 & 1);
  v12[3] = v12[3] + 1;
  goto label_105d6885c;
label_105d68a54:
  v43[1] = v37;
  *v43 = 0;
label_105d68a64:
  if ((unsigned long)a3[4] <= 1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*a3,a3[4] << 5,8);
  return;
}

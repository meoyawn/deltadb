// Generated c pseudocode; not original source.
// Address: 0x1060c92a0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long * __RNvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB6_11LocalClient14track_timeline(unsigned long *a0,unsigned long *a1,char (*a2)[16],void *a3,unsigned int a4,char a5)
{
  char *v1; // x0 | x21
  char v2; // w8
  unsigned long *v3; // x25
  unsigned short v4; // stack - 0x98 | stack - 0xec8 | stack - 0xee0 | stack - 0xfec | w12 | w20 | w9
  long v5; // x8
  char v6 [16]; // q0 | stack - 0xec0
  char v7 [16]; // d0 | q0 | stack - 0xf0c | stack - 0xf10 | stack - 0xf40
  char v8 [16]; // q0 | stack - 0xc6 | stack - 0xc8
  char v9 [16]; // q0 | stack - 0xb0 | stack - 0xb4 | stack - 0xb8
  unsigned int v10; // stack - 0xb8 | stack - 0xf00
  unsigned int v11; // stack - 0xb4 | stack - 0xefc
  long *v12; // stack - 0xf98 | x8
  long *v13; // stack - 0xf80 | x8
  char v14 [16]; // q0 | stack - 0xf68
  unsigned long v15; // d0 | stack - 0xf00 | stack - 0xf50
  unsigned int v16; // stack - 0xf20
  unsigned int v17; // stack - 0xb8 | stack - 0xf00
  long *v18; // q0 | q1 | stack - 0x88 | stack - 0xf18 | stack - 0xf78 | x8
  unsigned int v19; // stack - 0xf10
  unsigned long v20; // d0 | stack - 0x90 | stack - 0xf20
  undefined16 v21 [2]; // q0 | stack - 0x80 | stack - 0xf10
  unsigned short v22; // stack - 0xc8
  long *v23; // stack - 0xa8 | stack - 0xed8 | stack - 0xef0 | x21 | x8
  long *v24; // stack - 0xf78 | x8
  long *v25; // stack - 0xf90 | x8
  long v26; // tmp_ldxn | x26 | x8
  unsigned long *v27; // stack - 0xfb8 | x0 | x1 | x22 | x28 | x9
  unsigned long v28; // q0 | stack - 0xb0 | stack - 0xee0 | stack - 0xef8 | stack - 0xfd0 | x0 | x19 | x21 | x23 | x8 | x9
  unsigned long v29; // stack - 0xfd8 | x0 | x10 | x15 | x20 | x22 | x8 | x9
  unsigned long *v30; // x0 | x10 | x19
  long *v31; // stack - 0xa8 | stack - 0xed8 | stack - 0xef0 | x0 | x21 | x25 | x27 | x28
  char (*v32)[16]; // stack - 0xfc8 | x0 | x19 | x9
  char (*v33)[16]; // x0 | x26
  char (*v34)[16]; // x0 | x24
  char (*v35)[16]; // x0 | x19
  char (*v36)[16]; // x0 | x23
  unsigned long *v37; // stack - 0xf20 | stack - 0xfa0 | x0 | x10 | x22
  unsigned long *v38; // x1
  unsigned long *v39; // x1
  unsigned long *v40; // x1
  unsigned long v41; // stack - 0x1020 | x8 | x9
  unsigned long v42; // stack - 0x1018 | x9
  unsigned long *v43; // x10 | x26
  char v44; // w11
  unsigned long *v45; // x11
  unsigned long v46; // stack - 0xff8 | x10 | x13
  long *v47; // stack - 0x1000 | stack - 0xa0 | stack - 0xed0 | stack - 0xee8 | x14 | x24 | x25 | x9
  void *v48; // x19 | x23 | x3
  long *v49; // stack - 0xb8 | stack - 0xee8 | stack - 0xf00 | x19 | x20 | x21 | x25 | x28
  unsigned char v50; // w23
  long v51; // x0 | x23 | x27
  long v52; // x23 | x27
  long *v53; // x25 | x8
  char v54; // wzr
  char v55 [16]; // d0 | q0 | stack - 0x1010 | stack - 0xf10
  char v56 [16]; // d0 | q0 | q1 | ram 0x1099441e0 | stack - 0x1030 | stack - 0xf00 | stack - 0xf1c
  char v57 [16]; // d0 | q0 | q1 | q2 | ram 0x1099441f0 | stack - 0x1040 | stack - 0xf0c
  char v58 [16]; // d0 | q0
  char v59 [16]; // d0 | q0
  long v60; // d0 | x16 | x22 | x8
  long v61; // d0 | x0 | x9
  unsigned long v62; // d0
  unsigned long v63; // d0
  unsigned long v64; // d0 | stack - 0xfe0 | x12 | x23 | x8 | x9
  unsigned long v65; // q0
  unsigned long v66; // d1
  unsigned long v67; // q1
  char v68 [12]; // w1:x0
  unsigned long v69; // d0 | stack - 0x1010
  unsigned long v70; // q0 | stack - 0x1008
  unsigned long *v71; // stack - 0xf20 | stack - 0xfa0 | x0 | x10 | x22
  unsigned long v72; // stack - 0xf88 | x8
  unsigned long v73; // stack - 0xf10 | stack - 0xf70 | x8
  unsigned long v74; // stack - 0xf58 | x8
  unsigned long v75; // q0 | stack - 0xf48
  unsigned long *v76; // stack - 0xf08 | stack - 0xf30 | x8 | x9
  unsigned int v77; // stack - 0xf1c
  unsigned int v78; // stack - 0xf0c
  unsigned long *v79; // q0 | stack - 0xf08 | stack - 0xf20 | x0 | x10 | x22 | x8
  unsigned int v80; // stack - 0xb8 | stack - 0xf00 | w10
  unsigned int v81; // stack - 0xb4 | stack - 0xefc
  unsigned long v82; // q0 | stack - 0xb0 | stack - 0xee0 | stack - 0xef8 | stack - 0xf48 | x23
  long *v83; // stack - 0xa8 | stack - 0xed8 | stack - 0xef0 | x21
  long *v84; // stack - 0xa0 | stack - 0xb8 | stack - 0xed0 | stack - 0xee8 | stack - 0xf00 | x19 | x24
  unsigned long v85; // stack - 0xb0 | stack - 0xee0 | stack - 0xef8 | x23
  long *v86; // stack - 0xa8 | stack - 0xed8 | stack - 0xef0 | x21
  long *v87; // stack - 0xa0 | stack - 0xed0 | stack - 0xee8 | x24
  unsigned short v88; // stack - 0x98 | stack - 0xec8 | stack - 0xee0 | w20
  unsigned long v89; // stack - 0xeb0 | stack - 0xf88 | x8
  unsigned long *v90; // stack - 0xea8 | stack - 0xf20 | x0 | x10 | x22
  char v91; // stack - 0xe8f
  long *v92; // stack - 0xdf0 | x0 | x27
  char v93 [16]; // q0 | stack - 0xb58 | stack - 0xf68
  unsigned long v94; // stack - 0xb48 | stack - 0xf58 | x8
  char v95; // stack - 0xb3c
  char v96 [14]; // stack - 0xc6
  unsigned int v97; // stack - 0xb4 | stack - 0xefc
  unsigned long v98; // stack - 0xb0 | stack - 0xee0 | stack - 0xef8 | x23
  long *v99; // stack - 0xa0 | stack - 0xed0 | stack - 0xee8 | x24
  unsigned short v100; // stack - 0x98 | stack - 0xec8 | stack - 0xee0 | w20
  long *v101; // q0 | stack - 0x88
  
  v49 = (long *)*a0;
  v48 = (void *)v49[0xa7];
  v1 = &((char *)v48)[0x10];
  if (*v1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)v48 + 0x10,a1,0xffffffff);
    v50 = ((unsigned char *)v48)[0x20];
    if (*v1 != '\x01') goto label_1060c9da0;
    *v1 = v54;
    v27 = v38;
label_1060c9308:
    if (v50 & 1) goto label_1060c930c;
label_1060c9dc0:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("client clock actor id should be a UUIDhistory deltas must contain at least one payloadhistory delta serialization failedcoalescible unsaved delta existsbuffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x26,0x1099467d8);
    v27 = v40;
    a0 = v45;
label_1060c9dd8:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)v48 + 0x10,v27,0xffffffff);
    if (((void **)v48)[3] <= a3) goto label_1060c9e00;
label_1060c9334:
    v1 = &((char *)v48)[0x10];
    v2 = *v1;
    if (v2 == '\x01')
      *v1 = v54;
  }
  else {
    *v1 = '\x01';
    v50 = ((unsigned char *)v48)[0x20];
    if (*v1 == '\x01') {
      *v1 = v54;
      v27 = a1;
      goto label_1060c9308;
    }
label_1060c9da0:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)v48 + 0x10,0);
    v27 = v39;
    v48 = a3;
    if (!(v50 & 1)) goto label_1060c9dc0;
label_1060c930c:
    v48 = (void *)v49[0xa7];
    if (*(char *)((long)v48 + 0x10)) goto label_1060c9dd8;
    *(char *)((long)v48 + 0x10) = '\x01';
    if (a3 < ((void **)v48)[3]) goto label_1060c9334;
label_1060c9e00:
    ((long *)v48)[3] = (long)a3 + 1;
    v1 = &((char *)v48)[0x10];
    v2 = *v1;
    if (v2 == '\x01')
      *v1 = v54;
  }
  if (v2 != '\x01')
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
  v27 = (unsigned long *)__RNvMs10_NtCs3D23YHuNlAj_7deltadb6clientNtB6_13TimelineCache3get(&a0[6],a1,a2);
  if (v27)
    return v27;
  v28 = __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client12history_sync(a0,a1);
  __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(&v12,v28 + 0x228,*(unsigned long *)(v28 + 0x238));
  __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(&v13,v28 + 0x240,*(unsigned long *)(v28 + 0x250));
  __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(v14,v28 + 0x240,*(unsigned long *)(v28 + 0x250));
  __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(&v15);
  if (a5 != '\x01') // branch-flip
    v29 = __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels25timeline_reset_generation(v28 + 0x10,a2);
  else {
    v29 = __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels25add_timeline_subscription(v28 + 0x10,a2);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v30 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8);
  if (v30) { // branch-flip
    *v30 = 0xffffffffffffffff;
    v30[0xb] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
    if (!v31) goto label_1060c9e3c;
    *v31 = 1;
    v31[1] = 1;
    v31[2] = (long)v30;
    v31[3] = (long)v30;
    *(char (*)[16])&v31[4] = dat_10774e610;
    v31[6] = 0;
    v31[8] = 0;
    v26 = *v31;
    *v31 = v26 + 1;
    if (v26 < 0) {
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))(); // jump-as-call, return-dupe
      return v27;
    }
    v17 = 0;
    __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history27NewerSerializedVersionErrorEEB1l_(&v16,&v17);
    *(unsigned int *)&v7[8] = v19;
    *(unsigned long *)v7 = (unsigned long)v18;
    *(unsigned int *)&v7[0xc] = v78;
    v64 = CONCAT44(v77,v16);
    v76 = v79;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x860,8);
    if (!v32) goto label_1060c9e48;
    *(unsigned long *)&v55[8] = 1;
    *(unsigned long *)v55 = 1;
    *v32 = *(unsigned __int128 *)v55;
    *(unsigned long *)v32[1] = 1;
    *(unsigned long *)&v32[0x85][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1c0,8);
    if (!v33) goto label_1060c9e54;
    *(unsigned long *)&v56[8] = 1;
    *(unsigned long *)v56 = 1;
    *v33 = *(unsigned __int128 *)v56;
    *(unsigned long *)v33[1] = 1;
    *(unsigned long *)&v33[0x1b][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8);
    if (!v34) goto label_1060c9e60;
    *(unsigned long *)&v57[8] = 1;
    *(unsigned long *)v57 = 1;
    *v34 = *(unsigned __int128 *)v57;
    *(unsigned long *)v34[1] = 1;
    *(unsigned long *)&v34[0xd][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x5c0,8);
    if (!v35) goto label_1060c9e6c;
    *(unsigned long *)&v58[8] = 1;
    *(unsigned long *)v58 = 1;
    *v35 = *(unsigned __int128 *)v58;
    *(unsigned long *)v35[1] = 1;
    *(unsigned long *)&v35[0x5b][8] = 0;
    v68 = __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor3now(&v49[0x5c]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
    if (!v36) goto label_1060c9e78;
    *(unsigned long *)&v59[8] = 1;
    *(unsigned long *)v59 = 1;
    *v36 = *(unsigned __int128 *)v59;
    *(unsigned long *)v36[1] = 0;
    *(unsigned long *)&v36[1][8] = 0;
    *(long *)v36[2] = SUB128(v68,0);
    *(int *)&v36[2][8] = SUB124(v68,8);
    v26 = *v49;
    *v49 = v26 + 1;
    if ((v26 < 0) || (v26 = *(long *)v49[0xa8], *(long *)v49[0xa8] = v26 + 1, v26 < 0)) {
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
      return v27;
    }
    v46 = v49[0xa8];
    v47 = (long *)a0[1];
    v4 = *(unsigned short *)&a0[5];
    v26 = *v47;
    *v47 = v26 + 1;
    if (v26 < 0) {
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
      return v27;
    }
    *(unsigned __int128 *)v55 = *(char (*)[16])&a0[2];
    v26 = *(long *)a0[3];
    *(long *)a0[3] = v26 + 1;
    if (v26 < 0) {
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
      return v27;
    }
    v42 = a0[4];
    v27 = (unsigned long *)a0[8];
    v3 = (unsigned long *)a0[9];
    v41 = *v27;
    *v27 = v41 + 1;
    if ((0xffffffffffffffff <= v41) || (v41 = *v3, *v3 = v41 + 1, 0xffffffffffffffff <= v41)) {
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
      return v27;
    }
    __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&v16);
    v41 = CONCAT44(v77,v16);
    __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&v18);
    v26 = *v18;
    *v18 = v26 + -1;
    LORelease();
    if (v26 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&v18);
    }
    v26 = *(long *)CONCAT44(v78,v19);
    *(long *)CONCAT44(v78,v19) = v26 + -1;
    LORelease();
    if (v26 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&v19);
    }
    memcpy(&v57,&dat_1099441f0,0x10);
    memcpy(&v56,&dat_1099441e0,0x10);
    v19 = SUB164(dat_1099441e0,0xc);
    v18 = SUB168(dat_1099441e0,4);
    v77 = SUB164(dat_1099441e0,0);
    v80 = SUB164(dat_1099441f0,0xc);
    v79 = SUB168(dat_1099441f0,4);
    v78 = SUB164(dat_1099441f0,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v37 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4c0,8);
    if (!v37) goto label_1060c9e84;
    *v37 = 1;
    v37[1] = 1;
    v43 = &v37[2];
    *v43 = 0;
    v37[3] = 0;
    v37[4] = 8;
    v37[5] = 0;
    v37[6] = 0;
    v37[7] = 8;
    v37[8] = 0;
    v37[9] = 0;
    v37[10] = 8;
    v37[0xb] = 0;
    v37[0xc] = 0;
    v37[0xd] = 8;
    v37[0xe] = 0;
    v37[0xf] = 0;
    v37[0x10] = 8;
    v37[0x11] = 0;
    v37[0x12] = 0;
    v37[0x13] = 8;
    v37[0x14] = 0;
    v65 = ((unsigned long *)*a2)[1];
    v66 = *(unsigned long *)a2[1];
    v67 = *(unsigned long *)&a2[1][8];
    v37[0x15] = *(unsigned long *)*a2;
    v37[0x16] = v65;
    v37[0x17] = v66;
    v37[0x18] = v67;
    *(char *)&v37[0x1a] = 2;
    *(unsigned short *)&v37[0x28] = 0x100;
    *(unsigned short *)&v37[0x2a] = 0x100;
    *(char *)&v37[0x2d] = 0xff;
    v37[0x48] = v64;
    v37[0x49] = *(unsigned long *)v7;
    v37[0x4a] = *(unsigned long *)&v7[8];
    v37[0x4b] = (unsigned long)v76;
    v37[0x4c] = (unsigned long)v35;
    v37[0x4d] = (unsigned long)v33;
    v37[0x4e] = (unsigned long)v34;
    v37[0x4f] = (unsigned long)v32;
    v37[0x54] = 0;
    *(unsigned int *)&v37[0x55] = 0;
    ((unsigned int *)v37)[0xb3] = v80;
    *(unsigned long *)((long)v37 + 0x2ac) = CONCAT44(v77,v16);
    *(long **)((long)v37 + 0x2b4) = v18;
    *(unsigned long *)((long)v37 + 700) = CONCAT44(v78,v19);
    *(unsigned long **)((long)v37 + 0x2c4) = v79;
    *(char (*)[16])&v37[0x5a] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x5c] = *(unsigned __int128 *)v57;
    *(char (*)[16])&v37[0x5e] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x60] = *(unsigned __int128 *)v57;
    *(char (*)[16])&v37[0x62] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[100] = *(unsigned __int128 *)v57;
    *(char (*)[16])&v37[0x66] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x68] = *(unsigned __int128 *)v57;
    *(char (*)[16])&v37[0x6a] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x6c] = *(unsigned __int128 *)v57;
    *(char (*)[16])&v37[0x6e] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x70] = *(unsigned __int128 *)v57;
    v37[0x72] = (unsigned long)v36;
    *(char (*)[16])&v37[0x73] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x75] = *(unsigned __int128 *)v57;
    *(char (*)[16])&v37[0x77] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x79] = *(unsigned __int128 *)v57;
    v37[0x7b] = (unsigned long)v49;
    v37[0x7c] = v46;
    v37[0x7d] = (unsigned long)v47;
    v69 = SUB168(*(unsigned __int128 *)v55,0);
    v70 = SUB168(*(unsigned __int128 *)v55,8);
    v37[0x7e] = v69;
    v37[0x7f] = v70;
    v37[0x80] = v42;
    *(unsigned short *)&v37[0x81] = v4;
    v37[0x82] = (unsigned long)v27;
    v37[0x83] = (unsigned long)v3;
    *(char (*)[16])&v37[0x86] = *(unsigned __int128 *)v57;
    *(char (*)[16])&v37[0x84] = *(unsigned __int128 *)v56;
    v37[0x88] = v41;
    v37[0x89] = 0;
    v37[0x8b] = v28;
    v28 = a1[1];
    v37[0x8c] = *a1;
    v37[0x8d] = v28;
    v37[0x8e] = 0;
    *(char (*)[16])&v37[0x8f] = *(unsigned __int128 *)v56;
    *(char (*)[16])&v37[0x91] = *(unsigned __int128 *)v57;
    v37[0x93] = v15;
    v37[0x94] = v75;
    v37[0x95] = v29;
    v37[0x96] = (unsigned long)v31;
    *(unsigned int *)&v37[0x97] = a4;
    ((bool *)v37)[0x4bc] = a5 == '\x01';
    ((char *)v37)[0x4bd] = a5;
    memcpy(&v93,&v14,0x10);
    v92 = v31;
    v94 = v74;
    v95 = 0;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB1a_8Timeline9sync_loop0EB1c_(&v17,&a0[1],&v16,0x109946280);
    if (*v43) goto label_1060c9e90;
    v37[2] = 0xffffffffffffffff;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor4TaskuEECs3D23YHuNlAj_7deltadb(&v37[0x28]);
    *(unsigned int *)&v9[4] = v97;
    *(unsigned int *)v9 = v17;
    *(unsigned long *)&v9[8] = v98;
    *(char (*)[16])&v37[0x28] = *(unsigned __int128 *)v9;
    v29 = v37[1];
    v64 = v37[2];
    v28 = v64 + 1;
    v37[1] = v29 + 1;
    v37[2] = v28;
    if (0xffffffffffffffff <= v29) {
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
      return v27;
    }
    v29 = *v37;
    if (v29) { // branch-flip
      *v37 = v29 + 1;
      if (0xffffffffffffffff <= v29) {
        v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
        return v27;
      }
      if (0x7fffffffffffffff <= v28) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109946898); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v37[2] = v64 + 2;
      v4 = *(unsigned short *)&v37[0x81];
      v49 = (long *)v37[0x7d];
      v26 = *v49;
      *v49 = v26 + 1;
      if (v26 < 0) {
        v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
        return v27;
      }
      v28 = v37[0x7e];
      v31 = (long *)v37[0x7f];
      v26 = *v31;
      *v31 = v26 + 1;
      if (v26 < 0) {
        v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
        return v27;
      }
      v47 = (long *)v37[0x80];
      v97 = (unsigned int)((unsigned long)v49 >> 0x20);
      v11 = v97;
      v17 = SUB84(v49,0);
      v10 = v17;
      v37[2] = v37[2] - 1;
      v77 = (unsigned int)((unsigned long)v37 >> 0x20);
      v16 = SUB84(v37,0);
      v29 = *v37;
      *v37 = v29 - 1;
      v98 = v28;
      v23 = v31;
      v99 = v47;
      v100 = v4;
      if (!(v29 - 1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&v16);
      v29 = v37[1];
      v37[1] = v29 + 1;
      if (((0xffffffffffffffff <= v29) || (v26 = *v49, *v49 = v26 + 1, v26 < 0)) || (v26 = *v31, *v31 = v26 + 1, v26 < 0)) {
        v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
        return v27;
      }
      v18 = v24;
      v77 = (unsigned int)((unsigned long)v13 >> 0x20);
      v16 = SUB84(v13,0);
      v78 = (unsigned int)((unsigned long)v73 >> 0x20);
      v19 = (unsigned int)v73;
      v79 = v37;
      v85 = CONCAT62(SUB86(v85,2),v4);
      v87 = (long *)((unsigned long)v87 & 0xffffffffffffff00);
      v80 = v10;
      v81 = v11;
      v82 = v28;
      v83 = v31;
      v84 = v47;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB1a_8Timeline25spawn_timeline_watch_task0EB1c_(&v20,&v17,&v16,0x1099468b0);
      v26 = *v49;
      *v49 = v26 + 1;
      if ((v26 < 0) || (v26 = *v31, *v31 = v26 + 1, v26 < 0)) {
        v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
        return v27;
      }
      v81 = (unsigned int)(v15 >> 0x20);
      v80 = (unsigned int)v15;
      v82 = v75;
      *(unsigned long *)&v6[8] = (unsigned long)v25;
      *(unsigned long *)v6 = (unsigned long)v12;
      v89 = v72;
      v90 = v37;
      v91 = 0;
      v84 = v49;
      v85 = v28;
      v86 = v31;
      v87 = v47;
      v88 = v4;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB1a_8Timeline25spawn_timeline_watch_tasks_0EB1c_(v21,&v17,&v16,0x1099468c8);
      v26 = *v49;
      *v49 = v26 + 1;
      if ((v26 < 0) || (v26 = *v31, *v31 = v26 + 1, v26 < 0)) {
        v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
        return v27;
      }
      v77 = (unsigned int)((unsigned long)v20 >> 0x20);
      v16 = (unsigned int)v20;
      v18 = v101;
      v79 = SUB168(*(unsigned __int128 *)v21[0],8);
      v78 = SUB164(*(unsigned __int128 *)v21[0],4);
      v19 = SUB164(*(unsigned __int128 *)v21[0],0);
      v85 = CONCAT62(SUB86(v85,2),v4);
      v6[8] = 0;
      v80 = v10;
      v81 = v11;
      v82 = v28;
      v83 = v31;
      v84 = v47;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB1a_8Timeline25spawn_timeline_watch_tasks0_0EB1c_(&v22,&v17,&v16,0x1099468e0);
      v26 = *v49;
      *v49 = v26 + -1;
      LORelease();
      if (v26 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&v17);
      }
      v26 = *v23;
      *v23 = v26 + -1;
      LORelease();
      if (v26 != 1) goto label_1060c9ae0;
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&v23);
      v28 = *v43;
    }
    else {
      v22 = 0x100;
      __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiverINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtB1O_6client19TimelineResetSignalINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENtNtNtB37_3ops4drop4Drop4dropB1O_(&v13);
      v26 = *v13;
      *v13 = v26 + -1;
      LORelease();
      if (v26 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtB2j_6client19TimelineResetSignalINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB2j_(&v13);
      }
      v26 = *v24;
      *v24 = v26 + -1;
      LORelease();
      if (v26 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&v24);
      }
      __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiverINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyNtNtBU_9allocator12ArcAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1V_(&v12);
      v26 = *v12;
      *v12 = v26 + -1;
      LORelease();
      if (v26 != 1) { // branch-flip
        v26 = *v25;
        *v25 = v26 + -1;
        LORelease();
        if (v26 != 1) goto label_1060c9ad0;
label_1060c9d30:
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
        v28 = v37[1] - 1;
        v37[1] = v28;
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyNtNtB1p_9allocator12ArcAllocatorEEE9drop_slowB2q_(&v12);
        v26 = *v25;
        *v25 = v26 + -1;
        LORelease();
        if (v26 == 1) goto label_1060c9d30;
label_1060c9ad0:
        v28 = v37[1] - 1;
        v37[1] = v28;
      }
      if (v28) { // branch-flip
label_1060c9ae0:
        v28 = *v43;
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,0x4c0,8);
        v28 = *v43;
      }
    }
    if (v28) {
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109946298);
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
      return v27;
    }
    *v43 = 0xffffffffffffffff;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor4TaskuEECs3D23YHuNlAj_7deltadb(&v37[0x2a]);
    memcpy(&v8[2],&v96,0xe);
    *(unsigned short *)v8 = v22;
    *(char (*)[16])&v37[0x2a] = *(unsigned __int128 *)v8;
    *v43 = *v43 + 1;
    v26 = a0[6];
    if (!*(long *)(v26 + 0x10)) {
      v49 = *(long **)(long *)(v26 + 0x18);
      *(unsigned long *)(v26 + 0x10) = 0xffffffffffffffff;
      v51 = *(long *)(v26 + 0x30);
      if (v51) {
        v29 = *(unsigned long *)(v26 + 0x20);
        v47 = &v49[1];
        v60 = *v49;
        v28 = CONCAT17(-(0 <= v60),CONCAT16(-('\0' <= (char)((unsigned long)v60 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v60 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v60 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v60 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v60 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v60 >> 8)),-('\0' <= (char)v60)))))))) & 0x8080808080808080;
        v60 = *(long *)(v26 + 0x28);
        v71 = v37;
        v31 = v49;
        v52 = v51;
        do {
          while (!v28) {
            v53 = &v47[1];
            v61 = *v47;
            v31 = &v31[-0x38];
            v28 = CONCAT17(-(0 <= v61),CONCAT16(-('\0' <= (char)((unsigned long)v61 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v61 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v61 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v61 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v61 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v61 >> 8)),-('\0' <= (char)v61)))))))) & 0x8080808080808080;
            v47 = v53;
          }
          v64 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
          v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
          v53 = &v31[-(int)((unsigned long)LZCOUNT(v64 >> 0x20 | v64 << 0x20) >> 3) * 7L];
          if (((long *)v53[-1] == (long *)0xffffffffffffffff) || (!*(long *)v53[-1])) {
            v61 = ((long)v49 - (long)v53 >> 3) * 0x6db6db6db6db6db7;
            v30 = (unsigned long *)((long)v49 + (v61 - 8U & v29));
            v62 = *v30;
            v63 = *(unsigned long *)((long)v49 + v61);
            v64 = CONCAT17(-((char)((unsigned long)v63 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v63 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v63 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v63 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v63 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v63 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v63 >> 8) == '\xff'),-((char)v63 == '\xff'))))))));
            v64 = (v64 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v64 & 0x5555555555555555) << 1;
            v64 = (v64 & 0xcccccccccccccccc) >> 2 | (v64 & 0x3333333333333333) << 2;
            v64 = (v64 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v64 & 0xf0f0f0f0f0f0f0f) << 4;
            v64 = (v64 & 0xff00ff00ff00ff00) >> 8 | (v64 & 0xff00ff00ff00ff) << 8;
            v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
            if (8 <= ((unsigned long)LZCOUNT(v64 >> 0x20 | v64 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v62 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v62 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v62 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v62 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v62 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v62 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v62 >> 8) == '\xff'),-((char)v62 == '\xff'))))))))) >> 3)) // branch-flip
              v44 = 0x80;
            else {
              v60 += 1;
              *(long *)(v26 + 0x28) = v60;
              v44 = 0xff;
            }
            ((char *)v49)[v61] = v44;
            *(char *)&v30[1] = v44;
            v51 -= 1;
            *(long *)(v26 + 0x30) = v51;
            v61 = v53[-1];
            if ((v61 != -1) && (v5 = *(long *)(v61 + 8) + -1, *(long *)(v61 + 8) = v5, !v5)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,0x4c0,8);
              v37 = v71;
            }
          }
          v28 = v28 - 1 & v28;
          v52 -= 1;
        } while (v52);
      }
      v18 = (long *)a1[1];
      v77 = (unsigned int)(*a1 >> 0x20);
      v16 = (unsigned int)*a1;
      *(unsigned __int128 *)v55 = *a2;
      *(unsigned __int128 *)v56 = a2[1];
      v79 = SUB168(*(unsigned __int128 *)v55,8);
      v78 = SUB164(*(unsigned __int128 *)v55,4);
      v19 = SUB164(*(unsigned __int128 *)v55,0);
      v82 = SUB168(*(unsigned __int128 *)v56,8);
      v81 = SUB164(*(unsigned __int128 *)v56,4);
      v80 = SUB164(*(unsigned __int128 *)v56,0);
      v28 = v37[1];
      v37[1] = v28 + 1;
      if (v28 != 0xffffffffffffffff) {
        v51 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBS_5delta10TimelineIdEINtNtCshxvaOLs88l5_5alloc2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtBS_6client8TimelineEEINtNtB2y_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBS_((long *)(v26 + 0x18),&v16,v37);
        if (((unsigned long)(v51 - 1U) <= 0xfffffffffffffffd) && (v60 = *(long *)(v51 + 8) + -1, *(long *)(v51 + 8) = v60, !v60))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,0x4c0,8);
        *(long *)(v26 + 0x10) = *(long *)(v26 + 0x10) + 1;
        return v37;
      }
      v27 = (unsigned long *)(*(void *)SoftwareBreakpoint(1,0x1060c9d74))();
      return v27;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
label_1060c9e3c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
label_1060c9e48:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x860);
label_1060c9e54:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1c0);
label_1060c9e60:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
label_1060c9e6c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x5c0);
label_1060c9e78:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
label_1060c9e84:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4c0);
label_1060c9e90:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1099462b0);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109946200);
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109946898);
}

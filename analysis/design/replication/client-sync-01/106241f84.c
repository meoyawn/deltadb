// Generated c pseudocode; not original source.
// Address: 0x106241f84; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client32perform_history_remote_full_sync0B9_(long *a0,char (*a1)[16],void *a2)
{
  char (*v1)[16]; // x10 | x8 | x9
  unsigned char v2; // w8
  char v3 [16]; // q1 | q2
  char v4 [16]; // q0 | stack - 0x1a0 | stack - 0xd4 | stack - 0xd8
  char v5 [16]; // d1 | q0 | q1 | ram 0x1091c3760 | stack - 0x1f0 | stack - 0xe8 | stack - 0xf0 | w8 | x19 | x21 | x22 | x24 | x8
  unsigned long v6; // stack - 0x188 | x11
  unsigned long *v7; // stack - 0x180 | x10
  unsigned long *v8 [2]; // stack - 0x100
  char v9 [17]; // stack - 0x71
  char v10 [16]; // d0 | d1 | q0 | q1 | stack - 0x150
  void *v11; // stack - 0x1c0 | stack - 0xe0 | stack - 0xe8 | x22
  long v12; // tmp_ldxn | x0 | x10 | x21 | x24 | x8 | x9
  char v13; // w10 | w8
  unsigned long v14; // stack - 0xc0 | x22 | x27 | x8 | x9
  unsigned long v15; // x8
  void *v16; // pc | stack - 0xe0 | x23 | x24 | x8
  long *v17; // x8
  long v18; // x9
  void *v19; // stack - 0x1d8 | stack - 0xe0 | x19 | x2
  unsigned long *v20; // x19
  unsigned int v21; // stack - 0x1f0 | w21
  unsigned long *v22; // x21
  void *v23; // stack - 0x138 | stack - 0x1c0 | stack - 0xe0 | stack - 0xe8 | x0 | x22
  void *v24; // x23
  long v25; // x23
  long v26; // x24
  unsigned long v27; // d0 | q0 | x10 | x11 | x24
  unsigned long v28; // x24
  void *v29; // x24
  long v30; // x25
  long v31; // tmp_ldxn | x1 | x11 | x25 | x26
  unsigned long v32; // x0 | x22 | x23 | x27
  long v33; // x27 | x28
  unsigned long v34; // q0 | x28
  char v35 [12]; // w1:x0
  char v36 [16]; // q0 | ram 0x1091c3760 | stack - 0x1f0 | w21
  unsigned long v37; // stack - 0x1b8
  void *v38; // stack - 0x1b0 | stack - 0xe0 | x11
  unsigned int v39; // stack - 0x108 | stack - 0x1a8 | w8
  undefined3 v40; // stack - 0x104 | stack - 0x1a4
  void *v41; // stack - 0x178
  unsigned long *v42; // stack - 0x170 | x10
  void *v43; // stack - 0x168
  char (*v44)[16]; // stack - 0x160 | x8
  void *v45; // stack - 0x158
  char *v46; // stack - 0x140 | x8
  void *v47; // stack - 0x138 | stack - 0x1c0 | stack - 0xe0 | stack - 0xe8 | x22
  char v48 [16]; // q0 | stack - 0x130
  char v49 [16]; // q1 | stack - 0x120
  unsigned int v50; // stack - 0x108 | stack - 0x110 | w8
  undefined3 v51; // stack - 0x10c
  unsigned int v52; // stack - 0x108 | stack - 0x110 | stack - 0x1a8 | w8
  undefined3 v53; // stack - 0x104 | stack - 0x10c | stack - 0x1a4
  void *v54; // d0 | ram 0x106fe7060 | stack - 0xe0 | x11 | x19 | x22 | x24
  unsigned int v55; // stack - 0xd8 | w21
  unsigned int v56; // stack - 0x10d | stack - 0xd4 | w8
  char *v57; // stack - 0xd0
  unsigned long v58; // d0 | ram 0x106fe70d0 | stack - 0xc8
  unsigned long v59; // q0 | ram 0x106fe70d8 | stack - 0xc0 | x9
  unsigned long v60; // stack - 0xb8
  unsigned long v61; // stack - 0xb0
  unsigned long v62; // d0 | ram 0x1092199b0 | ram 0x1092199b8 | stack - 0xa8
  unsigned long v63; // stack - 0xa0
  unsigned long **v64; // stack - 0x98 | x9
  unsigned long **v65; // stack - 0x90 | x8
  unsigned long v66; // stack - 0x88
  
  v21 = (unsigned int)v22;
  v2 = a1[0x1ce][1];
  v14 = v2;
  if (v2) { // branch-flip
    if (v2 == 3) {
      v2 = a1[0x10][1];
      if (3 < v2) {
        if (v2 == 4) goto label_1062423d0;
        goto label_10624247c;
      }
      if (!v2) {
        v19 = *(void **)&a1[1][8];
        v13 = a1[0x10][0];
        v17 = *(long **)a1[5];
        v12 = *(long *)&a1[5][8];
        goto label_1062421d0;
      }
      if (v2 == 3) goto label_106242268;
      __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x10994ae00);
      v14 = v15;
      goto label_106241ff0;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x10994ab48);
  }
  else {
label_106241ff0:
    *(unsigned long *)a1[0x1c8] = *(unsigned long *)a1[0x1cc];
    v27 = *(unsigned long *)&a1[0x1c4][8];
    *(unsigned long *)a1[0x1c6] = *(unsigned long *)a1[0x1c4];
    *(unsigned long *)&a1[0x1c6][8] = v27;
    v27 = *(unsigned long *)&a1[0x1c2][8];
    *(unsigned long *)a1[0x1c0] = *(unsigned long *)a1[0x1c2];
    *(unsigned long *)&a1[0x1c0][8] = v27;
    v27 = *(unsigned long *)&a1[0x1c3][8];
    *(unsigned long *)a1[0x1c1] = *(unsigned long *)a1[0x1c3];
    *(unsigned long *)&a1[0x1c1][8] = v27;
    v27 = *(unsigned long *)a1[0x1cd];
    *(unsigned long *)&a1[0x1c8][8] = *(unsigned long *)&a1[0x1cc][8];
    *(unsigned long *)a1[0x1c9] = v27;
    *(unsigned long *)&a1[0x1c9][8] = *(unsigned long *)&a1[0x1cd][8];
    a1[0x1ce][0] = a1[0x1ce][2];
    v27 = *(unsigned long *)&a1[0x1c5][8];
    *(unsigned long *)a1[0x1c7] = *(unsigned long *)a1[0x1c5];
    *(unsigned long *)&a1[0x1c7][8] = v27;
    a1[0x1ca] = dat_1073976b0;
    a1[0x1cb][0] = 0;
    if (v14 & 1) goto label_106242760;
  }
  while( true ) {
    v21 = (unsigned int)v22;
    v14 = *(unsigned long *)a1[0x1ca];
    if (*(unsigned long *)&a1[0x1ca][8] < v14) break;
    if (*(unsigned long *)&a1[0x1ca][8] <= v14) // branch-flip
      a1[0x1cb][0] = 1;
    else {
      *(unsigned long *)a1[0x1ca] = v14 + 1;
    }
    v27 = 0;
    v34 = 0;
    v32 = 0;
    *(unsigned long *)&a1[0x1cb][8] = v14;
    v19 = *(void **)a1[0x1c8];
    *(unsigned __int128 *)v10 = a1[0x1c6];
    v14 = *(unsigned long *)&a1[0x1c0][8];
    v24 = &dat_10921eb40;
    if (v14) {
      if (v14 + 1 >> 0x3b) { // branch-flip
label_106242120:
        v32 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility17capacity_overflow(1);
label_106242128:
        v24 = NULL;
      }
      else {
        v28 = (v14 + 1) * 0x20;
        v32 = v28 + v14 + 9;
        if ((CARRY8(v28,v14 + 9)) || (0x7ffffffffffffff8 < v32)) goto label_106242120;
        v12 = 8;
        if (v32) {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v32,8);
          if (v12) goto label_106242114;
          v32 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility9alloc_err(1,8,v32);
          goto label_106242128;
        }
label_106242114:
        v24 = (void *)(v12 + v28);
        v32 = v14;
      }
      v29 = *(void **)a1[0x1c0];
      memcpy(v24,v29,v32 + 9);
      memcpy((void *)((long)v24 + ~v32 * 0x20),(void *)((long)v29 + ~v14 * 0x20),v32 * 0x20 + 0x20);
      v27 = *(unsigned long *)&a1[0x1c1][8];
      v34 = *(unsigned long *)a1[0x1c1];
    }
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdIBw_NtNtBK_7history14HistoryVersionEEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBK_(v5,&a1[0x1c8][8]);
    v13 = a1[0x1ce][0];
    v17 = *(long **)a1[0x1c7];
    v12 = v18;
    if (v17) {
      v12 = *(long *)&a1[0x1c7][8];
      v31 = *v17;
      *v17 = v31 + 1;
      if (v31 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x1062429a8))(); // jump-as-call
        return;
      }
    }
    v11 = (void *)*(unsigned long *)v5;
    v37 = (unsigned long)*(unsigned long *)&v5[8];
    v38 = v54;
    *(char (**)[16])*a1 = *(unsigned long *)v5;
    *(void **)&(*a1)[8] = *(unsigned long *)&v5[8];
    *(void **)a1[1] = v54;
    *(void **)&a1[1][8] = v19;
    *(void **)a1[2] = v24;
    *(unsigned long *)&a1[2][8] = v32;
    *(unsigned long *)a1[3] = v34;
    *(unsigned long *)&a1[3][8] = v27;
    *(unsigned long *)a1[4] = *(unsigned long *)v10;
    *(unsigned long *)&a1[4][8] = *(unsigned long *)&v10[8];
    *(long **)a1[5] = v17;
    *(long *)&a1[5][8] = v12;
    a1[0x10][0] = v13;
    a1[0x10][1] = 0;
label_1062421d0:
    *(unsigned __int128 *)v3 = a1[3];
    v27 = *(unsigned long *)&a1[4][8];
    *(unsigned long *)&a1[6][8] = *(unsigned long *)a1[4];
    *(unsigned long *)a1[7] = v27;
    v27 = *(unsigned long *)&a1[2][8];
    *(unsigned long *)&a1[7][8] = *(unsigned long *)a1[2];
    *(unsigned long *)a1[8] = v27;
    *(unsigned short *)&a1[0x10][3] = 0x100;
    *(void **)a1[6] = v19;
    a1[0x10][5] = 1;
    *(char (*)[16])&a1[8][8] = *(unsigned __int128 *)v3;
    *(char (*)[16])&a1[9][8] = *a1;
    v27 = *(unsigned long *)a1[1];
    a1[0x10][2] = v13;
    *(unsigned long *)&a1[10][8] = v27;
    *(long **)a1[0xb] = v17;
    *(long *)&a1[0xb][8] = v12;
    if (v17) {
      *(unsigned long *)v5 = (char (*)[16])0x2;
      (**(void **)(v12 + 0x28))((long)v17 + (*(long *)(v12 + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10,v5);
    }
    v35 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    *(long *)a1[0xc] = SUB128(v35,0);
    *(int *)&a1[0xc][8] = SUB124(v35,8);
    *(long *)&a1[0x10][8] = **(long **)a1[6] + 0x10;
    a1[0x11] = *(char (*)[16])&a1[6][8];
    a1[0x13][8] = 0;
label_106242268:
    __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client35fetch_remote_history_timeline_heads0B9_(v5,&a1[0x10][8],a2);
    if (*(unsigned int *)v5 & 1) {
      v13 = 3;
label_106242904:
      a1[0x10][1] = v13;
      *a0 = -2;
      v13 = 3;
      goto label_106242918;
    }
    v23 = v54;
    v22 = (unsigned long *)*(unsigned long *)&v5[8];
    *(unsigned int *)&v4[4] = v56;
    *(unsigned int *)v4 = v55;
    *(unsigned long *)&v4[8] = (unsigned long)v57;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBJ_6Client35fetch_remote_history_timeline_heads0EBL_(&a1[0x10][8]);
    if (v22) { // branch-flip
      a1[0x10][3] = 1;
      *(unsigned long **)a1[0xd] = v22;
      *(void **)&a1[0xd][8] = v23;
      a1[0xe] = *(unsigned __int128 *)v4;
      v35 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&a1[0xc]);
      *(long *)a1[0xf] = SUB128(v35,0);
      *(int *)&a1[0xf][8] = SUB124(v35,8);
      v14 = 3;
      if (!SUB128(v35,0))
        v14 = 4;
      if (v14 <= dat_109a3e0f8) {
        v6 = *(unsigned long *)&a1[0xe][8];
        v7 = (unsigned long *)&a1[6][8];
        v42 = &v6;
        v41 = __RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v43 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v45 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
        v8[0] = NULL;
        v60 = 0x109217c4b;
        v61 = 0xf;
        v64 = &v7;
        v63 = 0x10943c23b;
        *(unsigned __int128 *)v5 = ZEXT816(0x109217c4b) << 0x40;
        v54 = dat_106fe7060;
        v56 = (unsigned int)((unsigned long)dat_106fe7068 >> 0x20);
        v55 = (unsigned int)dat_106fe7068;
        v57 = "crates/deltadb/src/client.rs";
        v58 = 0x1c;
        v62 = dat_1092199b0;
        v65 = v8;
        v66 = 0x10994cbb0;
        v44 = &a1[0xf];
        v59 = v14;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v9,v5);
      }
      if (a1[0x10][2] & 1) {
        v27 = *(unsigned long *)a1[6];
        *(unsigned __int128 *)v48 = *(char (*)[16])&a1[6][8];
        v1 = NULL;
        if (*(long *)a1[0xb])
          v1 = &a1[0xb];
        *(unsigned long *)&v3[8] = (unsigned long)v47;
        *(unsigned long *)v3 = (unsigned long)v46;
        *(unsigned long *)a1[0x11] = *(unsigned long *)v10;
        *(unsigned long *)&a1[0x11][8] = *(unsigned long *)&v10[8];
        a1[0x12] = *(unsigned __int128 *)v3;
        a1[0x13] = *(unsigned __int128 *)v48;
        a1[0x14] = *(unsigned __int128 *)v49;
        *(char (**)[16])a1[0x15] = v1;
        *(unsigned long *)&a1[0x18][8] = v27;
        *(char (**)[16])a1[0x19] = &a1[0xd];
        a1[0x19][10] = 0;
label_1062423d0:
        __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client49push_outgoing_history_deltas_with_remote_versions0B9_(v5,&a1[0x11],a2);
        v19 = (void *)*(unsigned long *)v5;
        if (*(unsigned long *)v5 == (char (*)[16])0xfffffffffffffffe) {
          v13 = 4;
          goto label_106242904;
        }
        v16 = v54;
        v23 = *(unsigned long *)&v5[8];
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBJ_6Client49push_outgoing_history_deltas_with_remote_versions0EBL_(&a1[0x11]);
        if (v19 != (void *)0xffffffffffffffff) {
          v13 = a1[0x10][2];
          goto label_106242418;
        }
label_106242518:
        if (a1[0x10][3] & 1)
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBT_7history14HistoryVersionEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(&a1[0xd]);
        goto label_106242528;
      }
      v13 = 0;
      v19 = NULL;
      v16 = NULL;
      v23 = (void *)0x8;
label_106242418:
      v12 = *(long *)a1[0xb];
      v27 = *(unsigned long *)a1[6];
      a1[0x10][5] = 0;
      *(unsigned short *)&a1[0x10][3] = 0;
      v1 = NULL;
      if (v12)
        v1 = &a1[0xb];
      *(unsigned long *)a1[0x11] = *(unsigned long *)&a1[9][8];
      *(unsigned long *)&a1[0x11][8] = *(unsigned long *)a1[10];
      *(unsigned long *)a1[0x12] = *(unsigned long *)&a1[10][8];
      *(void **)&a1[0x12][8] = v19;
      *(void **)a1[0x13] = v23;
      *(void **)&a1[0x13][8] = v16;
      *(unsigned long *)a1[0x14] = v27;
      v27 = *(unsigned long *)a1[8];
      *(unsigned long *)&a1[0x14][8] = *(unsigned long *)&a1[7][8];
      *(unsigned long *)a1[0x15] = v27;
      v27 = *(unsigned long *)a1[9];
      *(unsigned long *)&a1[0x15][8] = *(unsigned long *)&a1[8][8];
      *(unsigned long *)a1[0x16] = v27;
      v27 = *(unsigned long *)a1[0xd];
      v34 = *(unsigned long *)&a1[0xd][8];
      *(char (*)[16])&a1[0x17][8] = a1[0xe];
      *(unsigned long *)&a1[0x16][8] = v27;
      *(unsigned long *)a1[0x17] = v34;
      *(char (*)[16])&a1[0x18][8] = *(char (*)[16])&a1[6][8];
      *(char (**)[16])&a1[0x19][8] = v1;
      a1[0xd0][8] = v13;
      a1[0xd0][9] = 0;
label_10624247c:
      __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client30sync_history_with_remote_inner0B9_(v5,&a1[0x11],a2);
      v26 = (long)*(unsigned long *)v5;
      if (*(unsigned long *)v5 == (char (*)[16])0xfffffffffffffffe) {
        v13 = 5;
        goto label_106242904;
      }
      v19 = v54;
      v23 = *(unsigned long *)&v5[8];
      v22 = (unsigned long *)(unsigned long)(unsigned char)v55;
      v21 = v55 & 0xff;
      v51 = (undefined3)((unsigned int)v56 >> 8);
      v50._0_3_ = (undefined3)(v55 >> 8);
      ((char *)&v50)[3] = (char)v56;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBJ_6Client30sync_history_with_remote_inner0EBL_(&a1[0x11]);
      if (v26 == -1) goto label_106242518;
      v53 = v51;
      v52 = v50;
      v17 = *(long **)a1[0xb];
      a1[0x10][3] = 0;
      if (v17) {
        v12 = *v17;
        *v17 = v12 + -1;
        LORelease();
        if (v12 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&a1[0xb]);
        }
      }
      *(unsigned short *)&a1[0x10][4] = 0;
      a1[0x10][1] = 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBJ_6Client40perform_history_remote_full_sync_attempt0EBL_(a1);
      if (v26 != -1) goto label_106242798;
    }
    else {
label_106242528:
      v17 = *(long **)a1[0xb];
      a1[0x10][3] = 0;
      if (v17) {
        v12 = *v17;
        *v17 = v12 + -1;
        LORelease();
        if (v12 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&a1[0xb]);
        }
      }
      if (a1[0x10][4] & 1) {
        v19 = *(void **)&a1[10][8];
        if (v19) {
          v16 = NULL;
          v12 = *(long *)a1[10];
          do {
            v33 = v12 + (long)v16 * 0x38;
            v31 = *(long *)(v33 + 0x30);
            if (v31) {
              v22 = (unsigned long *)(*(long *)(v33 + 0x28) + 0x20);
              do {
                if (2 <= *v22)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22[-4],*v22 << 5,8);
                v22 = &v22[5];
                v31 -= 1;
              } while (v31);
            }
            if (*(long *)(v33 + 0x20))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v33 + 0x28),*(long *)(v33 + 0x20) * 0x28,8);
            v16 = &v16[1];
          } while (v16 != v19);
        }
        if (*(long *)&a1[9][8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[10],*(long *)&a1[9][8] * 0x38,8);
      }
      a1[0x10][4] = 0;
      if (((a1[0x10][5] & 1) && (v12 = *(long *)a1[8], v12)) && (v31 = v12 * 0x21 + 0x29, v31))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)&a1[7][8] + v12 * -0x20 + -0x20,v31,8);
      a1[0x10][5] = 0;
      v26 = -1;
      a1[0x10][1] = 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBJ_6Client40perform_history_remote_full_sync_attempt0EBL_(a1);
    }
    v21 = (unsigned int)v22;
    v16 = *(void **)(*(long *)v23 + 0x20);
    memcpy(&v36,&dat_1091c3760,0x10);
    memcpy(&v5,&dat_1091c3760,0x10);
    if ((!(*v16)(v23,v5)) || (3 <= *(unsigned long *)&a1[0x1cb][8])) goto label_106242778;
    v11 = v23;
    if (3 <= dat_109a3e0f8) {
      v46 = &a1[0x1cb][8];
      *(unsigned long *)&v10[8] = (unsigned long)__RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
      *(unsigned long *)v10 = (unsigned long)&a1[0x1c6];
      v47 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v7 = NULL;
      v61 = 0xf;
      v64 = (unsigned long **)v10;
      v63 = 0x10943c025;
      *(unsigned __int128 *)v5 = ZEXT816(0x109217c4b) << 0x40;
      v54 = dat_106fe7060;
      v56 = (unsigned int)((unsigned long)dat_106fe7068 >> 0x20);
      v55 = (unsigned int)dat_106fe7068;
      v60 = 0x109217c4b;
      v57 = "crates/deltadb/src/client.rs";
      v58 = dat_106fe70d0;
      v59 = dat_106fe70d8;
      v62 = dat_1092199b8;
      v65 = &v7;
      v66 = 0x10994cbb0;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v9,v5);
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v11);
    if (a1[0x1cb][0] & 1) goto label_106242760;
  }
label_106242760:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109218852,0xa9,0x10994ab60);
label_106242778:
  v16 = *(void **)(*(long *)v23 + 0x20);
  memcpy(&v5,&v36,0x10);
  if ((*v16)(v23,v5)) { // branch-flip
    *(char (**)[16])v5 = &a1[0x1c6];
    *(void **)&v5[8] = __RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v54 = (void *)0x107dc8808;
    v56 = 1;
    v55 = 0x6d3c274;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v10,0x10943bff4,v5);
    *(unsigned long *)v5 = (char (*)[16])0xffffffffffffffff;
    v47 = v23;
    v23 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v10,v5);
    v17 = *(long **)a1[0x1c7];
    v19 = a2;
  }
  else {
label_106242798:
    *(unsigned int *)v36 = v21;
    v17 = *(long **)a1[0x1c7];
    v39 = v52;
    v40 = v53;
  }
  if (v17) {
    v12 = *v17;
    *v17 = v12 + -1;
    LORelease();
    if (v12 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&a1[0x1c7]);
    }
  }
  v12 = *(long *)&a1[0x1c9][8];
  if (v12) {
    v31 = 0;
    v33 = *(long *)a1[0x1c9];
    do {
      v30 = v33 + v31 * 0x38;
      v25 = *(long *)(v30 + 0x30);
      if (v25) {
        v20 = (unsigned long *)(*(long *)(v30 + 0x28) + 0x20);
        do {
          if (2 <= *v20)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20[-4],*v20 << 5,8);
          v20 = &v20[5];
          v25 -= 1;
        } while (v25);
      }
      if (*(long *)(v30 + 0x20))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v30 + 0x28),*(long *)(v30 + 0x20) * 0x28,8);
      v31 += 1;
    } while (v31 != v12);
  }
  if (*(long *)&a1[0x1c8][8])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[0x1c9],*(long *)&a1[0x1c8][8] * 0x38,8);
  v12 = *(long *)&a1[0x1c0][8];
  if ((v12) && (v31 = v12 * 0x21 + 0x29, v31))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)a1[0x1c0] + v12 * -0x20 + -0x20,v31,8);
  *a0 = v26;
  a0[1] = (long)v23;
  a0[2] = (long)v19;
  *(char *)&a0[3] = v36[0];
  *(unsigned int *)((long)a0 + 0x19) = v39;
  ((unsigned int *)a0)[7] = CONCAT31(v40,((char *)&v39)[3]);
  v13 = 1;
label_106242918:
  a1[0x1ce][1] = v13;
  return;
}

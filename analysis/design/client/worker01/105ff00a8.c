// Generated c pseudocode; not original source.
// Address: 0x105ff00a8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNCNCINvNtCshe69um9x0vu_9scheduler8executor13box_dedicatedNCNvNtCs3D23YHuNlAj_7deltadb7storage24spawn_transaction_workers_0NCBW_0E00B10_(char (*a0)[16],unsigned long a1)
{
  long *v1; // x8
  unsigned int v2; // w22
  bool v3; // w23
  char v4; // tmp_ldwn | w8
  undefined8 v5; // q0 | ram 0x109940030 | stack - 0x3a0 | stack - 0x3a8 | stack - 0xe0 | x0 | x22 | x26
  unsigned char v6; // w8
  char v7 [16]; // q1 | ram 0x109940038 | ram 0x109940040 | stack - 0x230 | stack - 0x250 | stack - 0x2b0 | stack - 0x308 | stack - 0x330 | stack - 0x358 | x22
  char v8 [16]; // q0 | stack - 0x408
  char v9 [16]; // q1 | stack - 0x3f8 | stack - 0x400
  char v10 [16]; // d0 | q0 | stack - 0x170 | stack - 0x1b0 | x8
  char v11 [16]; // stack - 0x168 | x0 | x23
  char v12 [16]; // stack - 0xe8 | x1:x0
  undefined8 v13; // d1 | ram 0x109940038 | stack - 0x3a0 | x23
  undefined8 v14; // q1 | ram 0x109940040 | stack - 0x398 | x28
  char **v15; // stack - 0x390 | stack - 0x558 | x25
  int v16; // stack - 0x378 | w27
  char v17 [16]; // q1 | stack - 0x3b0 | stack - 0xf0 | w8 | x1 | x21 | x22 | x26 | x8
  char v18 [16]; // q0 | q1 | stack - 0xf0 | w8 | x21 | x8
  char v19 [16]; // d0 | q0 | q1 | ram 0x10776b730 | ram 0x10776b738 | stack - 0xd8 | stack - 0xe0 | x22 | x8
  char v20 [320]; // stack - 0x550
  char v21 [17]; // stack - 0x71
  long *v22; // stack - 0x380 | stack - 0x3e8 | x21
  long v23; // stack - 0x1d8 | x8 | x9
  long v24; // stack - 0x178 | x8 | x9
  char *v25; // stack - 0x268 | x21 | x28 | x8
  long v26; // d0 | stack - 0x1b0 | x21 | x22 | x8
  long v27; // stack - 0x198 | x21 | x22
  long *v28; // stack - 0x180 | x1 | x8
  long *v29; // stack - 0x188 | x0 | x8
  unsigned long v30; // stack - 0x3c0 | x0
  char (*v31)[16]; // stack - 0x388 | stack - 0x3f0 | x24
  long v32; // stack - 0x3d8 | x0 | x8
  unsigned long v33; // stack - 0x3c8 | x9
  long v34; // stack - 0x160 | x0
  char (**v35)[16]; // stack - 0x150 | x8
  unsigned long v36 [2]; // stack - 0x100
  char v37 [16]; // q0 | stack - 0x170
  char v38 [32]; // stack - 0x1d0
  long *v39; // stack - 0x298 | x8
  char v40 [16]; // q0 | stack - 0x3a0 | stack - 0xe0 | x22 | x23 | x28
  char (*v41)[16]; // stack - 0x410
  long v42; // d0 | stack - 0x198 | stack - 0x1b0 | stack - 0x328 | stack - 0x350 | tmp_ldxn | x1 | x11 | x21 | x22 | x8 | x9
  unsigned long v43; // stack - 0x168 | stack - 0x2e8 | tmp_ldxn | x0 | x1 | x10 | x11 | x23 | x26 | x8 | x9
  unsigned long *v44; // stack - 0x190 | stack - 0x1a8 | x0 | x21 | x22 | x26
  undefined8 v45; // d0 | ram 0x109940028 | stack - 0x338 | stack - 0x360 | stack - 0x3a8 | stack - 0x3b0 | stack - 0xe8 | x0 | x20 | x21 | x22
  char v46 [16]; // x1:x0
  unsigned long v47; // x1
  unsigned long v48; // x1
  unsigned long v49; // x1
  unsigned long v50; // x1
  unsigned long v51; // x1
  unsigned long v52; // x1
  unsigned long v53; // x1
  unsigned long v54; // x1
  unsigned long v55; // x1
  unsigned long v56; // x1
  unsigned long v57; // x1
  long *v58; // stack - 0x288 | stack - 0x378 | x0 | x10 | x23 | x25 | x8
  long *v59; // stack - 0x298 | x25 | x8
  void *v60; // pc | x8
  unsigned long v61; // x10 | x12 | x8 | x9
  char *v62; // stack - 0x268 | x0 | x21 | x8
  long v63; // x9
  long v64; // x10
  unsigned long v65; // x13 | x9
  char v66; // stack - 0x277 | stack - 0x280 | w20 | w25 | w27 | w8
  char (*v67)[16]; // stack - 0x388 | x21 | x24
  long *v68; // stack - 0x180 | stack - 0x188 | stack - 0x290 | stack - 0x380 | x0 | x1 | x20 | x21 | x22 | x23 | x8 | x9
  long v69; // d0 | tmp_ldxn | x20 | x22 | x8
  bool v70; // w23
  char v71; // wzr
  undefined7 v72; // xzr
  char v73 [12]; // w1:x0
  long v74; // stack - 0x3a8 | stack - 0x408 | x26
  unsigned long v75; // stack - 0x3a0 | stack - 0x400 | x23
  unsigned long v76; // stack - 0x398 | stack - 0x3f8 | x28
  int v77; // stack - 0x378 | stack - 0x3e0 | w27
  unsigned int v78; // stack - 0x3d0 | w1
  unsigned int v79; // stack - 0x3b8 | w1
  char **v80; // stack - 0x390 | stack - 0x558 | x25
  char (*v81)[16]; // q0 | stack - 0x388 | stack - 0xc8 | x11 | x24
  long *v82; // d1 | stack - 0x290 | stack - 0x380 | stack - 0xc0 | x21 | x9
  long *v83; // q1 | stack - 0x288 | stack - 0x378 | stack - 0xb8 | w27 | x10
  long **v84; // stack - 0x370 | stack - 0xb0 | x8
  char v85 [16]; // q0 | ram 0x109940028 | ram 0x109940030 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | stack - 0x318 | stack - 0x340 | stack - 0x368 | x21 | x23 | x25 | x9
  unsigned long v86; // stack - 0x348
  char v87 [16]; // q0 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | stack - 0x318 | stack - 0x340 | stack - 0x368 | x21 | x23 | x25 | x9
  char v88 [16]; // q1 | stack - 0x230 | stack - 0x250 | stack - 0x2b0 | stack - 0x308 | stack - 0x330 | stack - 0x358 | x22
  unsigned long v89; // stack - 0x320
  char v90 [16]; // q0 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | stack - 0x318 | stack - 0x340 | stack - 0x368 | x9
  char v91 [16]; // q1 | stack - 0x230 | stack - 0x250 | stack - 0x2b0 | stack - 0x308 | stack - 0x330 | stack - 0x358
  char v92 [16]; // q2 | ram 0x106fe7210 | stack - 0x2f8
  unsigned long v93; // stack - 0x2e8 | x1
  unsigned long v94; // stack - 0x2e0
  unsigned long v95; // stack - 0x2c8
  char v96 [16]; // q0 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | stack - 0x318 | stack - 0x340 | stack - 0x368 | x9
  char v97 [16]; // q1 | stack - 0x230 | stack - 0x250 | stack - 0x2b0 | stack - 0x308 | stack - 0x330 | stack - 0x358
  unsigned long v98; // stack - 0x2a0
  long *v99; // stack - 0x290 | stack - 0x380 | x9
  long *v100; // stack - 0x288 | stack - 0x378 | x10
  char v101; // stack - 0x277 | stack - 0x280 | w25
  char v102; // stack - 0x278
  char v103; // stack - 0x277 | stack - 0x280 | w25
  char v104 [16]; // d0 | q0 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | stack - 0x318 | stack - 0x340 | stack - 0x368 | x9
  char v105 [16]; // q1 | stack - 0x230 | stack - 0x250 | stack - 0x2b0 | stack - 0x308 | stack - 0x330 | stack - 0x358
  char v106 [16]; // q0 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | stack - 0x318 | stack - 0x340 | stack - 0x368 | x9
  char v107 [16]; // q1 | stack - 0x230 | stack - 0x250 | stack - 0x2b0 | stack - 0x308 | stack - 0x330 | stack - 0x358
  unsigned long *v108; // stack - 0x1a8 | x22 | x26
  unsigned long *v109; // stack - 0x190 | x21 | x22
  unsigned int v110; // stack - 0x158 | w1
  void *v111; // stack - 0x148
  long *v112; // stack - 0x140 | x8
  void *v113; // stack - 0x138
  unsigned long *v114; // stack - 0x130 | x10
  void *v115; // stack - 0x128
  long *v116; // stack - 0x120 | x8
  void *v117; // stack - 0x118
  unsigned long v118; // d0 | stack - 0x110 | stack - 0x260
  unsigned long v119; // q0 | stack - 0x108 | stack - 0x258
  char **v120; // d0 | stack - 0xd0 | x8 | x9
  char (*v121)[16]; // d0 | q0 | ram 0x1082be290 | stack - 0xc8 | x25
  long *v122; // d1 | q0 | ram 0x1082be298 | stack - 0xc0 | x9
  long *v123; // q1 | stack - 0xb8 | x10
  long **v124; // stack - 0xb0 | x8 | x9
  long **v125; // d0 | ram 0x109213820 | stack - 0xa8 | x10
  unsigned long v126; // stack - 0xa0
  char (***v127)[16]; // stack - 0x98 | x10
  unsigned long *v128; // stack - 0x90 | x8
  unsigned long v129; // stack - 0x88
  
  if (!a0[0x2a][8]) goto label_105ff0130;
  if (a0[0x2a][8] == '\x03') {
    v6 = a0[0x27][0];
    while (v6 <= 4) {
      if (v6 <= 2) {
        if (!v6) {
          *(unsigned short *)&a0[0x27][1] = 0x101;
          *(unsigned long *)a0[0x24] = *(unsigned long *)a0[0x1c];
          v14 = dat_109940040;
          v13 = dat_109940038;
          v5 = dat_109940030;
          v45 = dat_109940028;
          *(unsigned long *)a0[0x20] = dat_109940028;
          *(unsigned long *)&a0[0x20][8] = v5;
          *(unsigned long *)a0[0x21] = v13;
          *(unsigned long *)&a0[0x21][8] = v14;
          *(unsigned long *)a0[0x22] = v45;
          *(unsigned long *)&a0[0x22][8] = v5;
          *(unsigned long *)a0[0x23] = v13;
          *(unsigned long *)&a0[0x23][8] = v14;
          *(unsigned long *)a0[0x1f] = 0;
          *(unsigned long *)&a0[0x24][8] = 0;
          *(unsigned long *)a0[0x25] = 0;
          *(unsigned long *)&a0[0x25][8] = 0;
          *(unsigned long *)a0[0x26] = 0;
          goto label_105ff05bc;
        }
        goto label_105ff021c;
      }
      if (v6 == 3) goto label_105ff05c8;
      v68 = *(long **)a0[0x29];
      v67 = *(char (**)[16])&a0[0x29][8];
      if (*v68) goto label_105ff0694;
      if (*(long *)*v67) goto label_105ff06b8;
      __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(0x109212270,0x50,0x109940f90);
label_105ff0130:
      memcpy(v17,&a0[2][8],0x140);
      *(unsigned __int128 *)v18 = *a0;
      *(unsigned __int128 *)v19 = a0[1];
      v120 = *(char **)a0[2];
      v42 = *(long *)*(unsigned long *)v18;
      *(long *)*(unsigned long *)v18 = v42 + -1;
      LORelease();
      if (v42 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(v18);
      }
      v42 = *(long *)*(unsigned long *)v19;
      *(long *)*(unsigned long *)v19 = v42 + -1;
      LORelease();
      if (v42 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(v19);
      }
      memcpy(v20,v17,0x140);
      memcpy(&a0[0x16][8],v20,0x140);
      v6 = a0[0x27][0];
    }
    if (v6 != 5) { // branch-flip
      if (v6 == 6) goto label_105ff0228;
label_105ff0298:
      if ((__RINvXsr_Cs2o84c17iHwJ_13async_channelINtB6_9SendInneruENtCs3U2JsEDL6fX_23event_listener_strategy19EventListenerFuture18poll_with_strategyNtBT_11NonBlockingECs3D23YHuNlAj_7deltadb(&a0[0x28],v21,a1) & 0xff) != 2) {
        v68 = *(long **)&a0[0x28][8];
        if (v68) {
          __RNvXs0_NvCshVqfctqd8ce_14event_listener1__INtB7_13InnerListeneruINtNtCshxvaOLs88l5_5alloc4sync3ArcINtB7_5InneruEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v68);
          v58 = (long *)v68[6];
          v42 = *v58;
          *v58 = v42 + -1;
          LORelease();
          if (v42 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCshVqfctqd8ce_14event_listener5InneruEE9drop_slowCsknDSj2gI8Pz_4gpui(&v68[6]);
          }
          if ((*v68) && (*(char *)&v68[1] == '\x02')) {
            if (v68[2]) // branch-flip
              (**(void **)(v68[2] + 0x18))(v68[3]);
            else {
              v42 = *(long *)v68[3];
              *(long *)v68[3] = v42 + -1;
              LORelease();
              if (v42 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6ZByqZAfSof_7parking5InnerE9drop_slowCseGWjvoPCZLi_12futures_lite(&v68[3]);
              }
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,0x38,8);
        }
        v69 = *(long *)&a0[0x27][8];
        LOAcquire();
        v42 = *(long *)(v69 + 0x2a0);
        *(long *)(v69 + 0x2a0) = v42 + -1;
        LORelease();
        if (v42 == 1) {
          if (*(long *)(v69 + 0x80) != 2) { // branch-flip
            if (*(long *)(v69 + 0x80) == 1) {
              LOAcquire();
              v43 = *(unsigned long *)(v69 + 0x180);
              *(unsigned long *)(v69 + 0x180) = v43 | *(unsigned long *)(v69 + 0x208);
              LORelease();
              v43 = *(unsigned long *)(v69 + 0x208) & v43;
              goto label_105ff03a0;
            }
            LOAcquire();
            v43 = *(unsigned long *)(v69 + 0x88);
            *(unsigned long *)(v69 + 0x88) = v43 | 4;
            LORelease();
            if ((unsigned int)v43 >> 2 & 1) goto label_105ff03c4;
          }
          else {
            LOAcquire();
            v43 = *(unsigned long *)(v69 + 0x180);
            *(unsigned long *)(v69 + 0x180) = v43 | 1;
            LORelease();
            v43 &= 1;
label_105ff03a0:
            if (v43) goto label_105ff03c4;
          }
          __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x280);
          __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x288);
          __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x290);
          __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x298);
        }
label_105ff03c4:
        v42 = **(long **)&a0[0x27][8];
        **(long **)&a0[0x27][8] = v42 + -1;
        LORelease();
        if (v42 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCs2o84c17iHwJ_13async_channel7ChanneluEE9drop_slowCsknDSj2gI8Pz_4gpui(&a0[0x27][8]);
        }
        goto label_105ff03e0;
      }
      v66 = 7;
    }
    else {
      while( true ) {
        v2 = __RINvXss_Cs2o84c17iHwJ_13async_channelINtB6_9RecvInneruENtCs3U2JsEDL6fX_23event_listener_strategy19EventListenerFuture18poll_with_strategyNtBT_11NonBlockingECs3D23YHuNlAj_7deltadb(&a0[0x29][8],v21,a1) & 0xff;
        if (v2 == 2) break;
        v68 = *(long **)a0[0x2a];
        if (v68) {
          __RNvXs0_NvCshVqfctqd8ce_14event_listener1__INtB7_13InnerListeneruINtNtCshxvaOLs88l5_5alloc4sync3ArcINtB7_5InneruEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v68);
          v58 = (long *)v68[6];
          v42 = *v58;
          *v58 = v42 + -1;
          LORelease();
          if (v42 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCshVqfctqd8ce_14event_listener5InneruEE9drop_slowCsknDSj2gI8Pz_4gpui(&v68[6]);
          }
          if ((*v68) && (*(char *)&v68[1] == '\x02')) {
            if (v68[2]) // branch-flip
              (**(void **)(v68[2] + 0x18))(v68[3]);
            else {
              v42 = *(long *)v68[3];
              *(long *)v68[3] = v42 + -1;
              LORelease();
              if (v42 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6ZByqZAfSof_7parking5InnerE9drop_slowCseGWjvoPCZLi_12futures_lite(&v68[3]);
              }
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,0x38,8);
        }
        if (v2) {
label_105ff1228:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel8ReceiveruEECs3D23YHuNlAj_7deltadb(&a0[0x27][8]);
label_105ff1230:
          (**(void **)(*(long *)a0[0x1a] + 0x4f0))(v18,*(unsigned long *)&a0[0x19][8]);
          if (*(unsigned int *)v18 != -1) { // branch-flip
            v80 = (char **)v120;
            v81 = v121;
            v82 = v122;
            v83 = v123;
            v84 = v124;
            memcpy(&v17,&v18,0x10);
            memcpy(&v40,&v19,0x10);
            v35 = (char (**)[16])v17;
            v111 = __RNvXNtNtCs3D23YHuNlAj_7deltadb7storage5errorNtB2_11SqliteErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v25,0x1092123fd,&v35);
            if (4 <= (int)*(unsigned int *)v17) { // branch-flip
              if (4 <= (unsigned int)(*(unsigned int *)v17 - 4)) {
                if (*(unsigned int *)v17 == 8) goto label_105ff1324;
                if (*(unsigned int *)v17 == 9) goto label_105ff133c;
                __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((unsigned long)v17 | 8); // crossjump-dupe
              }
            }
            else if (2 <= (int)*(unsigned int *)v17) { // branch-flip
              if ((*(unsigned int *)v17 != 2) && (*(unsigned int *)v17 != 3)) goto label_105ff134c;
label_105ff1324:
              if (*(unsigned long *)&v17[8])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v40,*(unsigned long *)&v17[8],1);
            }
            else if (*(unsigned int *)v17) { // branch-flip
              if (*(unsigned int *)v17 == 1) goto label_105ff1324;
label_105ff134c:
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((unsigned long)v17 | 8);
            }
            else {
label_105ff133c:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite5error5ErrorECs3D23YHuNlAj_7deltadb((unsigned long)v17 | 8);
            }
            v118 = *(unsigned long *)v104;
            v119 = *(unsigned long *)&v104[8];
            v62 = v25;
          }
          else {
            v62 = (char *)0xffffffffffffffff;
          }
          *(char **)&a0[0x27][8] = v62;
          *(unsigned long *)a0[0x28] = v118;
          *(unsigned long *)&a0[0x28][8] = v119;
          *(char **)a0[0x29] = &a0[0x1b][8];
          *(unsigned long *)&a0[0x29][8] = 0;
          goto label_105ff0228;
        }
        v61 = *(unsigned long *)&a0[0x28][8];
        v43 = *(unsigned long *)a0[0x29];
label_105ff1154:
        if (v43 <= v61) goto label_105ff1228;
        *(unsigned long *)&a0[0x28][8] = v61 + 1;
        *(char **)&a0[0x29][8] = &a0[0x27][8];
        *(unsigned long *)a0[0x2a] = 0;
      }
      v66 = 5;
    }
label_105ff12bc:
    v45 = 0;
    a0[0x27][0] = v66;
    v66 = 3;
    goto label_105ff12d0;
  }
  __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109940ab0);
label_105ff021c:
  __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109941d60);
label_105ff0228:
  __RINvXsr_Cs2o84c17iHwJ_13async_channelINtB6_9SendInnerINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtCshxvaOLs88l5_5alloc6string6StringEENtCs3U2JsEDL6fX_23event_listener_strategy19EventListenerFuture18poll_with_strategyNtB28_11NonBlockingECs3D23YHuNlAj_7deltadb(v17,&a0[0x27][8],v21,a1);
  v45 = *(unsigned long *)v17;
  if ((char (*)[16])*(unsigned long *)v17 == (char (*)[16])0xfffffffffffffffd) {
    v66 = 6;
    goto label_105ff12bc;
  }
  v5 = *(unsigned long *)&v17[8];
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel4SendINtNtB4_6result6ResultuNtNtCshxvaOLs88l5_5alloc6string6StringEEECs3D23YHuNlAj_7deltadb(&a0[0x27][8]);
  if (1 <= (long)v45)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v45,1);
  v42 = *(long *)&a0[0x1e][8];
  if (v42) {
    a0[0x27][1] = 0;
    *(long *)&a0[0x27][8] = v42;
    *(char **)a0[0x28] = &a0[0x27][8];
    *(unsigned long *)&a0[0x28][8] = 0;
    a0[0x29][0] = 1;
    goto label_105ff0298;
  }
label_105ff03e0:
  __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState5evict(&a0[0x1f],0);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCsghpBqRFaYSg_4uuid4UuidNtNtNtCs3D23YHuNlAj_7deltadb7storage5state14WeakRootHandleEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1l_(&a0[0x20]);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage5state6NodeIdNtBR_14WeakNodeHandleEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBV_(&a0[0x22]);
  v68 = *(long **)&a0[0x24][8];
  if (v68) {
    v42 = *v68;
    *v68 = v42 + -1;
    LORelease();
    if (v42 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&a0[0x24][8]);
    }
  }
  v68 = *(long **)a0[0x25];
  if (v68) {
    v42 = *v68;
    *v68 = v42 + -1;
    LORelease();
    if (v42 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&a0[0x25]);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel8ReceiverINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEEB2b_(&a0[0x17][8]);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel8ReceiveruEECs3D23YHuNlAj_7deltadb(&a0[0x18][8]);
  v45 = *(unsigned long *)&a0[0x19][8];
  v44 = *(unsigned long **)a0[0x1a];
  if ((void *)*v44)
    (*(void *)*v44)(v45);
  if (v44[1])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v44[1],v44[2]);
  v42 = **(long **)&a0[0x1a][8];
  **(long **)&a0[0x1a][8] = v42 + -1;
  LORelease();
  if (v42 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb7storage15StorageCountersE9drop_slowBK_(&a0[0x1a][8]);
  }
  v68 = *(long **)&a0[0x1c][8];
  if (v68) {
    v42 = *v68;
    *v68 = v42 + -1;
    LORelease();
    if (v42 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockNtNtCs3D23YHuNlAj_7deltadb7storage26StorageInvalidationJournalEE9drop_slowB2h_(&a0[0x1c][8]);
    }
  }
  v42 = **(long **)a0[0x1b];
  **(long **)a0[0x1b] = v42 + -1;
  LORelease();
  if (v42 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicbEE9drop_slowCs8EAXO0pmA5V_6ignore(&a0[0x1b]);
  }
  v69 = *(long *)&a0[0x1b][8];
  LOAcquire();
  v42 = *(long *)(v69 + 0x2a0);
  *(long *)(v69 + 0x2a0) = v42 + -1;
  LORelease();
  if (v42 == 1) {
    if (*(long *)(v69 + 0x80) != 2) { // branch-flip
      if (*(long *)(v69 + 0x80) == 1) {
        LOAcquire();
        v43 = *(unsigned long *)(v69 + 0x180);
        *(unsigned long *)(v69 + 0x180) = v43 | *(unsigned long *)(v69 + 0x208);
        LORelease();
        v43 = *(unsigned long *)(v69 + 0x208) & v43;
        goto label_105ff0530;
      }
      LOAcquire();
      v43 = *(unsigned long *)(v69 + 0x88);
      *(unsigned long *)(v69 + 0x88) = v43 | 4;
      LORelease();
      if ((unsigned int)v43 >> 2 & 1) goto label_105ff0554;
    }
    else {
      LOAcquire();
      v43 = *(unsigned long *)(v69 + 0x180);
      *(unsigned long *)(v69 + 0x180) = v43 | 1;
      LORelease();
      v43 &= 1;
label_105ff0530:
      if (v43) goto label_105ff0554;
    }
    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x280);
    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x288);
    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x290);
    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(v69 + 0x298);
  }
label_105ff0554:
  v42 = **(long **)&a0[0x1b][8];
  **(long **)&a0[0x1b][8] = v42 + -1;
  LORelease();
  if (v42 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCs2o84c17iHwJ_13async_channel7ChannelINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtB7_6string6StringEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a0[0x1b][8]);
  }
  v66 = 1;
  a0[0x27][0] = 1;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvNtCs3D23YHuNlAj_7deltadb7storage24spawn_transaction_worker0EBH_(&a0[0x16][8]);
  v45 = 1;
label_105ff12d0:
  a0[0x2a][8] = v66;
  *(unsigned long *)&v46[8] = 0x109940ac8;
  *(unsigned long *)v46 = v45;
  return *(unsigned __int128 *)v46;
label_105ff06b8:
  do {
    if ((__RNvXs1_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future4fuseINtB5_4FuseINtCs2o84c17iHwJ_13async_channel4RecvuEENtNtNtCs8Mbv00yxnRz_4core6future6future6Future4pollCs3D23YHuNlAj_7deltadb(v67,a1) & 0xff) == 2) break;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future4fuse4FuseINtCs2o84c17iHwJ_13async_channel4RecvuEEECs3D23YHuNlAj_7deltadb(&a0[0x28]);
    v43 = v47;
label_105ff06d8:
    v68 = *(long **)&a0[0x27][8];
    if (v68) {
      *(char *)&v68[0x11] = 1;
      LOAcquire();
      v4 = *(char *)&v68[0xd];
      *(char *)&v68[0xd] = '\x01';
      LORelease();
      if (!v4) {
        v42 = v68[0xb];
        v68[0xb] = 0;
        *(char *)&v68[0xd] = v71;
        if (v42) {
          (**(void **)(v42 + 0x18))(v68[0xc],v43);
          v43 = v48;
        }
      }
      LOAcquire();
      v4 = *(char *)&v68[0x10];
      *(char *)&v68[0x10] = '\x01';
      LORelease();
      if (!v4) {
        v42 = v68[0xe];
        v68[0xe] = 0;
        *(char *)&v68[0x10] = v71;
        if (v42)
          (**(void **)(v42 + 8))(v68[0xf],v43);
      }
      v42 = *v68;
      *v68 = v42 + -1;
      LORelease();
      if (v42 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&a0[0x27][8]);
      }
    }
label_105ff05bc:
    *(char **)&a0[0x27][8] = &a0[0x17][8];
    *(unsigned long *)a0[0x28] = 0;
label_105ff05c8:
    v68 = (long *)&a0[0x27][8];
    *(unsigned __int128 *)v12 = __RINvXss_Cs2o84c17iHwJ_13async_channelINtB6_9RecvInnerINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEENtCs3U2JsEDL6fX_23event_listener_strategy19EventListenerFuture18poll_with_strategyNtB2B_11NonBlockingEB1K_(&a0[0x27][8],v21,a1);
    v42 = SUB168(*(unsigned __int128 *)v12,8);
    if (SUB168(*(unsigned __int128 *)v12,0) & 1) {
      v66 = 3;
      goto label_105ff12bc;
    }
    *(long *)&a0[0x26][8] = v42;
    v67 = &a0[0x28];
    v58 = *(long **)a0[0x28];
    if (v58) {
      __RNvXs0_NvCshVqfctqd8ce_14event_listener1__INtB7_13InnerListeneruINtNtCshxvaOLs88l5_5alloc4sync3ArcINtB7_5InneruEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v58);
      v59 = (long *)v58[6];
      v42 = *v59;
      *v59 = v42 + -1;
      LORelease();
      if (v42 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCshVqfctqd8ce_14event_listener5InneruEE9drop_slowCsknDSj2gI8Pz_4gpui(&v58[6]);
      }
      if ((*v58) && (*(char *)&v58[1] == '\x02')) {
        if (v58[2]) // branch-flip
          (**(void **)(v58[2] + 0x18))(v58[3]);
        else {
          v42 = *(long *)v58[3];
          *(long *)v58[3] = v42 + -1;
          LORelease();
          if (v42 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6ZByqZAfSof_7parking5InnerE9drop_slowCseGWjvoPCZLi_12futures_lite(&v58[3]);
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x38,8);
      v42 = *(long *)&a0[0x26][8];
    }
    if (!v42) {
      v42 = *(long *)a0[0x1d];
      if (v42) {
        v61 = 0;
        a0[0x27][2] = 0;
        *(long *)&a0[0x27][8] = v42;
        v43 = *(unsigned long *)a0[0x1e];
        *(unsigned long *)a0[0x28] = *(unsigned long *)&a0[0x1d][8];
        *(unsigned long *)&a0[0x28][8] = 0;
        *(unsigned long *)a0[0x29] = v43;
        goto label_105ff1154;
      }
      goto label_105ff1230;
    }
    *(long *)&a0[0x27][8] = v42;
    *(char **)a0[0x28] = &a0[0x18][8];
    *(unsigned long *)&a0[0x28][8] = 0;
    *(long **)a0[0x29] = v68;
    *(char (**)[16])&a0[0x29][8] = v67;
label_105ff0694:
    __RNvXs1_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future4fuseINtB5_4FuseINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEENtNtNtCs8Mbv00yxnRz_4core6future6future6Future4pollB22_(v17,v68,a1);
    v16 = (int)v83;
    if ((int)v83 != -3) {
      v68 = v82;
      v67 = v81;
      v15 = v80;
      v13 = *(unsigned long *)v40;
      v14 = *(unsigned long *)&v40[8];
      v45 = *(unsigned long *)v17;
      v5 = *(unsigned long *)&v17[8];
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future4fuse4FuseINtCs2o84c17iHwJ_13async_channel4RecvuEEECs3D23YHuNlAj_7deltadb(&a0[0x28]);
      if (v16 == -1) goto label_105ff0870;
      v43 = v49;
      if (v16 != -2) {
        v66 = 0;
        v41 = (char (*)[16])v45;
        v74 = v5;
        v75 = v13;
        v76 = v14;
        v31 = v67;
        v22 = v68;
        v77 = v16;
        if ((char (*)[16])v45) {
          v5 = *(unsigned long *)&a0[0x19][8];
          v60 = *(void **)(*(long *)a0[0x1a] + 0x4e8);
          v66 = 1;
          if ((*v60)(v5) & 1) {
            *(unsigned int *)v17 = 5;
            *(unsigned long *)&v12[8] = 0;
            *(unsigned long *)v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v17);
            *(unsigned __int128 *)v18 = *(unsigned __int128 *)v12 << 0x40;
            __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB12_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEE4sendCs3D23YHuNlAj_7deltadb(v17,v15,v18);
            __RNvMNtCs8Mbv00yxnRz_4core6resultINtB2_6ResultuIBv_INtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB4_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEE2okCs3D23YHuNlAj_7deltadb(v17);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7storage21QueuedTransactionWorkEBF_(&v41);
            v43 = v57;
            goto label_105ff06d8;
          }
        }
        v73 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&v22);
        v78 = SUB124(v73,8);
        v32 = SUB128(v73,0);
        v42 = *(long *)&a0[0x17][8];
        if (*(long *)(v42 + 0x80)) { // branch-flip
          if (*(long *)(v42 + 0x80) != 1) { // branch-flip
            do {
              v43 = *(unsigned long *)(v42 + 0x180);
            } while (*(unsigned long *)(v42 + 0x180) != v43);
            v65 = *(unsigned long *)(v42 + 0x100) & 0xfffffffffffffffe;
            v61 = (v43 & 0xfffffffffffffffe) + 2;
            if (~(unsigned int)v43 & 0x3e)
              v61 = v43 & 0xfffffffffffffffe;
            v43 = v65 + 2;
            if (~(unsigned int)*(unsigned long *)(v42 + 0x100) & 0x3e)
              v43 = v65;
            v61 -= v43 & 0xffffffffffffffc0;
            v33 = (v61 >> 1) - ((v43 >> 1 & 0x1f) + (v61 >> 6));
          }
          else {
            do {
              v43 = *(unsigned long *)(v42 + 0x180);
            } while (*(unsigned long *)(v42 + 0x180) != v43);
            v61 = *(unsigned long *)(v42 + 0x208) - 1;
            v65 = v61 & *(unsigned long *)(v42 + 0x100);
            v61 &= v43;
            v33 = v61 - v65;
            if (v65 > v61 || !v33) {
              if (v65 <= v61) {
                v33 = 0;
                if ((v43 & (*(unsigned long *)(v42 + 0x208) ^ 0xffffffffffffffff)) != *(unsigned long *)(v42 + 0x100))
                  v33 = *(unsigned long *)(v42 + 0x218);
              }
              else {
                v33 += *(long *)(v42 + 0x218);
              }
            }
          }
        }
        else {
          v33 = *(unsigned long *)(v42 + 0x88) >> 1 & 1;
        }
        v73 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
        v79 = SUB124(v73,8);
        v30 = SUB128(v73,0);
        v68 = *(long **)&a0[0x19][8];
        v58 = *(long **)a0[0x1a];
        v59 = *(long **)&a0[0x1a][8];
        v42 = *v59;
        *v59 = v42 + 1;
        if (v42 < 0) {
          v60 = (void *)SoftwareBreakpoint(1,0x105ff1154); // jump-as-call
          return (*v60)();
        }
        v81 = &a0[0x1f];
        *(unsigned long *)&v85[8] = dat_109940030;
        *(unsigned long *)v85 = dat_109940028;
        *(unsigned long *)&v7[8] = dat_109940040;
        *(unsigned long *)v7 = dat_109940038;
        v84 = NULL;
        v86 = 0;
        memcpy(&v92,&dat_106fe7210,0x10);
        v89 = 0;
        v93 = 0xfffffffffffffffe;
        v102 = 0;
        v95 = 0;
        *(unsigned __int128 *)v17 = ZEXT816(0);
        *(unsigned __int128 *)v40 = ZEXT816(8);
        v80 = NULL;
        v98 = 0;
        v1 = (long *)(*(long *)&a0[0x1a][8] + 0x10);
        *v1 = *v1 + 1;
        v82 = v68;
        v83 = v58;
        memcpy(&v87,&v85,0x10);
        memcpy(&v88,&v7,0x10);
        memcpy(&v90,&v85,0x10);
        memcpy(&v91,&v7,0x10);
        memcpy(&v96,&v85,0x10);
        memcpy(&v97,&v7,0x10);
        v39 = v59;
        v99 = v68;
        v100 = v58;
        v101 = v66;
        v103 = v66;
        v25 = v17;
        memcpy(&v104,&v85,0x10);
        memcpy(&v105,&v7,0x10);
        memcpy(&v106,&v85,0x10);
        memcpy(&v107,&v7,0x10);
        v68 = (long *)(*dat_1099fcd10)();
        *(unsigned long *)&v8[8] = v74;
        *(unsigned long *)v8 = (unsigned long)v41;
        *(unsigned long *)&v9[8] = v76;
        *(unsigned long *)v9 = v75;
        *(char (*)[16])(v64 + 0x98) = *(unsigned __int128 *)v8;
        *v68 = (long)v17;
        v121 = (char (*)[16])&v23;
        *(char (*)[16])(v64 + 0xa8) = *(unsigned __int128 *)v9;
        v23 = v63;
        v26 = 0;
        v27 = 0;
        v29 = NULL;
        v28 = NULL;
        v24 = 0;
        if (*(long *)&a0[0x1c][8])
          v24 = *(long *)&a0[0x1c][8] + 0x10;
        *(unsigned __int128 *)v19 = *(char (*)[16])&a0[0x19][8];
        *(unsigned long *)&v18[8] = (unsigned long)&v24;
        *(unsigned long *)v18 = (unsigned long)&a0[0x16][8];
        v120 = (char **)&v25;
        v122 = &v26;
        v123 = &v27;
        v124 = &v28;
        v125 = &v29;
        v43 = (**(void **)(*(long *)a0[0x1a] + 0x18))(*(unsigned long *)*(char (*)[16])&a0[0x19][8],v18,0x109941d78);
        v68 = v28;
        if (!v43) {
          v70 = 1;
          if (!(char (*)[16])v45) goto label_105ff0b68;
          v28 = NULL;
          if (v68) {
            if (!v29) goto label_105ff111c;
            __RNvMs3_NtCs3D23YHuNlAj_7deltadb7storageNtB5_26StorageInvalidationJournal7publish(&v29[1],v68);
          }
          v68 = v29;
          v29 = NULL;
          if (v68) {
            if (*v68 != 8) goto label_105ff1134;
            *v68 = CONCAT71(v72,v71);
          }
          __RNvMsh_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction15complete_commit(&v25);
          v42 = v27;
          v44 = v109;
          while( true ) {
            v27 = v42;
            v109 = v44;
            if (v42) {
              (*(void *)v44[3])(v42);
              v70 = 0;
              if (v44[1]) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v44[1],v44[2]);
                v70 = 0;
              }
            }
label_105ff0b68:
            v62 = v25;
            if (*(long *)&v25[0x20]) // branch-flip
              __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109941db8);
            else {
              *(unsigned long *)&v25[0x20] = 0xffffffffffffffff;
              __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState5evict(*(unsigned long *)&v25[0x28],*(unsigned long *)(*(long *)a0[0x1b] + 0x10));
              v42 = v26;
              *(long *)&v62[0x20] = *(long *)&v62[0x20] + 1;
              *(unsigned long *)&v10[8] = (unsigned long)v108;
              *(unsigned long *)v10 = v26;
              v26 = 0;
              if (v42) goto label_105ff0ba8;
            }
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x109212d9f,0x2e,0x109941dd0);
label_105ff111c:
            v68 = (long *)__RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x109212d76,0x29,0x109941da0);
label_105ff1134:
            __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v68,0);
            __RNvMsh_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction15complete_commit(&v25);
            v42 = v27;
            v44 = v109;
          }
        }
        v68 = v29;
        v29 = NULL;
        if (v68) { // branch-flip
          if (*v68 == 8) {
            *v68 = CONCAT71(v72,v71);
            goto label_105ff0a80;
          }
          __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v68,0);
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext8rollback(v25);
          v42 = v26;
          v44 = v108;
        }
        else {
label_105ff0a80:
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext8rollback(v25);
          v42 = v26;
          v44 = v108;
        }
        v26 = 0;
        v108 = v44;
        if (v42) {
          v26 = 0;
          v62 = (char *)__RNvYNCNKNvNtNtCs3D23YHuNlAj_7deltadb7storage5state11MAINTAIN_RC0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1a_6option6OptionQIB1P_INtNtB1a_4cell4CellbEEEEE9call_onceBc_(0);
          v66 = *v62;
          *v62 = 1;
          if ((void *)*v44)
            (*(void *)*v44)(v42);
          if (v44[1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v44[1],v44[2]);
          *(char *)__RNvYNCNKNvNtNtCs3D23YHuNlAj_7deltadb7storage5state11MAINTAIN_RC0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1a_6option6OptionQIB1P_INtNtB1a_4cell4CellbEEEEE9call_onceBc_(v18) = v66;
        }
        *(unsigned long *)&v11[8] = 0;
        *(unsigned long *)v11 = v43;
        *(unsigned __int128 *)v37 = *(unsigned __int128 *)v11 << 0x40;
        v70 = 1;
        goto label_105ff0bac;
      }
      goto label_105ff06d8;
    }
  } while (*(long *)*v67);
  v66 = 4;
  goto label_105ff12bc;
label_105ff0870:
  (**(void **)(v5 + 0x18))(v18,v45,*(unsigned long *)&a0[0x19][8],*(unsigned long *)a0[0x1a]);
  if (*(long *)(v5 + 8))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,*(long *)(v5 + 8),*(unsigned long *)(v5 + 0x10));
  __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB12_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEE4sendCs3D23YHuNlAj_7deltadb(v17,v13,v18);
  v43 = v50;
  if ((char (*)[16])*(unsigned long *)v17 == (char (*)[16])0x1) {
    v45 = *(unsigned long *)&v17[8];
    if (*(unsigned long *)&v17[8]) { // branch-flip
      v5 = *(unsigned long *)v40;
      if (*(void **)*(unsigned long *)v40)
        (**(void **)*(unsigned long *)v40)(*(unsigned long *)&v17[8]);
      v43 = 0;
      if (*(long *)(v5 + 8)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,*(long *)(v5 + 8),*(unsigned long *)(v5 + 0x10));
        v43 = v51;
      }
    }
    else {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v40);
      v43 = v56;
    }
  }
  goto label_105ff06d8;
label_105ff0ba8:
  memcpy(&v37,&v10,0x10);
label_105ff0bac:
  v73 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&v30);
  v110 = SUB124(v73,8);
  v34 = SUB128(v73,0);
  if ((v32 || v34) && (2 <= dat_109a3e0f8)) {
    v35 = &v31;
    v111 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtB8_5panic8location8LocationNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v112 = &v32;
    v113 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
    v114 = &v33;
    v115 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v116 = &v34;
    v117 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
    v36[0] = 0;
    v123 = &dat_109213810;
    v124 = (long **)0x10;
    v127 = &v35;
    v126 = 0x1094381e8;
    *(unsigned __int128 *)v18 = ZEXT816(0x109213810) << 0x40;
    *(unsigned long *)&v19[8] = dat_10776b738;
    *(unsigned long *)v19 = dat_10776b730;
    v120 = "crates/deltadb/src/storage.rs";
    v121 = dat_1082be290;
    v122 = dat_1082be298;
    v125 = dat_109213820;
    v128 = v36;
    v129 = 0x10994cbb0;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v21,v18);
  }
  __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB12_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEE4sendCs3D23YHuNlAj_7deltadb(v18,v15,v37);
  if (*(unsigned long *)v18) {
    v45 = *(unsigned long *)&v18[8];
    if (*(unsigned long *)&v18[8]) { // branch-flip
      v5 = *(unsigned long *)v19;
      if (*(void **)*(unsigned long *)v19)
        (**(void **)*(unsigned long *)v19)(*(unsigned long *)&v18[8]);
      if (*(long *)(v5 + 8))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,*(long *)(v5 + 8),*(unsigned long *)(v5 + 0x10));
    }
    else {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v19);
    }
  }
  if (v28) {
    v42 = *v28;
    *v28 = v42 + -1;
    LORelease();
    if (v42 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb7storage19StorageInvalidationE9drop_slowBK_(&v28);
    }
  }
  if (v29) {
    if (*v29 != 8) {
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v29,0);
      v42 = v27;
      v44 = v109;
      v3 = 0;
      if (v27)
        v3 = v70;
      goto label_105ff0d48;
    }
    *v29 = CONCAT71(v72,v71);
  }
  v42 = v27;
  v44 = v109;
  v3 = 0;
  if (v27)
    v3 = v70;
label_105ff0d48:
  v27 = v42;
  v109 = v44;
  if (v3) {
    if ((void *)*v44)
      (*(void *)*v44)(v42);
    if (v44[1])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v44[1],v44[2]);
  }
  v44 = v108;
  v42 = v26;
  if (v26) {
    if ((void *)*v108)
      (*(void *)*v108)(v26);
    if (v44[1])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v44[1],v44[2]);
  }
  if (v23)
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7storage21QueuedTransactionWorkEBF_(v38);
  *(unsigned long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) = 0;
  if ((*(unsigned long *)&v104[8]) && (v42 = *(unsigned long *)&v104[8] * 0x11 + 0x19, v42))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v104 + *(unsigned long *)&v104[8] * -0x10 + -0x10,v42,8);
  v42 = *(unsigned long *)&v106[8] * 0x11 + 0x19;
  if (*(unsigned long *)&v106[8] && v42)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v106 + *(unsigned long *)&v106[8] * -0x10 + -0x10,v42,8);
  v45 = *(unsigned long *)&v85[8];
  if (*(unsigned long *)&v85[8]) {
    if (*(unsigned long *)&v7[8]) {
      v58 = (long *)(*(unsigned long *)v85 + 8);
      v42 = *(long *)*(unsigned long *)v85;
      v43 = CONCAT17(-(0 <= v42),CONCAT16(-('\0' <= (char)((unsigned long)v42 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v42 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v42 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v42 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v42 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v42 >> 8)),-('\0' <= (char)v42)))))))) & 0x8080808080808080;
      v68 = (long *)*(unsigned long *)v85;
      v42 = *(unsigned long *)&v7[8];
      do {
        while (!v43) {
          v59 = &v58[1];
          v69 = *v58;
          v68 = &v68[-0x10];
          v43 = CONCAT17(-(0 <= v69),CONCAT16(-('\0' <= (char)((unsigned long)v69 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v69 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v69 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v69 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v69 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v69 >> 8)),-('\0' <= (char)v69)))))))) & 0x8080808080808080;
          v58 = v59;
        }
        v61 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
        v61 = (v61 & 0xffff0000ffff0000) >> 0x10 | (v61 & 0xffff0000ffff) << 0x10;
        v44 = (unsigned long *)((long)v68 + (LZCOUNT(v61 >> 0x20 | v61 << 0x20) & 0x78U) * -2 + -0x10);
        v59 = (long *)*v44;
        v69 = *v59;
        *v59 = v69 + -1;
        LORelease();
        if (v69 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(v44);
        }
        v43 = v43 - 1 & v43;
        v42 -= 1;
      } while (v42);
    }
    v42 = v45 * 0x11 + 0x19;
    if (v42)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v85 + v45 * -0x10 + -0x10,v42,8);
  }
  v45 = *(unsigned long *)&v87[8];
  if (*(unsigned long *)&v87[8]) {
    if (*(unsigned long *)&v88[8]) {
      v58 = (long *)(*(unsigned long *)v87 + 8);
      v42 = *(long *)*(unsigned long *)v87;
      v43 = CONCAT17(-(0 <= v42),CONCAT16(-('\0' <= (char)((unsigned long)v42 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v42 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v42 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v42 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v42 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v42 >> 8)),-('\0' <= (char)v42)))))))) & 0x8080808080808080;
      v68 = (long *)*(unsigned long *)v87;
      v42 = *(unsigned long *)&v88[8];
      do {
        while (!v43) {
          v59 = &v58[1];
          v69 = *v58;
          v68 = &v68[-8];
          v43 = CONCAT17(-(0 <= v69),CONCAT16(-('\0' <= (char)((unsigned long)v69 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v69 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v69 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v69 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v69 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v69 >> 8)),-('\0' <= (char)v69)))))))) & 0x8080808080808080;
          v58 = v59;
        }
        v61 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
        v61 = (v61 & 0xffff0000ffff0000) >> 0x10 | (v61 & 0xffff0000ffff) << 0x10;
        v44 = (unsigned long *)((long)v68 + (0xfffffffffffffff8 - (LZCOUNT(v61 >> 0x20 | v61 << 0x20) & 0x78U)));
        v59 = (long *)*v44;
        v69 = *v59;
        *v59 = v69 + -1;
        LORelease();
        if (v69 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v44);
        }
        v43 = v43 - 1 & v43;
        v42 -= 1;
      } while (v42);
    }
    v42 = v45 * 9 + 0x11;
    if (v42)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v87 + v45 * -8 + -8,v42,8);
  }
  if ((*(unsigned long *)&v90[8]) && (v42 = *(unsigned long *)&v90[8] * 0x11 + 0x19, v42))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v90 + *(unsigned long *)&v90[8] * -0x10 + -0x10,v42,8);
  v43 = v93;
  if ((v93 <= 0xfffffffffffffffd) && (v93)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v93,1);
    v43 = v52;
  }
  if (*(unsigned long *)&v96[8]) {
    v42 = *(unsigned long *)&v96[8] * 9 + 0x11;
    v43 = 0;
    if (v42) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v96 + *(unsigned long *)&v96[8] * -8 + -8,v42,8);
      v43 = v53;
    }
  }
  if (*(unsigned long *)&v17[8]) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v40,*(unsigned long *)&v17[8] * 0x38,8);
    v43 = v54;
  }
  v42 = *v39;
  *v39 = v42 + -1;
  LORelease();
  if (v42 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb7storage15StorageCountersE9drop_slowBK_(&v39);
    v43 = v55;
  }
  goto label_105ff06d8;
}

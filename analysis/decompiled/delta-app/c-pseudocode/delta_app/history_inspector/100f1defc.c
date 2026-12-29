// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::history_inspector::open_window
// Address: 0x100f1defc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app17history_inspector11open_window(char (*a0)[16],void *a1) // return-dupe x3
{
  unsigned int *v1; // x9
  unsigned int *v2; // x12
  unsigned long *v3; // x8 | x9
  int *v4; // x8
  bool v5; // tmp
  unsigned int v6; // w10
  char v7 [16]; // d2 | q2 | stack - 0x696c | stack - 0x6a58 | stack - 0x6b38 | stack - 0x6b40 | stack - 0x6b44
  char v8 [12]; // d1 | stack - 0x694c | stack - 0x6a38 | stack - 0x6b20 | stack - 0x6b24
  char v9 [16]; // q0 | q1 | q4 | ram 0x10780c300 | stack - 0x2368 | stack - 0x2380 | stack - 0x2b00 | stack - 0x6940 | stack - 0x6a21 | stack - 0x6a28 | stack - 0x6a30 | stack - 0x6b18 | stack - 0x6b70 | x1:x0
  char v10 [8]; // d0 | q0 | stack - 0x237c | stack - 0x2380 | stack - 0x2b00 | stack - 0x2c20 | w20 | w21 | w8 | x22 | x8
  char v11 [20]; // stack - 0x691c
  char v12; // stack - 0x68e0
  unsigned long v13 [2]; // stack - 0x69f0
  unsigned long v14; // stack - 0x4638 | stack - 0x4640 | stack - 0x68d8 | x0 | x22
  char v15 [32]; // stack - 0xe0
  char v16 [8]; // stack - 0x80
  long v17; // q1 | stack - 0x2368 | stack - 0x2ae8 | stack - 0x6998 | x9
  unsigned int v18 [2]; // stack - 0xc0
  unsigned int v19; // stack - 0x23a0 | w1
  unsigned long v20; // q0 | stack - 0x2378 | x0 | x21 | x22 | x8 | x9
  long v21; // tmp_ldxn | x0 | x22 | x8
  long v22; // tmp_ldxn | x8
  unsigned long v23; // stack - 0x2318 | x0 | x23
  void *v24; // x0 | x20
  char (*v25)[16]; // stack - 0x2378 | x0 | x20 | x8
  unsigned int *v26; // x12 | x9
  int v27; // stack - 0x237c | w20
  int v28; // stack - 0x2380 | w21
  unsigned long v29; // x21
  undefined8 v30; // stack - 0x2380 | x22
  unsigned int v31; // stack - 0x6b54
  unsigned int v32; // stack - 0x6b50
  unsigned int v33; // stack - 0x6b4c
  unsigned int v34; // stack - 0x6b48
  unsigned int v35; // stack - 0x6b44
  unsigned int v36; // stack - 0x6b38
  unsigned int v37; // stack - 0x6b34
  unsigned int v38; // stack - 0x6b30
  unsigned int v39; // stack - 0x6b2c
  unsigned int v40; // stack - 0x6b28
  unsigned int v41; // stack - 0x6b24
  unsigned int v42; // stack - 0x6b18
  unsigned int v43; // stack - 0x6aec
  unsigned int v44; // stack - 0x6ae8 | w8
  unsigned long v45; // d1 | stack - 0x6a68 | stack - 0x6b50
  unsigned long v46; // q1 | stack - 0x6a60 | stack - 0x6b48
  unsigned long v47; // d2 | stack - 0x6a58 | stack - 0x6b40
  unsigned long v48; // q2 | stack - 0x6a50 | stack - 0x6b38
  unsigned long v49; // d1 | stack - 0x6a48 | stack - 0x6b30
  unsigned long v50; // q1 | stack - 0x6a40 | stack - 0x6b28
  unsigned long v51; // d1 | stack - 0x6a38 | stack - 0x6b20
  unsigned long v52; // q1 | stack - 0x6a30 | stack - 0x6b18
  undefined6 v53; // stack - 0x6a28
  char v54; // stack - 0x6a21
  unsigned long v55; // stack - 0x69e0
  unsigned long v56; // stack - 0x69c8
  unsigned long v57; // d0 | stack - 0x2380 | stack - 0x69b0
  unsigned long v58; // stack - 0x69a8
  unsigned int *v59; // d1 | stack - 0x2370 | stack - 0x69a0
  long v60; // q1 | stack - 0x2368 | stack - 0x6998 | x9
  char v61; // stack - 0x698c
  unsigned long v62; // stack - 0x6988
  unsigned int v63; // stack - 0x6980
  unsigned long v64; // d1 | stack - 0x697c
  unsigned long v65; // q1 | stack - 0x6974
  unsigned long v66; // d1 | stack - 0x695c
  unsigned long v67; // q1 | stack - 0x6954
  unsigned int v68; // stack - 0x6940 | stack - 0x6b18
  char v69 [12]; // stack - 0x693c
  unsigned long v70; // stack - 0x6930
  unsigned int v71; // stack - 0x6928
  unsigned long v72; // d1 | ram 0x107811de8 | stack - 0x6924
  unsigned long v73; // d0 | ram 0x107811c20 | stack - 0x6908
  char v74 [16]; // q0 | stack - 0x6900 | x0
  char v75 [16]; // q1 | stack - 0x68f0
  undefined7 v76; // stack - 0x68df
  unsigned long v77; // stack - 0x68d8 | x22
  unsigned long v78; // stack - 0x6060
  unsigned long v79; // stack - 0x4638 | stack - 0x4640 | x0
  char v80 [16]; // q0 | stack - 0x2c20
  char v81 [16]; // q1 | stack - 0x2370 | stack - 0x2c10
  unsigned long v82; // stack - 0x2360 | stack - 0x2c00 | x8
  char v83 [16]; // stack - 0x2b00
  char v84 [16]; // d1 | q1 | stack - 0x2390 | stack - 0x2af0
  void *v85; // d0 | stack - 0x2360 | stack - 0x2ae0
  unsigned long v86; // q0 | stack - 0x2ad8
  unsigned long v87; // stack - 0x2ad0 | x8
  unsigned int v88; // stack - 0x239c | w2
  char v89 [16]; // q1 | stack - 0x2390
  unsigned int *v90; // d1 | stack - 0x2370 | x22 | x8
  unsigned int v91; // stack - 0x2360 | stack - 0x6ae8 | w8
  unsigned int v92; // stack - 0x235c
  unsigned long v93; // q0 | stack - 0x2358 | stack - 0x2ad8
  unsigned long v94; // stack - 0x2350 | stack - 0x2ad0 | x8
  char v95; // stack - 0x2348
  char v96 [16]; // q0 | stack - 0x2338 | stack - 0x6900
  char v97 [16]; // q1 | stack - 0x2328 | stack - 0x68f0
  unsigned long v98; // stack - 0x2318 | x0 | x23
  unsigned long v99; // stack - 0x2310 | x0
  unsigned int v100; // stack - 0x2308
  char v101; // stack - 0x22e8
  char v102; // stack - 0x22d7
  char v103 [16]; // q0 | q1 | ram 0x10780c300 | stack - 0x2368 | stack - 0x6b70 | stack - 0xb8
  unsigned long v104; // d0 | stack - 0xa8
  unsigned long v105; // q1 | stack - 0x78 | stack - 0x98
  char v106 [16]; // q2 | stack - 0x70 | stack - 0x90
  unsigned long v107; // q1 | stack - 0x78
  char v108 [16]; // q2 | stack - 0x70
  
  v78 = 0;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(v10,a1);
  v30 = *(unsigned long *)v10;
  v29 = v20;
  if (v90) {
    v26 = &((unsigned int *)v20)[1];
    do {
      if ((*(long *)&v26[7] == -0x57c690678c3b478d && *(long *)&v26[5] == -0x23e4c2957d1c103a) && v26[-1]) {
        v12 = 1;
        v14 = 0;
        v20 = (char (*)[16])&v12;
        *(unsigned long *)v10 = (char[8])&v14;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_window_erased(a1,v26[-1],*v26,v10,0x109556508);
        if (!(v14 & 1)) goto label_100f1e8d4;
        if (v79) goto label_100f1e45c;
        goto label_100f1e4a0;
      }
      v1 = &v26[10];
      v2 = &v26[9];
      v26 = v1;
    } while (v2 != (unsigned int *)((long)v20 + (long)v90 * 0x28));
  }
  if (*(unsigned long *)v10)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(long)*(unsigned long *)v10 * 0x28,8);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,(char *)0x107bb839c,0x22);
  v29 = 0xff;
  v91 = v44;
  v60 = (unsigned long)v43 << 0x20;
  v57 = *(unsigned long *)v10;
  v58 = (unsigned long)v20;
  v59 = v90;
  v17 = v60;
  __RNvMst_NtCsknDSj2gI8Pz_4gpui8platformNtB5_12WindowBounds8centered(v11,a1);
  v37 = (unsigned int)((unsigned long)v48 >> 0x20);
  v36 = (unsigned int)v48;
  v39 = (unsigned int)((unsigned long)v49 >> 0x20);
  v38 = (unsigned int)v49;
  v41 = (unsigned int)((unsigned long)v50 >> 0x20);
  v40 = (unsigned int)v50;
  v42 = (unsigned int)v52;
  v33 = (unsigned int)((unsigned long)v45 >> 0x20);
  v32 = (unsigned int)v45;
  v35 = (unsigned int)((unsigned long)v46 >> 0x20);
  v34 = (unsigned int)v46;
  v9[0xe] = 2;
  memcpy(&v9[8],&v53,6);
  v9[0xf] = v54;
  v55 = 0xffffffffffffffff;
  v56 = 0xffffffffffffffff;
  v13[0] = 0;
  v61 = 0;
  v62 = 0;
  v64 = CONCAT44(v32,v31);
  v65 = CONCAT44(v34,v33);
  *(unsigned long *)&v7[4] = v47;
  *(unsigned int *)v7 = v35;
  *(unsigned int *)&v7[0xc] = v36;
  v66 = CONCAT44(v38,v37);
  v67 = CONCAT44(v40,v39);
  *(unsigned long *)&v8[4] = v51;
  *(unsigned int *)v8 = v41;
  *(unsigned long *)v9 = v52;
  v69._0_12_ = SUB1612(*(unsigned __int128 *)v9,4);
  v68 = v42;
  v70 = 0;
  v63 = 0x1fc9f08;
  v71 = 1;
  v72 = dat_107811de8;
  v73 = dat_107811c20;
  *(unsigned __int128 *)v74 = *a0;
  *(unsigned __int128 *)v75 = a0[1];
  ((long *)a1)[0xad] = ((long *)a1)[0xad] + 1;
  a0 = ((char (**)[16])a1)[0x11];
  v25 = (char (*)[16])(unsigned long)((unsigned int *)a1)[0x24];
  if (a0 <= v25) {
    if (a0 <= (char (*)[16])0xfffffffe) {
      if (a0 == ((char (**)[16])a1)[0xf])
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_((long)a1 + 0x78);
      v3 = (unsigned long *)(((long *)a1)[0x10] + (long)a0 * 0x10);
      *v3 = 0;
      v29 = 1;
      *(unsigned int *)&v3[1] = 1;
      ((long *)a1)[0x11] = (long)*a0 + 1;
      ((int *)a1)[0x24] = (int)a0 + 1;
      goto label_100f1e1b4;
    }
label_100f1e8b0:
    __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_("SlotMap is full",0xf,s_109554720);
label_100f1e8c8:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109561f78);
label_100f1e8d4:
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v10);
    v79 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10780db60,0x10,v10);
label_100f1e45c:
    v20 = (char (*)[16])__RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v10 = (char[8])&v14;
    v14 = v79;
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568e60,0x107767f3a,v10,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v14);
label_100f1e4a0:
    if (v30)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(long)v30 * 0x28,8);
    v21 = ((long *)*a0)[1];
    if (v21 != -1) {
      v22 = *(long *)(v21 + 8);
      *(long *)(v21 + 8) = v22 + -1;
      LORelease();
      if (v22 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
        return;
      }
      return;
    }
    return;
  }
  v3 = (unsigned long *)(((long *)a1)[0x10] + (long)v25 * 0x10);
  v6 = *(unsigned int *)&v3[1];
  v29 = v6 | 1;
  ((unsigned int *)a1)[0x24] = *(unsigned int *)v3;
  *v3 = 0;
  *(unsigned int *)&v3[1] = v6 | 1;
  a0 = v25;
label_100f1e1b4:
  memcpy(&v9,&dat_10780c300,0x10);
  ((int *)a1)[0x25] = ((int *)a1)[0x25] + 1;
  v28 = v29;
  v27 = (int)a0;
  *(unsigned int *)&v10[4] = v27;
  *(unsigned int *)v10 = v28;
  v20 = &dat_107812ba4;
  v90 = (unsigned int *)0x2e;
  v92 = SUB164(dat_10780c300,0xc);
  v91 = SUB164(dat_10780c300,8);
  v17 = SUB168(dat_10780c300,0);
  __RNvMst_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window3new(&v12,v10,v13,a1);
  if (CONCAT71(v76,v12) == 2) {
    if (((((unsigned long)a0 & 0xffffffff) < ((unsigned long *)a1)[0x11]) && (((long *)a1)[0x10])) && (v3 = (unsigned long *)(((long *)a1)[0x10] + ((unsigned long)a0 & 0xffffffff) * 0x10), *(int *)&v3[1] == v28)) {
      v23 = *v3;
      *(unsigned int *)v3 = ((unsigned int *)a1)[0x24];
      ((int *)a1)[0x24] = v27;
      ((int *)a1)[0x25] = ((int *)a1)[0x25] + -1;
      *(int *)&v3[1] = v28 + 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v23);
    }
    if (*(unsigned long *)&v74[8] != -1) {
      v21 = *(long *)(*(unsigned long *)&v74[8] + 8);
      *(long *)(*(unsigned long *)&v74[8] + 8) = v21 + -1;
      LORelease();
      if (v21 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v74[8],0x50,8);
      }
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
    v14 = v77;
    v20 = (char (*)[16])__RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v10 = (char[8])&v14;
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568e48,0x107767f3a,v10,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v14);
    return;
  }
  memcpy(&v14,&v12,0x22a0);
  v21 = ((long *)a1)[0x29];
  if (v21 == ((long *)a1)[0x27])
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCsknDSj2gI8Pz_4gpui8geometry5PointNtBP_6PixelsEE8grow_oneBR_((long)a1 + 0x138);
  v4 = (int *)(((long *)a1)[0x28] + v21 * 8);
  *v4 = v28;
  v4[1] = v27;
  ((long *)a1)[0x29] = v21 + 1;
  __RNvNtCs8jh2l0cvhm7_16delta_appearance20settings_integration21apply_window_rem_size(&v14,a1);
  ((long *)a1)[0xad] = ((long *)a1)[0xad] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app17history_inspector16HistoryInspectorEB1a_(v15,(long)a1 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v16,v15);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v10,v15);
  v21 = (long)v20;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v17,a1,0x109568330);
  v23 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
  v99 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
  memcpy(&v96,&v74,0x10);
  memcpy(&v97,&v75,0x10);
  *(unsigned long *)v10 = 0;
  v20 = (char (*)[16])0x8;
  v90 = NULL;
  v101 = 0;
  v102 = 0;
  v100 = 0;
  v98 = v23;
  v95 = 0xff;
  if (v21 != -1) {
    v22 = *(long *)(v21 + 8);
    *(long *)(v21 + 8) = v22 + -1;
    LORelease();
    if (v22 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if (((long *)a1)[0x29]) // branch-flip
    v104 = *(unsigned long *)(((long *)a1)[0x28] + ((long *)a1)[0x29] * 8 + -8);
  else {
    v104 = 0;
  }
  v105 = v107;
  memcpy(&v106,&v108,0x10);
  memcpy(&v103,&v9,0x10);
  v18[0] = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,v18);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app17history_inspector16HistoryInspectorEB19_(&v19,(long)a1 + 0x28,v15,v10);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
  v16[0] = 1;
  v18[0] &= 0xffffff00;
  v20 = (char (*)[16])&v19;
  *(unsigned long *)v10 = (char[8])v16;
  v30 = 0x107812ba4;
  v90 = v18;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&v19,0x107812ba4,0x2e,v10,0x109562648);
  if (!(v18[0] & 1)) goto label_100f1e8c8;
  __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(&v14);
  *(unsigned __int128 *)v9 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)a1 + 0x28,v19,v88);
  if (SUB168(*(unsigned __int128 *)v9,0)) {
    (**(void **)(SUB168(*(unsigned __int128 *)v9,8) + 0x18))(v10);
    if (v20 == (char (*)[16])0xa8396f9873c4b873 && *(unsigned long *)v10 == 0xdc1b3d6a82e3efc6) {
      __RNvXs7_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,SUB168(*(unsigned __int128 *)v9,0) + 0x18);
      __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window5focus(&v14,v10,a1);
      __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v10);
      v21 = *(long *)v20;
      *(long *)v20 = v21 + -1;
      LORelease();
      if (v21 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&v20);
      }
      if (((long *)a1)[0x29])
        ((long *)a1)[0x29] = ((long *)a1)[0x29] + -1;
      memcpy(&v10,&v83,0x10);
      memcpy(&v9,&v10,0x10);
      v90 = (unsigned int *)*(unsigned long *)v84;
      v17 = *(unsigned long *)&v84[8];
      v92 = (unsigned int)((unsigned long)v85 >> 0x20);
      v91 = SUB84(v85,0);
      v93 = v86;
      v94 = v87;
      memcpy(&v84,&v89,0x10);
      v85 = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs8hsSsqM5tuH_9delta_app17history_inspector16HistoryInspectorEBO_;
      v86 = 0x107812ba4;
      v87 = 0x2e;
      *(unsigned int *)v10 = SUB164(*(unsigned __int128 *)v83,0);
      v5 = *(unsigned int *)v10 != 0;
      memcpy(&v10,&v9,0x10);
      if (v5) {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v10);
        if (v20 != (char (*)[16])0xffffffffffffffff) {
          v21 = *(long *)((long)v20 + 8);
          *(long *)((long)v20 + 8) = v21 + -1;
          LORelease();
          if (v21 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,0x50,8);
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
      if (v25) { // branch-flip
        *v25 = *(unsigned __int128 *)v80;
        v25[1] = *(unsigned __int128 *)v81;
        *(unsigned long *)v25[2] = v82;
        v20 = v25;
        v90 = (unsigned int *)0x109558810;
        *(unsigned int *)v10 = 4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,v10);
        __RNvMs3_NtCsknDSj2gI8Pz_4gpui6windowNtB5_16ArenaClearNeeded5clear(__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window4draw(&v14,a1),a1);
        memcpy(&v10,&v80,0x10);
        v17 = SUB168(*(unsigned __int128 *)v81,8);
        v90 = SUB168(*(unsigned __int128 *)v81,0);
        v92 = (unsigned int)((unsigned long)v82 >> 0x20);
        v91 = (unsigned int)v82;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsknDSj2gI8Pz_4gpui6window8WindowIdNtBP_15AnyWindowHandleNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCs8hsSsqM5tuH_9delta_app(v18,(long)a1 + 0x2e8,v29,a0,v10);
        if ((((unsigned long *)a1)[0x11] <= ((unsigned long)a0 & 0xffffffff)) || (v30 = (unsigned long *)(((long *)a1)[0x10] + ((unsigned long)a0 & 0xffffffff) * 0x10), *(int *)((long)v30 + 8) != v28)) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095655f8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v10,&v14,0x22a0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v24 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22a0,8);
        if (v24) {
          memcpy(v24,v10,0x22a0);
          v23 = *(unsigned long *)v30;
          *(void **)v30 = v24;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v23);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
          return;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x22a0);
      goto label_100f1e8b0;
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107812925,4,0x107812ba4,0x2e,0x109561360);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095655f8);
}

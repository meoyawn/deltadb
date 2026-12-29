// Generated c pseudocode; not original source.
// Address: 0x106256b8c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client49push_outgoing_history_deltas_with_remote_versions0B9_(long *a0,long *a1,char (*a2)[16])
{
  char v1; // stack - 0x1b38 | tmp_ldwn | w8 | w9
  unsigned long v2; // tmp
  unsigned long *v3; // x21 | x22
  char v4 [16]; // q1 | stack - 0x1b37 | stack - 0x1b38 | stack - 0x1b3c | stack - 0x1b40
  char v5 [16]; // q0 | stack - 0x1b37 | stack - 0x1b38 | stack - 0xee0
  char v6 [16]; // q0 | q1 | stack - 0x180 | stack - 0x1b27 | stack - 0x1b28 | stack - 0x1b30 | stack - 0x1b37 | stack - 0x1b40 | stack - 0x1b80 | stack - 0xb0 | stack - 0xb8 | stack - 0xed0 | stack - 0xee0 | x1:x0
  char v7 [16]; // q0 | stack - 0x1b27 | stack - 0x1b28
  char v8 [16]; // q1 | stack - 0x1b27 | stack - 0x1b28 | stack - 0xed0
  char v9 [16]; // q0 | stack - 0xed1 | stack - 0xed8 | stack - 0xedf | stack - 0xee0
  char v10 [16]; // q0
  char v11 [16]; // d0 | q0 | stack - 0x100 | stack - 0x180 | stack - 0x1b8 | stack - 0x1b80 | stack - 0x1c0 | stack - 0x200 | stack - 0xf8
  char v12 [16]; // d1 | q1 | stack - 0x170 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1b70 | stack - 0x1f0 | stack - 0xe8 | stack - 0xf0
  char v13 [16]; // q1 | stack - 0xb7 | stack - 0xb8 | stack - 0xbc | stack - 0xc0
  char v14 [16]; // q0 | stack - 0xa7 | stack - 0xa8 | stack - 0xaf | stack - 0xb0
  long *v15; // x20 | x28 | x8
  int v16; // stack - 0x88 | w20
  unsigned char v17; // stack - 0xee0 | w20
  unsigned int v18; // stack - 0x1b3c | stack - 0x1b40
  char (*v19)[16]; // d0 | stack - 0x1b40 | stack - 0x280 | stack - 0xec8 | x22
  char v20 [17]; // stack - 0x71
  unsigned long v21; // q0 | stack - 0xea8
  unsigned int v22; // stack - 0xc0
  char v23 [16]; // q0 | q1 | stack - 0x100 | stack - 0x140
  char *v24; // d0 | stack - 0xec0 | x0 | x23 | x26
  char (*v25)[16]; // d0 | stack - 0x1a0 | stack - 0x1b20 | x0 | x23 | x8
  char (*v26)[16]; // stack - 0x148 | stack - 0xa0 | x0 | x23 | x8
  char v27 [16]; // d0 | q0 | stack - 0x1b18 | stack - 0x1b20 | x8
  void *v28; // stack - 0xed8 | x0 | x22
  char *v29; // stack - 0xec0 | x0 | x23 | x26
  long v30; // stack - 0xed8 | stack - 0xee0 | x0 | x1 | x24 | x25 | x26 | x8
  unsigned char v31; // stack - 0xee0 | w20 | w8
  char v32; // w24 | w8
  char v33; // w8
  unsigned int v34; // w8
  long v35; // d0 | stack - 0x1b88 | stack - 0x1ba8 | stack - 0xc0 | stack - 0xed0 | stack - 0xed8 | stack - 0xee0 | tmp_ldxn | x20 | x21 | x22 | x25 | x8 | x9
  long *v36; // x22 | x24 | x8
  unsigned long *v37; // x21 | x22 | x8
  char (*v38)[16]; // x26 | x8
  char (*v39)[16]; // x8
  char (*v40)[16]; // x8
  unsigned long v41; // q1 | stack - 0x1b40 | x9
  unsigned int v42; // w21 | w8
  long v43; // q0 | stack - 0x158 | stack - 0x1b58 | stack - 0x1b98 | stack - 0xed8 | stack - 0xee0 | x0 | x1 | x20 | x21 | x23 | x24 | x25 | x26 | x8 | x9
  unsigned long *v44; // x21 | x22
  unsigned long *v45; // x21 | x22 | x24
  char *v46; // x22
  char (*v47)[16]; // d0 | stack - 0x160 | stack - 0x1b38 | stack - 0x1b60 | stack - 0xb8 | x0 | x22
  char *v48; // stack - 0x1b98 | x22 | x9
  long v49; // d0 | stack - 0x150 | stack - 0x1b50 | stack - 0xc0 | stack - 0xed8 | x0 | x1 | x23 | x24 | x25 | x28 | x8 | x9
  char (*v50)[16]; // stack - 0x1b20 | stack - 0x1b88 | stack - 0x280 | stack - 0xa0 | stack - 0xec8 | x0 | x2 | x22 | x23 | x26 | x8
  char (*v51)[16]; // stack - 0xec8 | x24
  void *v52; // x24 | x25
  unsigned long v53; // stack - 0x1b88 | x21 | x23 | x24 | x27 | x8
  long *v54; // stack - 0xee0 | x20 | x21 | x23 | x24 | x8
  long *v55; // stack - 0x1ba0 | x20 | x23 | x24 | x8 | x9
  long v56; // x22 | x25 | x26 | x28
  void *v57; // stack - 0x1b98 | stack - 0xeb8 | x0 | x1 | x21 | x22 | x26 | x28
  char *v58; // x23 | x26
  char (*v59)[16]; // x26
  long v60; // x22 | x26 | x27
  long *v61; // x28
  long v62; // x28
  char v63; // wzr
  char v64 [16]; // d0 | q0 | q1 | stack - 0x170 | stack - 0x1b40 | stack - 0x1b70 | stack - 0xc0
  char v65 [16]; // d0 | q0
  unsigned long v66; // d1 | x23
  char v67; // stack - 0x1b38 | w8
  undefined7 v68; // stack - 0x1b37
  long *v69; // d1 | stack - 0x1b30 | x8 | x9
  char v70; // stack - 0x1b28 | stack - 0xed1
  undefined7 v71; // stack - 0x1b27 | stack - 0xed0
  long v72; // d1 | stack - 0x1b10 | x8 | x9
  long v73; // d0 | q1 | stack - 0x1b08
  long v74; // d0 | q0 | stack - 0x1b00 | x8
  long v75; // q0 | stack - 0x1af8
  long v76; // d1 | stack - 0x1af0
  long v77; // q1 | stack - 0x1ae8
  long v78; // d0 | stack - 0x1ae0
  long v79; // q0 | stack - 0x1ad8
  unsigned long v80; // stack - 0x1ad0 | x8
  unsigned long v81; // stack - 0x1060
  undefined7 v82; // stack - 0xedf
  undefined7 v83; // stack - 0xed8
  char v84; // stack - 0xed1
  undefined7 v85; // stack - 0xed0
  char v86; // stack - 0xec9
  char (*v87)[16]; // q0 | ram 0x106fe7068 | stack - 0x280 | stack - 0xec8 | x22 | x24 | x26
  void *v88; // d0 | q0 | ram 0x106fe7070 | ram 0x106fe70c0 | stack - 0xeb8 | x26 | x8
  long v89; // d0 | q0 | ram 0x106fe7078 | ram 0x106fe70c8 | stack - 0xeb0 | x25 | x8 | x9
  unsigned long v90; // stack - 0xea0 | x9
  unsigned long v91; // d0 | ram 0x109219a00 | ram 0x109219a08 | ram 0x109219a10 | stack - 0xe98
  unsigned long v92; // stack - 0xe90
  char (**v93)[16]; // stack - 0xe88 | x9
  char (**v94)[16]; // stack - 0xe80 | x8
  unsigned long v95; // stack - 0xe78
  unsigned long v96; // d0 | stack - 0xe30
  unsigned long v97; // q0 | stack - 0xe28
  char v98; // stack - 0xd80
  long v99; // d0 | stack - 0x300
  long v100; // q0 | stack - 0x2f8
  void *v101; // q0 | stack - 0x1b38 | stack - 0x278
  char v102 [16]; // d1 | q0 | q1 | stack - 0x1b30 | stack - 0x270 | stack - 0xed0
  long v103; // d0 | stack - 0x260 | x8
  long v104; // q0 | stack - 0x258
  long v105; // d1 | stack - 0x250
  long v106; // q1 | stack - 0x248
  long v107; // d0 | stack - 0x240
  long v108; // q0 | stack - 0x238
  long v109; // d1 | stack - 0x230
  long v110; // q1 | stack - 0x228
  long v111; // d0 | stack - 0x220
  long v112; // q0 | stack - 0x218
  unsigned long v113; // stack - 0x210 | x9
  char v114 [16]; // d0 | q0 | stack - 0x100 | stack - 0x140 | stack - 0x200
  char v115 [16]; // d1 | q1 | stack - 0x130 | stack - 0x168 | stack - 0x170 | stack - 0x1e8 | stack - 0x1f0 | stack - 0xf0
  char (*v116)[16]; // d0 | stack - 0x1e0
  long v117; // q0 | stack - 0x1d8 | stack - 0xd8
  long v118; // stack - 0x1b0 | stack - 0x1d0 | stack - 0xd0 | x8
  long v119; // d0 | stack - 0x100 | stack - 0x1c0
  long v120; // q0 | stack - 0x1b8 | stack - 0xf8
  long v121; // d1 | stack - 0x1b0 | stack - 0xd0 | stack - 0xf0 | x8
  unsigned long v122; // q1 | stack - 0x1a8 | stack - 0xe8
  long v123; // q0 | stack - 0x198 | stack - 0xd8
  long v124; // stack - 0x190 | stack - 0xd0 | x8
  char (*v125)[16]; // d0 | stack - 0x160 | stack - 0x1a0 | stack - 0x1b60 | stack - 0x1e0
  long v126; // q0 | stack - 0x158 | stack - 0x198 | stack - 0x1b58 | stack - 0x1d8 | stack - 0xd8
  long v127; // stack - 0x150 | stack - 0x190 | stack - 0x1b50 | stack - 0x1d0 | stack - 0xd0 | x8
  char v128 [16]; // q0 | q1 | stack - 0x130 | stack - 0xf0
  int v129; // stack - 0x108 | w20
  char v130 [16]; // d0 | q0 | q1 | stack - 0x100 | stack - 0x140
  char v131 [16]; // d1 | q0 | q1 | stack - 0x130 | stack - 0xf0
  char v132 [16]; // d0 | q0 | q2 | stack - 0x1b8 | stack - 0x1c0 | stack - 0xe0
  long v133; // stack - 0x190 | stack - 0x1b0 | stack - 0xd0 | x8
  unsigned int v134; // stack - 0xbc
  char v135; // stack - 0xb8 | w8
  undefined7 v136; // stack - 0xb7
  char v137; // stack - 0xb0
  undefined7 v138; // stack - 0xaf
  char v139; // stack - 0xa8
  undefined7 v140; // stack - 0xa7
  char v141 [16]; // d0 | q0 | stack - 0x98 | stack - 0xa0 | x8
  long v142; // d1 | stack - 0x90 | x8 | x9
  long v143; // d0 | q1 | stack - 0x88 | w20
  long v144; // q0 | stack - 0x80 | x8
  
  v81 = 0;
  v31 = ((unsigned char *)a1)[0x8a];
  v42 = v31;
  if (v31 <= 2) {
label_106256c00:
    if (!v42) {
      *(unsigned short *)&a1[0x11] = 0;
      a1[6] = a1[4];
      a1[7] = a1[5];
      a1[9] = a1[0xf];
      a1[10] = a1[0x10];
      a1[0xb] = a1[8];
      v35 = *(long *)a1[0xf];
      *(unsigned __int128 *)v6 = *(char (*)[16])&a1[4];
      v84 = SUB161(*(unsigned __int128 *)v6,0xf);
      v83 = SUB167(*(unsigned __int128 *)v6,8);
      v82 = SUB167(*(unsigned __int128 *)v6,1);
      v17 = SUB161(*(unsigned __int128 *)v6,0);
      if (!(__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client28history_requires_full_reload(v35 + 0x10,&v17) & 1)) {
        v50 = (char (*)[16])&a1[6];
        *(unsigned __int128 *)v6 = *v50;
        v84 = SUB161(*(unsigned __int128 *)v6,0xf);
        v83 = SUB167(*(unsigned __int128 *)v6,8);
        v82 = SUB167(*(unsigned __int128 *)v6,1);
        v17 = SUB161(*(unsigned __int128 *)v6,0);
        __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client23outgoing_history_deltas(&a1[0xc],*(long *)a1[9] + 0x10,&v17);
        v43 = a1[0xd];
        v35 = v43 + a1[0xe] * 0x40;
        v68 = SUB167(dat_109948800,9);
        v67 = SUB161(dat_109948800,8);
        ((unsigned int *)&v18)[1] = SUB164(dat_109948800,4);
        *(unsigned int *)&v18 = SUB164(dat_109948800,0);
        v71 = SUB167(dat_109948810,9);
        v70 = SUB161(dat_109948810,8);
        v69 = SUB168(dat_109948810,0);
        v82 = (undefined7)((unsigned long)v43 >> 8);
        v17 = v43;
        v84 = (char)((unsigned long)v35 >> 0x38);
        v83 = (undefined7)v35;
        v86 = (char)((unsigned long)a1[9] >> 0x38);
        v85 = (undefined7)a1[9];
        v87 = v50;
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_10filter_map9FilterMapINtNtNtBc_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb6client20OutgoingHistoryDeltaENCNCNvMsY_B1T_NtB1T_6Client28push_outgoing_history_deltas0s_0ENCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB3U_7HashSetNtNtB1V_5delta10TimelineIdINtNtBc_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtBa_6traits7collect6ExtendB4D_E6extendBX_E0ENtNtB6d_8iterator8Iterator4folduNCINvNvB6W_8for_each4callTB4D_uENCINvXs1i_NtB3W_3mapINtB88_7HashMapB4D_uB53_EIB69_B7R_E6extendBN_E0E0EB1V_(&v17,&v18);
        v6[8] = v70;
        *(unsigned long *)v6 = (unsigned long)v69;
        memcpy(&v6[9],&v71,7);
        *a1 = CONCAT44(((unsigned int *)&v18)[1],(unsigned int)v18);
        a1[1] = CONCAT71(v68,v67);
        *(char (*)[16])&a1[2] = *(unsigned __int128 *)v6;
        v35 = a1[0xe];
        if (v35) {
          v43 = *(long *)a1[9];
          *(unsigned __int128 *)v6 = *v50;
          v68 = SUB167(*(unsigned __int128 *)v6,9);
          v67 = SUB161(*(unsigned __int128 *)v6,8);
          ((unsigned int *)&v18)[1] = SUB164(*(unsigned __int128 *)v6,4);
          *(unsigned int *)&v18 = SUB164(*(unsigned __int128 *)v6,0);
          v52 = (void *)a1[0xd];
          v50 = (char (*)[16])(v35 << 6);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v28 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v50,8);
          if (!v28) {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v50); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          memcpy(v28,v52,(unsigned long)v50);
          v58 = (char *)a1[1];
          if (v58) { // branch-flip
            if ((unsigned long)&v58[1] >> 0x3b) { // branch-flip
label_106256e4c:
              v29 = (char *)__RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility17capacity_overflow(1);
label_106256e54:
              v51 = NULL;
            }
            else {
              v53 = (long)&v58[1] * 0x20;
              v29 = &(&v58[9])[v53];
              if ((CARRY8(v53,(unsigned long)&v58[9])) || ((char *)0x7ffffffffffffff8 < v29)) goto label_106256e4c;
              if (v29) {
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v29,8);
                if (v49) goto label_106256e68;
                v29 = (char *)__RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility9alloc_err(1,8,v29);
                goto label_106256e54;
              }
              v49 = 8;
label_106256e68:
              v51 = (char (*)[16])(v49 + v53);
              v29 = v58;
            }
            v52 = (void *)*a1;
            memcpy(v51,v52,(unsigned long)&v29[9]);
            memcpy(&v51[~(unsigned long)v29 * 2],(void *)((long)v52 + ~(unsigned long)v58 * 0x20),(long)v29 * 0x20 + 0x20);
            v57 = (void *)a1[2];
            v89 = a1[3];
          }
          else {
            v89 = 0;
            v29 = NULL;
            v51 = &dat_10921eb40;
            v57 = NULL;
          }
          __RNvXs1n_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorageNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v21,v43 + 0x568);
          v96 = CONCAT44(((unsigned int *)&v18)[1],(unsigned int)v18);
          v97 = CONCAT71(v68,v67);
          v82 = (undefined7)((unsigned long)v35 >> 8);
          v17 = v35;
          v84 = (char)((unsigned long)v28 >> 0x38);
          v83 = SUB87(v28,0);
          v86 = (char)((unsigned long)v35 >> 0x38);
          v85 = (undefined7)v35;
          v98 = 0;
          v87 = v51;
          v24 = v29;
          v88 = v57;
          memcpy(&a1[0x12],&v17,0x210);
          goto label_106256eec;
        }
        if (4 <= dat_109a3e0f8) {
          v101 = __RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          ((unsigned int *)&v18)[1] = 0;
          *(unsigned int *)&v18 = 0;
          v90 = 0xf;
          v93 = &v19;
          v92 = 0x10943b6d3;
          v82 = 0;
          v17 = 0;
          v84 = 0;
          v83 = 0x109217c4b;
          v86 = (char)((unsigned long)dat_106fe7060 >> 0x38);
          v85 = (undefined7)dat_106fe7060;
          v87 = dat_106fe7068;
          v21 = 0x109217c4b;
          v24 = "crates/deltadb/src/client.rs";
          v88 = dat_106fe7070;
          v89 = dat_106fe7078;
          v91 = dat_109219a10;
          v94 = (char (**)[16])&v18;
          v95 = 0x10994cbb0;
          v19 = v50;
          __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v20,&v17);
        }
        v35 = 0;
        v57 = (void *)0x8;
        v43 = a1[1];
label_106256e30:
        v32 = 0;
        v49 = 0;
        goto label_106256e30;
      }
      v35 = 0;
      v49 = 0;
      v32 = 0;
      v57 = (void *)0x8;
label_106258738:
      *a0 = v35;
      a0[1] = (long)v57;
      a0[2] = v49;
      v33 = 1;
      *(char *)&a0[3] = v32;
      goto label_106258748;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x10994aed8);
label_1062589fc:
    __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109948a18);
    (*(void *)SoftwareBreakpoint(1,0x106258a0c))(); // jump-as-call, return-dupe
    return;
  }
  if (v31 != 3) {
    v48 = &((char *)a1)[0xd81];
    v55 = &a1[0x20];
    if (((char *)a1)[0xd81]) { // branch-flip
      if (((char *)a1)[0xd81] != '\x03') {
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x10994ad40);
        v42 = v34;
        goto label_106256c00;
      }
    }
    else {
      v35 = a1[0x1ab];
      v43 = a1[0x1ac];
label_106257dd4:
      v46 = &((char *)a1)[0xd81];
      *(char *)&a1[0x1b0] = 0;
      *(unsigned __int128 *)v23 = *(char (*)[16])&a1[0x19c];
      v53 = a1[0x1af];
      a1[0x1a0] = v53;
      *(char (*)[16])&a1[0x19e] = *(char (*)[16])&a1[0x1ad];
      a1[0x1a1] = v43;
      v48 = v46;
      v55 = &a1[0x20];
      if (v53 <= 0x1c71c71c71c71c7) goto label_106257e20;
      v54 = NULL;
      do {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v54,v46);
        v48 = v46;
        v55 = v54;
label_106257e20:
        if (!v53) {
          v49 = 0;
          v43 = 8;
          goto label_106257e60;
        }
        v46 = (char *)(v53 * 0x48);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v54 = (long *)0x8;
        v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v46,8);
      } while (!v43);
      v49 = a1[0x1a0];
label_106257e60:
      a1[0x1a2] = v53;
      a1[0x1a3] = v43;
      *(char (*)[16])&a1[0x1a4] = ZEXT816(0);
      a1[0x1a6] = 8;
      *(char (*)[16])&a1[0x1a7] = ZEXT816(0);
      a1[0x1a9] = 8;
      a1[0x1aa] = 0;
      *(char *)&a1[0x1b0] = 1;
      if (v49) {
        v54 = &a1[0x1aa];
        v47 = (char (*)[16])a1[0x19f];
        v50 = v47;
        do {
          v43 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(a1[0x1a1],v50);
          if (!v43) {
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v17);
            v57 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(0x10921891f,0x33,&v17);
            v31 = *(unsigned char *)&a1[0x1b0];
            goto label_106258958;
          }
          v82 = (undefined7)((unsigned long)*(long *)*v50 >> 8);
          v17 = *(long *)*v50;
          v84 = (char)((unsigned long)((long *)*v50)[1] >> 0x38);
          v83 = (undefined7)((long *)*v50)[1];
          *(unsigned __int128 *)v6 = v50[1];
          v87 = SUB168(*(unsigned __int128 *)v6,8);
          v86 = SUB161(*(unsigned __int128 *)v6,7);
          v85 = SUB167(*(unsigned __int128 *)v6,0);
          __RNvNtCs3D23YHuNlAj_7deltadb6client43inferred_planned_history_timeline_extension(&v24,v43,((long *)v50[2])[1],*(long *)v50[3]);
          v43 = a1[0x1a4];
          if (v43 == a1[0x1a2])
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&a1[0x1a2]);
          v38 = (char (*)[16])(a1[0x1a3] + v43 * 0x48);
          *(unsigned long *)v38[1] = CONCAT17(v86,v85);
          *(char (**)[16])&v38[1][8] = v87;
          *(char **)v38[2] = v24;
          *(void **)&v38[2][8] = v88;
          *(long *)v38[3] = v89;
          *(unsigned long *)&v38[3][8] = v21;
          *(unsigned long *)v38[4] = v90;
          memcpy(&v9[1],&v82,7);
          v9[0] = v17;
          memcpy(&v9[8],&v83,7);
          v9[0xf] = v84;
          *v38 = *(unsigned __int128 *)v9;
          a1[0x1a4] = v43 + 1;
          v38 = ((char (**)[16])v50[2])[1];
          v53 = *(unsigned long *)v50[3];
          v43 = a1[0x1a7];
          if (v53 <= (unsigned long)(a1[0x1a5] - v43)) { // branch-flip
            if (v53) goto label_106257f54;
          }
          else {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&a1[0x1a5],v43,v53,8,0x20);
            v43 = a1[0x1a7];
label_106257f54:
            v30 = v43 * 0x20;
            v43 += v53;
            v39 = (char (*)[16])(a1[0x1a6] + v30);
            do {
              v59 = &v38[5];
              v66 = *(unsigned long *)v38[1];
              v41 = *(unsigned long *)&v38[1][8];
              v40 = &v39[2];
              *v39 = *v38;
              *(unsigned long *)v39[1] = v66;
              *(unsigned long *)&v39[1][8] = v41;
              v53 -= 1;
              v39 = v40;
              v38 = v59;
            } while (v53);
          }
          a1[0x1a7] = v43;
          v43 = ((long *)v50[2])[1];
          v53 = *(unsigned long *)v50[3];
          v30 = *v54;
          if ((unsigned long)(a1[0x1a8] - v30) < v53) {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&a1[0x1a8],v30,v53,8,0x70);
            v30 = *v54;
          }
          v38 = &v50[3];
          v82 = (undefined7)((unsigned long)v54 >> 8);
          v17 = (unsigned char)v54;
          v84 = (char)((unsigned long)v30 >> 0x38);
          v83 = (undefined7)v30;
          v86 = (char)((unsigned long)a1[0x1a9] >> 0x38);
          v85 = (undefined7)a1[0x1a9];
          v87 = v50;
          __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters6clonedINtB5_6ClonedINtNtNtBb_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb6client22HistoryUploadPlanEntryEENtNtNtB9_6traits8iterator8Iterator4folduNCINvNtB7_3map8map_foldB1s_NtB1u_30TimelineHistoryUploadPlanEntryuNCNCNvMsY_B1u_NtB1u_6Client37push_existing_outgoing_timeline_plans0s_0NCINvNvB2p_8for_each4callB3u_NCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB5R_3VecB3u_E14extend_trustedINtB38_3MapBP_B47_EE0E0E0EB1w_(v43,v43 + v53 * 0x50,&v17);
          v50 = (char (*)[16])((long)*v38 + 8);
        } while ((char (*)[16])((long)*v38 + 8) != (char (*)[16])((long)v47 + v49 * 0x38));
      }
      *(char *)&a1[0x1b0] = 0;
      v43 = a1[0x1a9];
      *v55 = a1[0x1a8];
      v55[1] = v43;
      v55[2] = a1[0x1aa];
      *(char *)&a1[0x24] = 2;
      a1[0x43] = v35;
      *(char (*)[16])&a1[0x44] = *(unsigned __int128 *)v23;
      *(char *)&a1[0x8f] = 0;
    }
    __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client36push_planned_timeline_history_deltas0B9_(&v17,v55,a2);
    v31 = v17;
    if (v17 == 2) {
      *v48 = 3;
label_106258068:
      *a0 = -2;
      v33 = 4;
      goto label_106258748;
    }
    v57 = (void *)CONCAT17(v84,v83);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBJ_6Client36push_planned_timeline_history_deltas0EBL_(v55);
    if (v31 & 1) {
      v31 = *(unsigned char *)&a1[0x1b0];
label_106258958:
      if (v31 & 1) {
        v35 = a1[0x1aa];
        if (v35) {
          v45 = (unsigned long *)(a1[0x1a9] + 0x60);
          do {
            if (2 <= *v45)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
            v45 = &v45[0xe];
            v35 -= 1;
          } while (v35);
        }
        if (a1[0x1a8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1a9],a1[0x1a8] * 0x70,8);
      }
      *(char *)&a1[0x1b0] = 0;
      if (a1[0x1a5])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1a6],a1[0x1a5] << 5,8);
      v35 = a1[0x1a4];
      if (v35) {
        v45 = (unsigned long *)(a1[0x1a3] + 0x40);
        do {
          if (2 <= *v45)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
          v45 = &v45[9];
          v35 -= 1;
        } while (v35);
      }
      if (a1[0x1a2])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1a3],a1[0x1a2] * 0x48,8);
      v35 = a1[0x1a0];
      if (v35) {
        v43 = 0;
        v49 = a1[0x19f];
        do {
          v56 = v49 + v43 * 0x38;
          v30 = *(long *)(v56 + 0x30);
          if (v30) {
            v45 = (unsigned long *)(*(long *)(v56 + 0x28) + 0x40);
            do {
              if (2 <= *v45)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
              v45 = &v45[10];
              v30 -= 1;
            } while (v30);
          }
          if (*(long *)(v56 + 0x20))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v56 + 0x28),*(long *)(v56 + 0x20) * 0x50,8);
          v43 += 1;
        } while (v43 != v35);
      }
      if (a1[0x19e])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x19f],a1[0x19e] * 0x38,8);
      *v48 = 1;
label_10625854c:
      *(char *)&a1[0x11] = 0;
      if (a1[0x19])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1a],a1[0x19] << 5,8);
      v35 = -1;
      v43 = a1[0x1b3];
label_106257c88:
      if (v43) {
        v49 = v43 * 0x21 + 0x29;
        if (v49)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1b2] + v43 * -0x20 + -0x20,v49,8);
      }
      if (a1[0x16])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x17],a1[0x16] << 6,8);
      if (((unsigned char *)a1)[0x89] & 1) {
        v43 = a1[0x15];
        if (v43) {
          v49 = 0;
          v30 = a1[0x14];
          do {
            v60 = v30 + v49 * 0x38;
            v56 = *(long *)(v60 + 0x30);
            if (v56) {
              v45 = (unsigned long *)(*(long *)(v60 + 0x28) + 0x40);
              do {
                if (2 <= *v45)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
                v45 = &v45[10];
                v56 -= 1;
              } while (v56);
            }
            if (*(long *)(v60 + 0x20))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v60 + 0x28),*(long *)(v60 + 0x20) * 0x50,8);
            v49 += 1;
          } while (v49 != v43);
        }
        if (a1[0x13])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x14],a1[0x13] * 0x38,8);
      }
      v49 = 0;
      v32 = 0;
      ((char *)a1)[0x89] = 0;
      v43 = a1[1];
      goto label_106256e30;
    }
    v35 = a1[0x1a2];
    v44 = (unsigned long *)a1[0x1a3];
    v43 = a1[0x1a4] * 0x48;
    v37 = v44; // branch-flip
    if (a1[0x1a4]) {
      v49 = v43;
      v3 = v44;
      do {
        v37 = &v3[9];
        if (*(char *)&v3[1] == '\x02') goto label_10625818c;
        v134 = (unsigned int)((unsigned long)*v3 >> 0x20);
        v22 = (unsigned int)*v3;
        v137 = (char)((unsigned long)*(unsigned long *)((long)v3 + 9) >> 0x38);
        v136 = (undefined7)*(unsigned long *)((long)v3 + 9);
        v138 = (undefined7)*(unsigned long *)((long)v3 + 0x11);
        v140 = (undefined7)((unsigned long)v3[3] >> 8);
        v139 = (char)v3[3];
        v19 = (char (*)[16])v3[4];
        v101 = (void *)v3[5];
        *(unsigned __int128 *)v102 = *(char (*)[16])&v3[6];
        v103 = v3[8];
        v135 = *(char *)&v3[1];
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBR_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v17,a1[0x1a1],&v22,&v19);
        if ((CONCAT71(v82,v17)) && ((void *)0x2 <= v88))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v84,v83),(long)v88 << 5,8);
        v49 -= 0x48;
        v3 = v37;
      } while (v49);
    }
    else {
label_10625818c:
      v53 = (long)v44 + (v43 - (long)v37);
      if (v53) {
        v53 /= 0x48;
        v45 = &v37[8];
        do {
          if (2 <= *v45)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
          v45 = &v45[9];
          v53 -= 1;
        } while (v53);
      }
    }
    if (v35)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v35 * 0x48,8);
    v35 = a1[0x1a5];
    v57 = (void *)a1[0x1a6];
    v53 = a1[0x1a7];
    *(char *)&a1[0x1b0] = 0;
    v43 = a1[0x1a0];
    if (v43) {
      v49 = 0;
      v30 = a1[0x19f];
      do {
        v60 = v30 + v49 * 0x38;
        v56 = *(long *)(v60 + 0x30);
        if (v56) {
          v45 = (unsigned long *)(*(long *)(v60 + 0x28) + 0x40);
          do {
            if (2 <= *v45)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
            v45 = &v45[10];
            v56 -= 1;
          } while (v56);
        }
        if (*(long *)(v60 + 0x20))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v60 + 0x28),*(long *)(v60 + 0x20) * 0x50,8);
        v49 += 1;
      } while (v49 != v43);
    }
    if (a1[0x19e])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x19f],a1[0x19e] * 0x38,8);
    *v48 = 1;
    if (v35 == -2) goto label_106258068;
    if (v35 == -1) goto label_10625854c;
    v55 = (long *)a1[0xb];
    v43 = a1[0x1b];
    if (v53 <= (unsigned long)(a1[0x19] - v43)) { // branch-flip
      if (v53) goto label_1062582f8;
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&a1[0x19],v43,v53,8,0x20);
      v43 = a1[0x1b];
label_1062582f8:
      memcpy((void *)(a1[0x1a] + v43 * 0x20),v57,v53 << 5);
    }
    v43 += v53;
    a1[0x1b] = v43;
    if (v35)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v35 << 5,8);
    if (v55) {
      v82 = 0;
      v17 = 3;
      v84 = (char)((unsigned long)v43 >> 0x38);
      v83 = (undefined7)v43;
      (**(void **)(v55[1] + 0x28))(*v55 + (*(long *)(v55[1] + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10,&v17);
    }
label_10625835c:
    v35 = a1[0x19];
    v57 = (void *)a1[0x1a];
    v49 = a1[0x1b];
    v32 = *(char *)&a1[0x12];
    if (*(unsigned char *)&a1[0x11] & 1) {
      v43 = a1[0x1e];
      if (v43) {
        v30 = 0;
        v56 = a1[0x1d];
        do {
          v62 = v56 + v30 * 0x38;
          v60 = *(long *)(v62 + 0x30);
          if (v60) {
            v45 = (unsigned long *)(*(long *)(v62 + 0x28) + 0x40);
            do {
              if (2 <= *v45)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
              v45 = &v45[10];
              v60 -= 1;
            } while (v60);
          }
          if (*(long *)(v62 + 0x20))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v62 + 0x28),*(long *)(v62 + 0x20) * 0x50,8);
          v30 += 1;
        } while (v30 != v43);
      }
      if (a1[0x1c])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1d],a1[0x1c] * 0x38,8);
    }
    *(char *)&a1[0x11] = 0;
    v43 = a1[0x1b3];
    if ((v43) && (v30 = v43 * 0x21 + 0x29, v30))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1b2] + v43 * -0x20 + -0x20,v30,8);
    if (a1[0x16])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x17],a1[0x16] << 6,8);
    ((char *)a1)[0x89] = 0;
    v43 = a1[1];
label_106256e30:
    if (v43) {
      v30 = v43 * 0x21 + 0x29;
      if (v30)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*a1 + v43 * -0x20 + -0x20,v30,8);
    }
    if (a1[0xc])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0xd],a1[0xc] << 6,8);
    goto label_106258738;
  }
label_106256eec:
  v31 = *(unsigned char *)&a1[0x3e];
  v50 = a2; // branch-flip
  if (4 <= v31) {
    if (v31 == 4) goto label_1062573cc;
    v31 = ((unsigned char *)a1)[0x269];
    if (!v31) {
      do {
        ((unsigned short *)a1)[0x135] = 0x100;
        ((char *)a1)[0x26c] = 1;
        if (!(*(unsigned char *)&a1[0x4d] & 1)) {
          v22 = 6;
          v57 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
          v31 = ((unsigned char *)a1)[0x26c];
          v50 = a2;
          goto label_1062589c8;
        }
        v50 = a2;
        if (!*(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0)) {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v50 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
          if (v50) { // branch-flip
            *(unsigned long *)&v65[8] = 1;
            *(unsigned long *)v65 = 1;
            *v50 = *(unsigned __int128 *)v65;
            *(unsigned long *)v50[1] = 0;
            v50[2][8] = 0;
            *(unsigned long *)v50[3] = 0;
            v50[4][0] = 0;
            *(unsigned long *)&v50[4][8] = 0;
            v50[5][8] = 0;
            v50[6][0] = 0;
            v35 = *(long *)*v50;
            *(long *)*v50 = v35 + 1;
            if (v35 < 0) {
              (*(void *)SoftwareBreakpoint(1,0x106258a0c))();
              return;
            }
            ((char *)a1)[0x26a] = 1;
            v26 = v50;
            ((char *)a1)[0x26c] = 0;
            *(unsigned __int128 *)v141 = *(char (*)[16])&a1[0x43];
            v142 = a1[0x45];
            v143 = a1[0x46];
            v144 = a1[0x47];
            *(unsigned __int128 *)v64 = *(char (*)[16])&a1[0x3f];
            *(unsigned __int128 *)v6 = *(char (*)[16])&a1[0x41];
            v136 = SUB167(*(unsigned __int128 *)v64,9);
            v135 = SUB161(*(unsigned __int128 *)v64,8);
            v134 = SUB164(*(unsigned __int128 *)v64,4);
            v22 = SUB164(*(unsigned __int128 *)v64,0);
            v140 = SUB167(*(unsigned __int128 *)v6,9);
            v139 = SUB161(*(unsigned __int128 *)v6,8);
            v138 = SUB167(*(unsigned __int128 *)v6,1);
            v137 = SUB161(*(unsigned __int128 *)v6,0);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v47 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
            if (v47) {
              *(unsigned long *)v47[2] = *(unsigned long *)v141;
              *(unsigned long *)&v47[2][8] = *(unsigned long *)&v141[8];
              *(long *)v47[3] = v142;
              *(long *)&v47[3][8] = v143;
              *(long *)v47[4] = v144;
              *(unsigned int *)&v13[4] = v134;
              *(unsigned int *)v13 = v22;
              v13[8] = v135;
              memcpy(&v13[9],&v136,7);
              memcpy(&v14[1],&v138,7);
              v14[0] = v137;
              v14[8] = v139;
              memcpy(&v14[9],&v140,7);
              *v47 = *(unsigned __int128 *)v13;
              v47[1] = *(unsigned __int128 *)v14;
              v142 = a1[0x48];
              ((char *)a1)[0x26b] = 0;
              v134 = 0;
              v22 = 0;
              v136 = (undefined7)((unsigned long)v47 >> 8);
              v135 = (char)v47;
              v138 = 0x1099491;
              v137 = 0x30;
              *(unsigned long *)&v141[8] = a1[0x4a];
              *(unsigned long *)v141 = (unsigned long)v50;
              v143 = CONCAT44(((unsigned int *)&v143)[1],*(unsigned int *)&a1[0x49]);
              __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkE4sendB11_(v23,a1[0x4b],&v22);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEB12_(v23);
              if (v129 != -2) goto label_106258828;
              ((char *)a1)[0x26a] = 0;
              a1[0x4c] = (long)v50;
              v1 = v50[6][0];
              goto label_1062575f0;
            }
          }
          else {
label_106258960:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68);
            v50 = a2;
          }
label_10625896c:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
        }
label_106258978:
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("recursive transactionSQLite version string is not valid UTF8 ?!openregex: thread ID allocation space exhaustedCannot write in read-only transactionStorage is closedsqlite_system_errno=unavailablesqlite_system_errno=unavailable (connection already closed by rusqlite)sqlite_system_errno=not_applicableedit_countedit_indexedit_rangeparent_positionreceiver_positionhistory_idrequested_versionsrequested_version_countreplay_base_versionFragmentLineageContextEventKindMaskFromUtf8ErrorbyteserrorSqliteSerializationDeserializationSchemaSchemaVersionMismatchfoundStorageClosedNodeNotFoundnode_typeidAnyhow",0x2b,0x10994e720);
label_106258990:
        *(unsigned int *)&v18 = 6;
        v57 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v18);
        if (((unsigned char *)a1)[0x26c] & 1) {
label_1062587c8:
          if (a1[0x3f])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x40],a1[0x3f] << 6,8);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&a1[0x42]);
        }
label_1062587e8:
        if (((unsigned char *)a1)[0x26b] & 1) {
          __RNvXs2_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb19merge_base_resolver19LocalBaseResolutionNtCs6SvTSpOxgPN_6anyhow5ErrorEENtNtNtB12_3ops4drop4Drop4dropB1D_(&a1[0x4b]);
          v35 = *(long *)a1[0x4b];
          *(long *)a1[0x4b] = v35 + -1;
          LORelease();
          if (v35 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&a1[0x4b]);
          }
        }
label_1062572b4:
        *(unsigned long *)&v132[8] = v120;
        *(unsigned long *)v132 = v119;
        ((char *)a1)[0x269] = 1;
        v35 = -2;
label_1062572dc:
        v116 = (char (*)[16])*(unsigned long *)v132;
        v117 = *(unsigned long *)&v132[8];
        v118 = v121;
        memcpy(&v114,&v23,0x10);
        memcpy(&v115,&v128,0x10);
        memcpy(&v130,&v23,0x10);
        memcpy(&v131,&v128,0x10);
        v133 = v121;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage12enqueue_readINtNtBM_6client18HistoryReadAttemptTINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtBM_5delta10TimelineIdIB2w_NtB1Y_22HistoryUploadPlanEntryEEEIB2w_NtB1Y_20OutgoingHistoryDeltaEINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetB33_INtNtB4_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENCNCNvMsY_B1Y_NtB1Y_6Client49push_outgoing_history_deltas_with_remote_versions0s_0ENCNCINvB6N_12read_historyB2u_B6H_E00E0EBM_(&a1[0x3f]);
        if (v35 == -2) {
          a1[0x34] = -2;
          a1[0x35] = (long)v57;
          v35 = -1;
          goto label_106257800;
        }
        a1[0x34] = v35;
        a1[0x35] = (long)v57;
        a1[0x36] = (long)v50;
        a1[0x37] = (long)v116;
        a1[0x38] = v117;
        a1[0x39] = v118;
        a1[0x3a] = *(unsigned long *)v114;
        a1[0x3b] = *(unsigned long *)&v114[8];
        a1[0x3c] = *(unsigned long *)v115;
        a1[0x3d] = *(unsigned long *)&v115[8];
        a1[0x30] = a1[0x3a];
        a1[0x31] = a1[0x3b];
        a1[0x32] = a1[0x3c];
        a1[0x33] = a1[0x3d];
        a1[0x2c] = a1[0x36];
        a1[0x2d] = a1[0x37];
        a1[0x2e] = a1[0x38];
        a1[0x2f] = a1[0x39];
        a1[0x2a] = a1[0x34];
        a1[0x2b] = a1[0x35];
        v35 = a1[0x2a];
        if (v35 != -1) {
          v57 = (void *)a1[0x2b];
          v125 = v116;
          v126 = v117;
          v127 = v118;
          memcpy(&v11,&v114,0x10);
          memcpy(&v12,&v115,0x10);
          goto label_106257800;
        }
        ((char *)a1)[0x1f1] = 1;
        a1[0x3f] = a1[0x35];
        a1[0x40] = a1[0x36];
        a1[0x41] = a1[0x37];
        a1[0x42] = a1[0x38];
        a1[0x43] = a1[0x39];
        a1[0x44] = a1[0x3a];
        a1[0x45] = a1[0x3b];
        a1[0x46] = (long)&a1[0x19];
        a1[0x47] = a1[0x28];
        a1[0x48] = a1[0x29];
        *(char *)&a1[0x53] = 0;
label_1062573cc:
        *(unsigned __int128 *)v6 = __RNCNvNtCs3D23YHuNlAj_7deltadb6client24prepare_history_for_read0B5_(&a1[0x46],a2);
        v57 = SUB168(*(unsigned __int128 *)v6,8);
        if (SUB168(*(unsigned __int128 *)v6,0) == 1) {
          v32 = 4;
          goto label_106257794;
        }
        if (*(char *)&a1[0x53] == '\x03')
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage13enqueue_writeTuINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBM_7history9HistoryIdEIB1Z_NtBK_32HistoryCheckpointBoundaryInstallEENCINvMsY_NtBM_6clientNtB3O_6Client5writeuNCNCNvB3K_22persist_history_shared00E0E0EBM_(&a1[0x49]);
        if (v57) {
          if (a1[0x3f])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x40],a1[0x3f] << 6,8);
          v35 = a1[0x43];
          if ((v35) && (v43 = v35 * 0x21 + 0x29, v43))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x42] + v35 * -0x20 + -0x20,v43,8);
          ((char *)a1)[0x1f1] = 0;
          v35 = -1;
          v50 = a2;
          goto label_106257800;
        }
        ((char *)a1)[0x1f1] = 0;
        v143 = a1[0x28];
        v144 = a1[0x29];
        v35 = a1[0x3f];
        *(unsigned __int128 *)v6 = *(char (*)[16])&a1[0x41];
        v134 = (unsigned int)((unsigned long)v35 >> 0x20);
        v22 = (unsigned int)v35;
        v136 = (undefined7)((unsigned long)a1[0x40] >> 8);
        v135 = a1[0x40];
        v140 = SUB167(*(unsigned __int128 *)v6,9);
        v139 = SUB161(*(unsigned __int128 *)v6,8);
        v138 = SUB167(*(unsigned __int128 *)v6,1);
        v137 = SUB161(*(unsigned __int128 *)v6,0);
        *(unsigned __int128 *)v141 = *(char (*)[16])&a1[0x43];
        v142 = a1[0x45];
        __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage4readTINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB8_5delta10TimelineIdIB1a_NtNtB8_6client22HistoryUploadPlanEntryEEEIB1a_NtB2d_20OutgoingHistoryDeltaEINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetB1H_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENCNCINvMsY_B2d_NtB2d_6Client12read_historyB18_NCNCNvB5Q_49push_outgoing_history_deltas_with_remote_versions0s_0E0s_0EB8_(&v18,&a1[0x19],&v22,0x1099496b0);
        a1[0x47] = v74;
        a1[0x48] = v75;
        a1[0x49] = v76;
        a1[0x4a] = v77;
        a1[0x4b] = v78;
        a1[0x4c] = v79;
        a1[0x4d] = v80;
        a1[0x3f] = CONCAT44(((unsigned int *)&v18)[1],(unsigned int)v18);
        a1[0x40] = CONCAT71(v68,v67);
        a1[0x41] = (long)v69;
        a1[0x42] = CONCAT71(v71,v70);
        a1[0x43] = *(unsigned long *)v27;
        a1[0x44] = *(unsigned long *)&v27[8];
        a1[0x45] = v72;
        a1[0x46] = v73;
        v31 = v80 >> 8;
      } while (!(v80 >> 8 & 0xff));
    }
    if (v31 != 3) goto label_1062589fc;
    v50 = (char (*)[16])a1[0x4c];
    v1 = v50[6][0];
label_1062575f0:
    if (v1) {
label_106257664:
      v55 = &a1[0x4c];
      LOAcquire();
      v1 = v50[2][8];
      v50[2][8] = '\x01';
      LORelease();
      if (v1) { // branch-flip
        v42 = 1;
        v35 = *v55;
        *(char *)(v35 + 0x60) = 1;
        LOAcquire();
        v1 = *(char *)(v35 + 0x40);
        *(char *)(v35 + 0x40) = '\x01';
        LORelease();
      }
      else {
        v35 = *(long *)v50[1];
        *(unsigned long *)v50[1] = 0;
        if (v35 == 1) {
          v51 = *(char (**)[16])&v50[1][8];
          v57 = *(void **)v50[2];
        }
        v42 = (unsigned int)v35 ^ 1;
        v50[2][8] = v63;
        v35 = *v55;
        *(char *)(v35 + 0x60) = 1;
        LOAcquire();
        v1 = *(char *)(v35 + 0x40);
        *(char *)(v35 + 0x40) = '\x01';
        LORelease();
      }
      if (!v1) {
        v43 = *(long *)(v35 + 0x30);
        *(unsigned long *)(v35 + 0x30) = 0;
        *(char *)(v35 + 0x40) = v63;
        if (v43)
          (**(void **)(v43 + 0x18))(*(unsigned long *)(v35 + 0x38));
      }
      LOAcquire();
      v1 = *(char *)(v35 + 0x58);
      *(char *)(v35 + 0x58) = '\x01';
      LORelease();
      if (!v1) {
        v43 = *(long *)(v35 + 0x48);
        *(unsigned long *)(v35 + 0x48) = 0;
        *(char *)(v35 + 0x58) = v63;
        if (v43)
          (**(void **)(v43 + 8))(*(unsigned long *)(v35 + 0x50));
      }
      v35 = *(long *)*v55;
      *(long *)*v55 = v35 + -1;
      LORelease();
      if (v35 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a1[0x4c]);
      }
      if (v42 & 1) { // branch-flip
label_106258828:
        v22 = 6;
        v57 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
        if (((unsigned char *)a1)[0x26a] & 1) {
          __RNvXsa_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_8ReceiverINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtNtB1G_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB14_3ops4drop4Drop4dropB2c_(&v26);
          v35 = *(long *)*v26;
          *(long *)*v26 = v35 + -1;
          LORelease();
          if (v35 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v26);
          }
        }
        ((char *)a1)[0x26a] = 0;
        v31 = ((unsigned char *)a1)[0x26c];
label_1062589c8:
        if (v31 & 1) {
          if (a1[0x3f])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x40],a1[0x3f] << 6,8);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&a1[0x42]);
        }
        if (((unsigned char *)a1)[0x26b] & 1) {
          __RNvXs2_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb19merge_base_resolver19LocalBaseResolutionNtCs6SvTSpOxgPN_6anyhow5ErrorEENtNtNtB12_3ops4drop4Drop4dropB1D_(&a1[0x4b]);
          v35 = *(long *)a1[0x4b];
          *(long *)a1[0x4b] = v35 + -1;
          LORelease();
          if (v35 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&a1[0x4b]);
          }
        }
label_1062577ac:
        v25 = (char (*)[16])*(unsigned long *)v132;
        v123 = *(unsigned long *)&v132[8];
        v119 = *(unsigned long *)v130;
        v120 = *(unsigned long *)&v130[8];
        v121 = *(unsigned long *)v131;
        v122 = *(unsigned long *)&v131[8];
        ((char *)a1)[0x269] = 1;
        v35 = -1;
      }
      else {
        if (!v51) {
          ((char *)a1)[0x26a] = 0;
          goto label_1062577ac;
        }
        v35 = *(long *)*v51;
        v57 = ((void **)*v51)[1];
        v50 = *(char (**)[16])v51[1];
        *(unsigned __int128 *)v132 = *(char (*)[16])((long)v51[1] + 8);
        v133 = ((long *)v51[2])[1];
        *(unsigned __int128 *)v130 = v51[3];
        *(unsigned __int128 *)v131 = v51[4];
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,0x50,8);
        ((char *)a1)[0x26a] = 0;
        v25 = (char (*)[16])*(unsigned long *)v132;
        v123 = *(unsigned long *)&v132[8];
        v119 = *(unsigned long *)v130;
        v120 = *(unsigned long *)&v130[8];
        v121 = *(unsigned long *)v131;
        v122 = *(unsigned long *)&v131[8];
        ((char *)a1)[0x269] = 1;
        if (v35 == -2) goto label_106257790;
      }
      v125 = v25;
      v126 = v123;
      v127 = v133;
      *(unsigned long *)&v11[8] = v120;
      *(unsigned long *)v11 = v119;
      *(unsigned long *)&v12[8] = v122;
      *(unsigned long *)v12 = v121;
      v124 = v133;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage12enqueue_readINtNtBM_6client18HistoryReadAttemptTINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtBM_5delta10TimelineIdIB2w_NtB1Y_22HistoryUploadPlanEntryEEEIB2w_NtB1Y_20OutgoingHistoryDeltaEINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetB33_INtNtB4_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENCNCNvMsY_B1Y_NtB1Y_6Client49push_outgoing_history_deltas_with_remote_versions0s_0ENCNCINvB6N_12read_historyB2u_B6H_E00E0EBM_(&a1[0x3f]);
      ((char *)a1)[0x1f1] = 0;
label_106257800:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7storage20TransactionalStorageEBF_(&a1[0x19]);
      v49 = v127;
      v43 = v126;
      v47 = v125;
      memcpy(&v64,&v12,0x10);
      memcpy(&v6,&v11,0x10);
      *(char *)&a1[0x3e] = 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client12read_historyTINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtBM_5delta10TimelineIdIB1H_NtBK_22HistoryUploadPlanEntryEEEIB1H_NtBK_20OutgoingHistoryDeltaEINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetB2e_INtNtB4_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENCNCNvBG_49push_outgoing_history_deltas_with_remote_versions0s_0E0EBM_(&a1[0x12]);
      if (v35 == -1) {
        v43 = a1[1];
        v35 = -1;
        goto label_106256e30;
      }
      ((char *)a1)[0x89] = 1;
      a1[0x13] = v35;
      a1[0x14] = (long)v57;
      a1[0x15] = (long)v50;
      a1[0x16] = (long)v47;
      a1[0x17] = v43;
      a1[0x18] = v49;
      *(char (*)[16])&a1[0x1b2] = *(unsigned __int128 *)v6;
      *(char (*)[16])&a1[0x1b4] = *(unsigned __int128 *)v64;
      if ((a1[0x1b5]) && (2 <= dat_109a3e0f8)) {
        ((unsigned int *)&v18)[1] = (unsigned int)((unsigned long)&a1[6] >> 0x20);
        *(unsigned int *)&v18 = SUB84(&a1[6],0);
        v68 = 0x1062b7a;
        v67 = 'l';
        v69 = &a1[0x1b2];
        v71 = 0x106300b;
        v70 = 0xd8;
        v19 = NULL;
        v90 = 0xf;
        v93 = (char (**)[16])&v18;
        v92 = 0x10943c27a;
        v82 = 0;
        v17 = 0;
        v84 = 0;
        v83 = 0x109217c4b;
        v86 = (char)((unsigned long)dat_106fe7060 >> 0x38);
        v85 = (undefined7)dat_106fe7060;
        v87 = dat_106fe7068;
        v21 = 0x109217c4b;
        v24 = "crates/deltadb/src/client.rs";
        v88 = dat_106fe70c0;
        v89 = dat_106fe70c8;
        v91 = dat_109219a00;
        v94 = &v19;
        v95 = 0x10994cbb0;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v20,&v17);
      }
      v35 = a1[0x18];
      if (v35) {
        if (2 <= dat_109a3e0f8) { // branch-flip
          v134 = (unsigned int)((unsigned long)v35 >> 0x20);
          v22 = (unsigned int)v35;
          ((unsigned int *)&v18)[1] = (unsigned int)((unsigned long)&a1[6] >> 0x20);
          *(unsigned int *)&v18 = SUB84(&a1[6],0);
          v68 = 0x1062b7a;
          v67 = 0x6c;
          v69 = (unsigned int *)&v22;
          v71 = 0x106d3c2;
          v70 = 0x74;
          *(unsigned long *)&v27[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client20OutgoingHistoryDeltaENtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmtBJ_;
          *(unsigned long *)v27 = (unsigned long)&a1[0x16];
          v19 = NULL;
          v90 = 0xf;
          v93 = (char (**)[16])&v18;
          v92 = 0x10943c2e1;
          v82 = 0;
          v17 = 0;
          v84 = 0;
          v83 = 0x109217c4b;
          v86 = (char)((unsigned long)dat_106fe7060 >> 0x38);
          v85 = (undefined7)dat_106fe7060;
          v87 = dat_106fe7068;
          v21 = 0x109217c4b;
          v24 = "crates/deltadb/src/client.rs";
          v88 = dat_106fe70c0;
          v89 = dat_106fe70c8;
          v91 = dat_109219a08;
          v94 = &v19;
          v95 = 0x10994cbb0;
          __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v20,&v17);
          v37 = (unsigned long *)a1[0x17];
          v35 = a1[0x18];
          v68 = SUB167(dat_109948800,9);
          v67 = SUB161(dat_109948800,8);
          ((unsigned int *)&v18)[1] = SUB164(dat_109948800,4);
          *(unsigned int *)&v18 = SUB164(dat_109948800,0);
          v71 = SUB167(dat_109948810,9);
          v70 = SUB161(dat_109948810,8);
          v69 = SUB168(dat_109948810,0);
          if (v35) goto label_1062588ec;
        }
        else {
          v37 = (unsigned long *)a1[0x17];
          v68 = SUB167(dat_109948800,9);
          v67 = SUB161(dat_109948800,8);
          ((unsigned int *)&v18)[1] = SUB164(dat_109948800,4);
          *(unsigned int *)&v18 = SUB164(dat_109948800,0);
          v71 = SUB167(dat_109948810,9);
          v70 = SUB161(dat_109948810,8);
          v69 = SUB168(dat_109948810,0);
label_1062588ec:
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(&v18,v35,v27,1);
          do {
            v82 = (undefined7)((unsigned long)*v37 >> 8);
            v17 = (unsigned char)*v37;
            v84 = (char)((unsigned long)v37[1] >> 0x38);
            v83 = (undefined7)v37[1];
            *(unsigned __int128 *)v6 = *(char (*)[16])&v37[2];
            v87 = SUB168(*(unsigned __int128 *)v6,8);
            v86 = SUB161(*(unsigned __int128 *)v6,7);
            v85 = SUB167(*(unsigned __int128 *)v6,0);
            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v18,&v17);
            v37 = &v37[8];
            v35 -= 1;
          } while (v35);
        }
        v54 = (long *)CONCAT44(((unsigned int *)&v18)[1],(unsigned int)v18);
        v35 = CONCAT71(v68,v67);
        v43 = CONCAT71(v71,v70);
        v36 = &v54[v35 * -4 + -4];
        v55 = v36;
        if (v35)
          v55 = (long *)(v35 * 0x21 + 0x29);
        v66 = 0;
        if (v35)
          v66 = 8;
        if (v43) {
          v49 = *v54;
          v15 = &v54[1];
          v53 = CONCAT17(-(0 <= v49),CONCAT16(-('\0' <= (char)((unsigned long)v49 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v49 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v49 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v49 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v49 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v49 >> 8)),-('\0' <= (char)v49)))))))) & 0x8080808080808080;
          do {
            while (!v53) {
              v61 = &v15[1];
              v49 = *v15;
              v54 = &v54[-0x20];
              v53 = CONCAT17(-(0 <= v49),CONCAT16(-('\0' <= (char)((unsigned long)v49 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v49 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v49 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v49 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v49 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v49 >> 8)),-('\0' <= (char)v49)))))))) & 0x8080808080808080;
              v15 = v61;
            }
            v2 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
            v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
            v2 = LZCOUNT(v2 >> 0x20 | v2 << 0x20) & 0x78;
            v41 = *(unsigned long *)((long)v54 + v2 * -4 + -0x20);
            v1 = ((char *)v54)[v2 * -4 + -0x18];
            *(unsigned __int128 *)v6 = *(char (*)[16])((long)v54 + v2 * -4 + -0x17);
            v85 = (undefined7)((unsigned long)*(unsigned long *)((long)v54 + v2 * -4 + -8) >> 8);
            v84 = SUB161(*(unsigned __int128 *)v6,0xf);
            v83 = SUB167(*(unsigned __int128 *)v6,8);
            v82 = SUB167(*(unsigned __int128 *)v6,1);
            v17 = SUB161(*(unsigned __int128 *)v6,0);
            if (v1 == '\x02') break;
            v43 -= 1;
            v53 = v53 - 1 & v53;
            v69 = SUB168(*(unsigned __int128 *)v6,7);
            v68 = SUB167(*(unsigned __int128 *)v6,0);
            v71 = v85;
            v70 = v84;
            ((unsigned int *)&v18)[1] = (unsigned int)((unsigned long)v41 >> 0x20);
            *(unsigned int *)&v18 = (unsigned int)v41;
            v30 = a1[0x17];
            v49 = v30 + a1[0x18] * 0x40;
            v82 = (undefined7)((unsigned long)v30 >> 8);
            v17 = v30;
            v84 = (char)((unsigned long)v49 >> 0x38);
            v83 = (undefined7)v49;
            v86 = (char)((unsigned long)&v18 >> 0x38);
            v85 = SUB87(&v18,0);
            v67 = v1;
            __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB29_6filter6FilterINtNtNtB2d_5slice4iter4IterNtNtBY_6client20OutgoingHistoryDeltaENCNCNvMsY_B3I_NtB3I_6Client49push_outgoing_history_deltas_with_remote_versions0s1_0ENCB4j_s2_0EE9from_iterBY_(&v19,&v17);
            v134 = (unsigned int)((unsigned long)a1[6] >> 0x20);
            v22 = (unsigned int)a1[6];
            v136 = (undefined7)((unsigned long)a1[7] >> 8);
            v135 = a1[7];
            v5[8] = v67;
            *(unsigned long *)v5 = CONCAT44(((unsigned int *)&v18)[1],(unsigned int)v18);
            memcpy(&v5[9],&v68,7);
            v8[8] = v70;
            *(unsigned long *)v8 = (unsigned long)v69;
            memcpy(&v8[9],&v71,7);
            v84 = (char)((undefined7)v68 >> 0x30);
            v83 = SUB167(*(unsigned __int128 *)v5,8);
            v82 = (undefined7)(CONCAT44(((unsigned int *)&v18)[1],(unsigned int)v18) >> 8);
            v17 = (unsigned char)(unsigned int)v18;
            v87 = SUB168(*(unsigned __int128 *)v8,8);
            v86 = (char)((unsigned long)v69 >> 0x38);
            v85 = SUB87(v69,0);
            __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client39drain_confirmed_outgoing_history_deltas(*(long *)a1[9] + 0x10,&v22,&v17,&v19);
          } while (v43);
        }
        if ((v35) && (v55))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v55,v66);
      }
      v35 = a1[0x15];
      if (!v35) {
        v35 = 0;
        v57 = (void *)0x8;
        v43 = a1[0x1b3];
        goto label_106257c88;
      }
      v36 = &a1[0x1c];
      *v36 = 0;
      a1[0x19] = 0;
      a1[0x1a] = 8;
      a1[0x1b] = 0;
      a1[0x1d] = 8;
      a1[0x1e] = 0;
      *(unsigned short *)&a1[0x11] = 1;
      *(char *)&a1[0x12] = 0;
      v43 = a1[0x13];
      v55 = (long *)a1[0x14];
      v54 = v55;
      do {
        v15 = &v54[7];
        v19 = (char (*)[16])*v54;
        v101 = (void *)v54[1];
        *(unsigned __int128 *)v102 = *(char (*)[16])&v54[2];
        v49 = v54[4];
        if (v49 == -1) {
label_106257cb8:
          v53 = (long)&v55[v35 * 7] - (long)v15;
          if (v53) {
            v35 = 0;
            do {
              v49 = v15[v35 * 7 + 6];
              if (v49) {
                v45 = (unsigned long *)(v15[v35 * 7 + 5] + 0x40);
                do {
                  if (2 <= *v45)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-4],*v45 << 5,8);
                  v45 = &v45[10];
                  v49 -= 1;
                } while (v49);
              }
              if (v15[v35 * 7 + 4])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[v35 * 7 + 5],v15[v35 * 7 + 4] * 0x50,8);
              v35 += 1;
            } while (v35 != (v53 >> 3) * 0x6db6db6db6db6db7);
          }
          break;
        }
        ((unsigned int *)&v18)[1] = (unsigned int)((unsigned long)v19 >> 0x20);
        *(unsigned int *)&v18 = SUB84(v19,0);
        v68 = (undefined7)((unsigned long)v101 >> 8);
        v67 = (char)v101;
        v71 = SUB167(*(unsigned __int128 *)v102,9);
        v70 = SUB161(*(unsigned __int128 *)v102,8);
        v69 = SUB168(*(unsigned __int128 *)v102,0);
        v134 = (unsigned int)((unsigned long)v49 >> 0x20);
        v22 = (unsigned int)v49;
        *(unsigned __int128 *)v6 = *(char (*)[16])&v54[5];
        v138 = SUB167(*(unsigned __int128 *)v6,9);
        v137 = SUB161(*(unsigned __int128 *)v6,8);
        v136 = SUB167(*(unsigned __int128 *)v6,1);
        v135 = SUB161(*(unsigned __int128 *)v6,0);
        v30 = a1[10];
        if (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(v30,&v18) & 1)) {
          *(char *)&a1[0x12] = 1;
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client22HistoryUploadPlanEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v22);
          if (v49)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v136,v135),v49 * 0x50,8);
          goto label_106257cb8;
        }
        v24 = (char *)CONCAT44(v134,v22);
        v88 = (void *)CONCAT71(v136,v135);
        v89 = CONCAT71(v138,v137);
        v84 = (char)((unsigned long)v101 >> 0x38);
        v83 = SUB87(v101,0);
        v82 = (undefined7)((unsigned long)v19 >> 8);
        v17 = (unsigned char)v19;
        v87 = SUB168(*(unsigned __int128 *)v102,8);
        v86 = SUB161(*(unsigned __int128 *)v102,7);
        v85 = SUB167(*(unsigned __int128 *)v102,0);
        v49 = a1[0x1e];
        if (v49 == a1[0x1c])
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v36);
        v37 = (unsigned long *)(a1[0x1d] + v49 * 0x38);
        *v37 = CONCAT71(v82,v17);
        v37[1] = CONCAT17(v84,v83);
        v37[2] = CONCAT17(v86,v85);
        v37[3] = (unsigned long)v87;
        *(unsigned long *)&v10[8] = (unsigned long)v88;
        *(unsigned long *)v10 = (unsigned long)v24;
        *(char (*)[16])&v37[4] = *(unsigned __int128 *)v10;
        v37[6] = v89;
        a1[0x1e] = v49 + 1;
        v54 = v15;
      } while (v15 != &v55[v35 * 7]);
      if (v43)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v43 * 0x38,8);
      if (a1[0x1e]) {
        v99 = a1[6];
        v100 = a1[7];
        *(char *)&a1[0x11] = 0;
        v35 = a1[9];
        v43 = a1[10];
        memcpy(&v18,&v17,0xc58);
        memcpy(&a1[0x20],&v18,0xc58);
        a1[0x1ab] = v35;
        a1[0x1ac] = v43;
        a1[0x1ad] = *v36;
        a1[0x1ae] = a1[0x1d];
        a1[0x1af] = a1[0x1e];
        ((char *)a1)[0xd81] = 0;
        goto label_106257dd4;
      }
      goto label_10625835c;
    }
    *(unsigned __int128 *)v6 = (**(void **)**(unsigned long **)*a2)((*(unsigned long **)*a2)[1]);
    LOAcquire();
    v1 = v50[4][0];
    v50[4][0] = 1;
    LORelease();
    if (v1) {
      (**(void **)(SUB168(*(unsigned __int128 *)v6,0) + 0x18))(SUB168(*(unsigned __int128 *)v6,8));
      goto label_106257664;
    }
    if (*(long *)v50[3])
      (**(void **)(*(long *)v50[3] + 0x18))(*(unsigned long *)&v50[3][8]);
    *(long *)v50[3] = SUB168(*(unsigned __int128 *)v6,0);
    *(long *)&v50[3][8] = SUB168(*(unsigned __int128 *)v6,8);
    v50[4][0] = v63;
    if (v50[6][0]) goto label_106257664;
    ((char *)a1)[0x269] = 3;
label_106257790:
    v32 = 5;
  }
  else {
    if (!v31) {
      ((char *)a1)[0x1f1] = 0;
      v73 = a1[0x28];
      v74 = a1[0x29];
      *(unsigned __int128 *)v6 = *(char (*)[16])&a1[0x14];
      ((unsigned int *)&v18)[1] = (unsigned int)((unsigned long)a1[0x12] >> 0x20);
      *(unsigned int *)&v18 = (unsigned int)a1[0x12];
      v68 = (undefined7)((unsigned long)a1[0x13] >> 8);
      v67 = a1[0x13];
      v71 = SUB167(*(unsigned __int128 *)v6,9);
      v70 = SUB161(*(unsigned __int128 *)v6,8);
      v69 = SUB168(*(unsigned __int128 *)v6,0);
      *(unsigned __int128 *)v27 = *(char (*)[16])&a1[0x16];
      v72 = a1[0x18];
      __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage4readTINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB8_5delta10TimelineIdIB1a_NtNtB8_6client22HistoryUploadPlanEntryEEEIB1a_NtB2d_20OutgoingHistoryDeltaEINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetB1H_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENCNCINvMsY_B2d_NtB2d_6Client12read_historyB18_NCNCNvB5Q_49push_outgoing_history_deltas_with_remote_versions0s_0E0s_0EB8_(&v19,&a1[0x19],&v18,0x109949680);
      a1[0x47] = v107;
      a1[0x48] = v108;
      a1[0x49] = v109;
      a1[0x4a] = v110;
      a1[0x4b] = v111;
      a1[0x4c] = v112;
      a1[0x4d] = v113;
      a1[0x3f] = (long)v19;
      a1[0x40] = (long)v101;
      a1[0x41] = *(unsigned long *)v102;
      a1[0x42] = *(unsigned long *)&v102[8];
      a1[0x43] = v103;
      a1[0x44] = v104;
      a1[0x45] = v105;
      a1[0x46] = v106;
      v31 = v113 >> 8;
      if (v113 >> 8 & 0xff) goto label_106256f14;
label_106256fe4:
      ((unsigned short *)a1)[0x135] = 0x100;
      ((char *)a1)[0x26c] = 1;
      if (!(*(unsigned char *)&a1[0x4d] & 1)) goto label_106258990;
      if (*(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0)) goto label_106258978;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v50 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
      if (!v50) goto label_106258960;
      *(unsigned long *)&v64[8] = 1;
      *(unsigned long *)v64 = 1;
      *v50 = *(unsigned __int128 *)v64;
      *(unsigned long *)v50[1] = 0;
      v50[2][8] = 0;
      *(unsigned long *)v50[3] = 0;
      v50[4][0] = 0;
      *(unsigned long *)&v50[4][8] = 0;
      v50[5][8] = 0;
      v50[6][0] = 0;
      v35 = *(long *)*v50;
      *(long *)*v50 = v35 + 1;
      if (v35 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x106258a0c))();
        return;
      }
      ((char *)a1)[0x26a] = 1;
      v25 = v50;
      ((char *)a1)[0x26c] = 0;
      *(unsigned __int128 *)v27 = *(char (*)[16])&a1[0x43];
      v72 = a1[0x45];
      v73 = a1[0x46];
      v74 = a1[0x47];
      *(unsigned __int128 *)v64 = *(char (*)[16])&a1[0x3f];
      *(unsigned __int128 *)v6 = *(char (*)[16])&a1[0x41];
      v68 = SUB167(*(unsigned __int128 *)v64,9);
      v67 = SUB161(*(unsigned __int128 *)v64,8);
      ((unsigned int *)&v18)[1] = SUB164(*(unsigned __int128 *)v64,4);
      *(unsigned int *)&v18 = SUB164(*(unsigned __int128 *)v64,0);
      v71 = SUB167(*(unsigned __int128 *)v6,9);
      v70 = SUB161(*(unsigned __int128 *)v6,8);
      v69 = SUB168(*(unsigned __int128 *)v6,0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
      if (!v47) goto label_10625896c;
      *(unsigned long *)v47[2] = *(unsigned long *)v27;
      *(unsigned long *)&v47[2][8] = *(unsigned long *)&v27[8];
      *(long *)v47[3] = v72;
      *(long *)&v47[3][8] = v73;
      *(long *)v47[4] = v74;
      *(unsigned int *)&v4[4] = ((unsigned int *)&v18)[1];
      *(unsigned int *)v4 = (unsigned int)v18;
      v4[8] = v67;
      memcpy(&v4[9],&v68,7);
      v7[8] = v70;
      *(unsigned long *)v7 = (unsigned long)v69;
      memcpy(&v7[9],&v71,7);
      *v47 = *(unsigned __int128 *)v4;
      v47[1] = *(unsigned __int128 *)v7;
      v72 = a1[0x48];
      ((char *)a1)[0x26b] = 0;
      ((unsigned int *)&v18)[1] = 0;
      *(unsigned int *)&v18 = 0;
      v68 = (undefined7)((unsigned long)v47 >> 8);
      v67 = (char)v47;
      v69 = (long *)0x109948c70;
      *(unsigned long *)&v27[8] = a1[0x4a];
      *(unsigned long *)v27 = (unsigned long)v50;
      v73 = CONCAT44(((unsigned int *)&v73)[1],*(unsigned int *)&a1[0x49]);
      __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkE4sendB11_(&v22,a1[0x4b],&v18);
      v16 = v143;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEB12_(&v22);
      if (v16 != -2) goto label_106258770;
      ((char *)a1)[0x26a] = 0;
      a1[0x4c] = (long)v50;
      if (!v50[6][0]) goto label_106257108;
      goto label_106257178;
    }
    if (v31 != 3) {
      __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949698);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v50);
    }
    v31 = ((unsigned char *)a1)[0x269];
    if (!v31) goto label_106256fe4;
label_106256f14:
    if (v31 != 3) goto label_1062589fc;
    v50 = (char (*)[16])a1[0x4c];
    if (v50[6][0]) { // branch-flip
label_106257178:
      v55 = &a1[0x4c];
      LOAcquire();
      v1 = v50[2][8];
      v50[2][8] = '\x01';
      LORelease();
      if (v1) { // branch-flip
        v42 = 1;
        v35 = *v55;
        *(char *)(v35 + 0x60) = 1;
        LOAcquire();
        v1 = *(char *)(v35 + 0x40);
        *(char *)(v35 + 0x40) = '\x01';
        LORelease();
      }
      else {
        v35 = *(long *)v50[1];
        *(unsigned long *)v50[1] = 0;
        if (v35 == 1) {
          v51 = *(char (**)[16])&v50[1][8];
          v57 = *(void **)v50[2];
        }
        v42 = (unsigned int)v35 ^ 1;
        v50[2][8] = v63;
        v35 = *v55;
        *(char *)(v35 + 0x60) = 1;
        LOAcquire();
        v1 = *(char *)(v35 + 0x40);
        *(char *)(v35 + 0x40) = '\x01';
        LORelease();
      }
      if (!v1) {
        v43 = *(long *)(v35 + 0x30);
        *(unsigned long *)(v35 + 0x30) = 0;
        *(char *)(v35 + 0x40) = v63;
        if (v43)
          (**(void **)(v43 + 0x18))(*(unsigned long *)(v35 + 0x38));
      }
      LOAcquire();
      v1 = *(char *)(v35 + 0x58);
      *(char *)(v35 + 0x58) = '\x01';
      LORelease();
      if (!v1) {
        v43 = *(long *)(v35 + 0x48);
        *(unsigned long *)(v35 + 0x48) = 0;
        *(char *)(v35 + 0x58) = v63;
        if (v43)
          (**(void **)(v43 + 8))(*(unsigned long *)(v35 + 0x50));
      }
      v35 = *(long *)*v55;
      *(long *)*v55 = v35 + -1;
      LORelease();
      if (v35 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a1[0x4c]);
      }
      if (v42 & 1) {
label_106258770:
        *(unsigned int *)&v18 = 6;
        v57 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v18);
        if (((unsigned char *)a1)[0x26a] & 1) {
          __RNvXsa_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_8ReceiverINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtNtB1G_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB14_3ops4drop4Drop4dropB2c_(&v25);
          v35 = *(long *)*v25;
          *(long *)*v25 = v35 + -1;
          LORelease();
          if (v35 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
          }
        }
        ((char *)a1)[0x26a] = 0;
        if (!(((unsigned char *)a1)[0x26c] & 1)) goto label_1062587e8;
        goto label_1062587c8;
      }
      if (!v51) {
        ((char *)a1)[0x26a] = 0;
        goto label_1062572b4;
      }
      v35 = *(long *)*v51;
      v57 = ((void **)*v51)[1];
      v50 = *(char (**)[16])v51[1];
      v119 = ((long *)v51[1])[1];
      v120 = *(long *)v51[2];
      v121 = ((long *)v51[2])[1];
      *(unsigned __int128 *)v23 = v51[3];
      *(unsigned __int128 *)v128 = v51[4];
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,0x50,8);
      ((char *)a1)[0x26a] = 0;
      *(unsigned long *)&v132[8] = v120;
      *(unsigned long *)v132 = v119;
      ((char *)a1)[0x269] = 1;
      if (v35 != -3) goto label_1062572dc;
    }
    else {
label_106257108:
      *(unsigned __int128 *)v6 = (**(void **)**(unsigned long **)*a2)((*(unsigned long **)*a2)[1]);
      LOAcquire();
      v1 = v50[4][0];
      v50[4][0] = 1;
      LORelease();
      if (v1) {
        (**(void **)(SUB168(*(unsigned __int128 *)v6,0) + 0x18))(SUB168(*(unsigned __int128 *)v6,8));
        goto label_106257178;
      }
      if (*(long *)v50[3])
        (**(void **)(*(long *)v50[3] + 0x18))(*(unsigned long *)&v50[3][8]);
      *(long *)v50[3] = SUB168(*(unsigned __int128 *)v6,0);
      *(long *)&v50[3][8] = SUB168(*(unsigned __int128 *)v6,8);
      v50[4][0] = v63;
      if (v50[6][0]) goto label_106257178;
      ((char *)a1)[0x269] = 3;
    }
    v32 = 3;
  }
label_106257794:
  *(char *)&a1[0x3e] = v32;
  *a0 = -2;
  v33 = 3;
label_106258748:
  ((char *)a1)[0x8a] = v33;
  return;
}

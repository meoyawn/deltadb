// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::message_content_from_thread_content
// Address: 0x103561e88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsdNV5Aq88hmr_5agent35message_content_from_thread_content(unsigned long *a0,char (*a1)[16]) // return-dupe x6
{
  char v1 [16]; // q0 | q2 | ram 0x107eb0f5f | ram 0x107eb0f64 | stack - 0x240
  char v2 [16]; // q0 | stack - 0x261 | stack - 0x263 | stack - 0x264 | stack - 0x268 | stack - 0x269 | stack - 0x26b | stack - 0x26c | stack - 0x26d | stack - 0x26f | stack - 0x270
  char v3 [16]; // q1 | stack - 0x254 | stack - 0x258 | stack - 0x259 | stack - 0x260
  char v4 [16]; // q0 | stack - 0x110
  char v5 [16]; // q1 | stack - 0x100 | stack - 0x230
  char v6 [16]; // q1 | q3 | ram 0x1096ec218 | stack - 0xc8 | x1:x0
  unsigned int v7; // stack - 0x268
  unsigned int v8; // stack - 0x268
  char v9; // stack - 0x264
  unsigned short v10; // stack - 0x263
  unsigned short v11; // stack - 0x263
  char v12; // stack - 0x261
  char v13; // stack - 0x261
  undefined7 v14; // stack - 0x260
  undefined7 v15; // stack - 0x260
  char v16; // stack - 0x259
  char v17; // stack - 0x259
  long v18; // d1 | stack - 0x1f0 | x8
  unsigned char v19; // stack - 0x270 | w27
  char v20 [16]; // q0 | ram 0x107bc1a10 | stack - 0xd0 | x1:x0 | x8
  undefined4 v21; // stack - 0x88 | w8
  undefined4 v22; // ram 0x1096ec2a1 | stack - 0x1a8 | stack - 0x80 | stack - 0x88 | w8 | w9
  unsigned int v23; // stack - 0x258 | w23
  char v24 [16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | stack - 0x259 | stack - 0x260 | x22 | x23 | x8
  long *v25; // stack - 0x178 | stack - 0x1e8 | x0
  char v26 [17]; // stack - 0x71
  unsigned int v27; // stack - 0x1a8 | stack - 0x268
  long v28; // stack - 0x140 | x0
  unsigned long v29; // stack - 0xe8
  char (*v30)[16]; // stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0xb8 | stack - 0xc8 | x0 | x21 | x22 | x23 | x24 | x26 | x27 | x9
  char (*v31)[16]; // stack - 0x188 | stack - 0x280 | stack - 0x290 | stack - 0xb0 | x26 | x9
  char (*v32)[16]; // stack - 0x130 | stack - 0x198 | stack - 0x268 | stack - 0x280 | stack - 0xd0 | x24 | x26 | x8
  long v33; // stack - 0x268 | tmp_ldxn | x8
  int v34; // w0
  unsigned long *v35; // x0 | x20
  struct_15 *v36; // x0
  char (*v37)[16]; // stack - 0x180 | stack - 0x248 | stack - 0x268 | stack - 0xa8 | stack - 0xb0 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x28 | x8
  long *v38; // stack - 0x178 | stack - 0x1e8 | x0 | x19
  char *v39; // x0 | x20
  struct_16 *v40; // x0
  char (*v41)[16]; // stack - 0x188 | stack - 0x250 | stack - 0x260 | stack - 0x270 | stack - 0x280 | stack - 0xb0 | x0 | x20 | x21 | x28 | x9
  char (*v42)[16]; // stack - 0x180 | stack - 0x240 | stack - 0x248 | stack - 0x260 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | stack - 0xe0 | x0 | x20 | x22 | x23 | x24 | x26 | x27
  undefined8 v43; // d0 | q0 | stack - 0x128 | stack - 0x250 | x0 | x23 | x24 | x26 | x8
  void *v44; // stack - 0xc0 | x0 | x23
  unsigned long v45; // x8 | x9
  char (*v46)[16]; // stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x188 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0xa8 | stack - 0xb0 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  char (*v47)[16]; // stack - 0x180 | stack - 0x268 | stack - 0xa8 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x28 | x8
  char (*v48)[16]; // stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0x268 | stack - 0xa8 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | x0 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  char (*v49)[16]; // stack - 0x250 | stack - 0x270 | x20 | x21
  char (*v50)[16]; // stack - 0x128 | stack - 0x190 | stack - 0x260 | stack - 0xb8 | stack - 0xc8 | stack - 0xd0 | x21 | x22 | x23 | x24 | x26 | x27 | x9
  char (*v51)[16]; // stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0x288 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x9
  char v52; // stack - 0x264 | w25
  long **v53; // x1 | x25
  char (*v54)[16]; // stack - 0x188 | stack - 0x198 | stack - 0x290 | x0 | x26 | x9
  char (*v55)[16]; // stack - 0x128 | stack - 0x188 | stack - 0x190 | stack - 0x260 | stack - 0x290 | stack - 0xb8 | stack - 0xc8 | stack - 0xe0 | x0 | x10 | x21 | x22 | x23 | x24 | x26 | x27 | x28 | x9
  char (*v56)[16]; // stack - 0x248 | stack - 0x268 | stack - 0xb0 | stack - 0xc0 | x20 | x21 | x28 | x8
  unsigned long v57; // d1 | q0
  unsigned long v58; // q1
  char v59 [16]; // q4 | stack - 0x230
  char (*v60)[16]; // stack - 0x120 | stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0x288 | stack - 0xa8 | stack - 0xc8 | x10 | x20 | x21 | x22 | x24 | x26 | x9
  char (*v61)[16]; // stack - 0x130 | stack - 0x188 | stack - 0x198 | stack - 0x238 | stack - 0x268 | stack - 0x280 | stack - 0xb0 | stack - 0xd0 | x0 | x24 | x26 | x8 | x9
  char v62; // stack - 0x274 | w22 | w23 | w8
  unsigned short v63; // stack - 0x26f
  char v64; // stack - 0x26d | stack - 0x75 | stack - 0x7d | stack - 0x85
  char v65; // stack - 0x19d | stack - 0x26c
  unsigned short v66; // stack - 0x26b
  char v67; // stack - 0x269
  char v68; // stack - 0x1a5 | stack - 0x264
  unsigned short v69; // stack - 0x263
  char v70; // stack - 0x261
  undefined7 v71; // stack - 0x260
  char v72; // stack - 0x259
  unsigned int v73; // stack - 0x254 | stack - 0x75 | w8
  unsigned int v74; // stack - 0x250 | w23
  unsigned int v75; // stack - 0x24c | stack - 0x75 | w8
  char (*v76)[16]; // d0 | ram 0x107397500 | stack - 0x248 | stack - 0x268 | x26 | x28 | x8
  char (*v77)[16]; // q0 | ram 0x107397508 | stack - 0x240 | x26
  char (*v78)[16]; // stack - 0x238 | x8
  unsigned long v79; // stack - 0x230
  unsigned long v80; // d0 | ram 0x107eb0ba0 | stack - 0x228 | x8
  unsigned long v81; // d3 | stack - 0x220
  char *v82; // q3 | stack - 0x218 | x10
  char *v83; // d2 | stack - 0x210 | x8
  unsigned long v84; // q2 | stack - 0x208
  unsigned long v85; // stack - 0x200 | x8
  long *v86; // q1 | stack - 0x1e8 | x0
  unsigned long v87; // d0 | stack - 0x1e0
  unsigned long v88; // q0 | stack - 0x1d8
  char v89 [16]; // q0 | stack - 0x1d0
  unsigned long v90; // d2 | stack - 0x1c0
  unsigned long v91; // q2 | stack - 0x1b8
  unsigned long v92; // stack - 0x1b0 | x8
  char v93; // stack - 0x1a5
  undefined3 v94; // ram 0x1096ec2a5 | stack - 0x1a4 | stack - 0x7c
  char v95; // stack - 0x19d
  undefined3 v96; // stack - 0x19c
  char (*v97)[16]; // stack - 0x128 | stack - 0x190 | stack - 0x260 | stack - 0xc8 | x21 | x22 | x24 | x9
  char (*v98)[16]; // stack - 0x180 | stack - 0xa8 | stack - 0xc8 | x20 | x22 | x24 | x26
  unsigned long v99; // stack - 0x170
  unsigned long v100; // stack - 0x168
  unsigned long v101; // stack - 0x138 | x1 | x8
  char (*v102)[16]; // d1 | stack - 0x120 | x24
  unsigned long v103; // q1 | stack - 0x118
  unsigned long v104; // stack - 0x228 | stack - 0xf0 | x8
  char (*v105)[16]; // stack - 0xe0 | x0
  unsigned long v106; // stack - 0xd8 | x8
  char (*v107)[16]; // stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0x288 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x20 | x21 | x22 | x23 | x24 | x26 | x28 | x8 | x9
  char (*v108)[16]; // stack - 0x188 | stack - 0x280 | stack - 0xb0 | x28 | x9
  char (*v109)[16]; // stack - 0x180 | stack - 0xa8 | x20 | x24 | x26
  char v110; // stack - 0x85
  undefined3 v111; // stack - 0x84
  undefined3 v112; // stack - 0x7c
  unsigned int v113; // stack - 0x78 | w8
  undefined3 v114; // stack - 0x74
  undefined4 v115; // stack - 0x1a0 | w8
  undefined4 v116; // stack - 0x1a8 | stack - 0x80 | w8
  
  v17 = v72;
  v14 = v71;
  v12 = v70;
  v10 = v69;
  v52 = v68;
  v7 = v27;
  v55 = (char (*)[16])0x8000000000000004;
  v45 = *(unsigned long *)*a1 ^ 0x8000000000000000;
  if (0 <= (long)*(unsigned long *)*a1)
    v45 = 4;
  if (3 <= (long)v45) { // branch-flip
    if (5 <= (long)v45) { // branch-flip
      if (v45 != 5) { // branch-flip
        v46 = (char (*)[16])&v21;
        v56 = (char (*)[16])&v22;
        v33 = *(long *)&(*a1)[8];
        v55 = &a1[1];
        v51 = *(char (**)[16])*v55;
        v50 = *(char (**)[16])&a1[1][8];
        v37 = *(char (**)[16])a1[2];
        v42 = *(char (**)[16])&a1[2][8];
        v41 = *(char (**)[16])a1[3];
        v47 = *(char (**)[16])&a1[3][8];
        if (2 <= v33) {
          v68 = (char)((unsigned long)v37 >> 0x20);
          v9 = v68;
          v70 = (char)((unsigned long)v37 >> 0x38);
          v13 = v70;
          v69 = (unsigned short)((unsigned long)v37 >> 0x28);
          v11 = v69;
          v27 = SUB84(v37,0);
          v8 = v27;
          v72 = (char)((unsigned long)v42 >> 0x38);
          v16 = v72;
          v71 = SUB87(v42,0);
          v15 = v71;
          a1 = v42;
          v27 = v7;
          v68 = v52;
          v69 = v10;
          v70 = v12;
          v71 = v14;
          if (v33 != 2) { // branch-flip
            if (v33 == 3) {
              v72 = v17;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v23,0x107eb0f24,0x1f);
              v94 = dat_1096ec2a5;
              v22 = dat_1096ec2a1;
              a1 = (char (*)[16])(unsigned long)(unsigned char)v23;
              v114 = (undefined3)((unsigned int)v73 >> 8);
              v113._0_3_ = (undefined3)((unsigned int)v23 >> 8);
              ((char *)&v113)[3] = (char)v73;
              v55 = (char (*)[16])0xfe;
              v62 = 0x18;
              v47 = v37;
              v48 = (char (*)[16])0x6;
              v60 = v50;
              v46 = (char (*)[16])0x107eb0f74;
              v42 = v76;
              v37 = (char (*)[16])CONCAT44(v75,v74);
              v61 = v51;
              goto label_103562c08;
            }
            v32 = v51;
            v97 = v50;
            v31 = v41;
            v98 = v47;
            if (v42 <= (char (*)[16])0x17) {
              v67 = 0;
              v66 = 0;
              v65 = 0;
              v64 = 0;
              v63 = 0;
              v19 = 0;
              v69 = 0;
              v68 = 0;
              v27 = 0;
              v71 = 0;
              v70 = 0;
              memcpy(&v19,&v37[1],(unsigned long)v42);
              v111 = SUB43(CONCAT22(v66,CONCAT11(v65,v64)) >> 8,0);
              v21 = CONCAT13(v64,CONCAT21(v63,v19));
              v49 = (char (*)[16])CONCAT26(v69,CONCAT15(v68,CONCAT41(v27,v67)));
              v55 = (char (*)[16])CONCAT71(v71,v70);
label_103562458:
              v19 = 0x19;
              v33 = *(long *)*v37;
              *(long *)*v37 = v33 + -1;
              LORelease();
              v27 = v8;
              v68 = v9;
              v69 = v11;
              v70 = v13;
              v71 = v15;
              if (v33 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v27);
              }
              v37 = v49;
              v50 = v55;
              v42 = v55;
              goto label_1035626c4;
            }
            if ((char (*)[16])0xa1 <= v42) {
label_1035626c0:
              a1 = (char (*)[16])0x19;
              v72 = v17;
label_1035626c4:
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
              v55 = v50;
              if (!v41) goto label_103562d58;
              v55 = (char (*)[16])(*dat_1099fcff8)();
              if (v55[1][0] != '\x01') goto label_103562d64;
              v28 = *(long *)*v55;
              v101 = *(unsigned long *)&(*v55)[8];
              v50 = v42;
              goto label_103562700;
            }
            v55 = NULL;
            v46 = v42;
            if ((char (*)[16])0x20 <= v42)
              v46 = (char (*)[16])0x20;
            do {
              if ((*v55)[(long)v37[1]] != '\n') goto label_103562690;
              v55 = (char (*)[16])&(*v55)[1];
            } while (v46 != v55);
            v55 = v46;
label_103562690:
            if (0x80 < (unsigned long)((long)v42 - (long)v55)) goto label_1035626c0;
            v46 = v41;
            v48 = v47;
            if (v55 <= v42) {
              v46 = v55;
              do {
                if (v42 == v46) {
                  if (((long)v42 - (long)v55) + 0x20UL < -(long)v55 + 0x20U) goto label_103562dc8;
                  v49 = (char (*)[16])(-(long)v55 + 0x107eb1670);
                  a1 = (char (*)[16])0x18;
                  v55 = v42;
                  goto label_103562458;
                }
                v39 = *v46;
                v46 = (char (*)[16])&(*v46)[1];
              } while (v39[(long)v37[1]] == ' ');
              goto label_1035626c0;
            }
label_103562db4:
            v98 = v48;
            v31 = v46;
            v72 = v17;
            __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v55,v42,v42,0x1096ec6c8);
            v17 = v72;
label_103562dc8:
            v72 = v17;
            v55 = (char (*)[16])__RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(0x107eb1650,0xa0);
          }
          else {
            if (v50 <= (char (*)[16])0x17) {
              v67 = 0;
              v66 = 0;
              v65 = 0;
              v64 = 0;
              v63 = 0;
              v19 = 0;
              v69 = 0;
              v68 = 0;
              v27 = 0;
              v71 = 0;
              v70 = 0;
              memcpy(&v19,&v51[1],(unsigned long)v50);
              v112 = SUB43(CONCAT22(v66,CONCAT11(v65,v64)) >> 8,0);
              v116 = CONCAT13(v64,CONCAT21(v63,v19));
              v55 = (char (*)[16])CONCAT26(v69,CONCAT15(v68,CONCAT41(v27,v67)));
              v62 = SUB81(v50,0);
              v46 = (char (*)[16])CONCAT71(v71,v70);
label_1035623d8:
              v70 = (char)((unsigned long)v51 >> 0x38);
              v69 = (unsigned short)((unsigned long)v51 >> 0x28);
              v68 = (char)((unsigned long)v51 >> 0x20);
              v27 = SUB84(v51,0);
              v72 = (char)((unsigned long)v50 >> 0x38);
              v71 = SUB87(v50,0);
              v19 = 0x19;
              v33 = *(long *)*v51;
              *(long *)*v51 = v33 + -1;
              LORelease();
              if (v33 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v27);
              }
              v50 = v46;
              v51 = v55;
label_1035625dc:
              if (v42 <= (char (*)[16])0x17) {
                v67 = 0;
                v66 = 0;
                v65 = 0;
                v64 = 0;
                v63 = 0;
                v19 = 0;
                v69 = 0;
                v68 = 0;
                v27 = 0;
                v71 = 0;
                v70 = 0;
                memcpy(&v19,&v37[1],(unsigned long)v42);
                v114 = (undefined3)(CONCAT22(v66,CONCAT11(v65,v64)) >> 8);
                v113 = CONCAT13(v64,CONCAT21(v63,v19));
                v55 = (char (*)[16])CONCAT26(v69,CONCAT15(v68,CONCAT41(v27,v67)));
                v42 = (char (*)[16])CONCAT71(v71,v70);
label_103562624:
                v19 = 0x19;
                v33 = *(long *)*v37;
                *(long *)*v37 = v33 + -1;
                LORelease();
                v27 = v8;
                v68 = v9;
                v69 = v11;
                v70 = v13;
                v71 = v15;
                v72 = v16;
                if (v33 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v27);
                }
                v37 = v55;
                goto label_1035628f8;
              }
              if (v42 <= (char (*)[16])0xa0) {
                v55 = NULL;
                v46 = v42;
                if ((char (*)[16])0x20 <= v42)
                  v46 = (char (*)[16])0x20;
                do {
                  if ((*v55)[(long)v37[1]] != '\n') goto label_1035628b4;
                  v55 = (char (*)[16])&(*v55)[1];
                } while (v46 != v55);
                v55 = v46;
label_1035628b4:
                if ((unsigned long)((long)v42 - (long)v55) <= 0x80) {
                  v17 = v72;
                  v46 = v31;
                  v48 = v98;
                  if (v42 < v55) goto label_103562db4;
                  v46 = v55;
                  do {
                    if (v42 == v46) {
                      if (((long)v42 - (long)v55) + 0x20UL < -(long)v55 + 0x20U) goto label_103562dc8;
                      v55 = (char (*)[16])(-(long)v55 + 0x107eb1670);
                      a1 = (char (*)[16])0x18;
                      goto label_103562624;
                    }
                    v39 = *v46;
                    v46 = (char (*)[16])&(*v46)[1];
                  } while (v39[(long)v37[1]] == ' ');
                }
              }
              a1 = (char (*)[16])0x19;
label_1035628f8:
              v94 = v112;
              v22 = v116;
              v55 = (char (*)[16])0xfe;
              v48 = v50;
              v60 = v47;
              v46 = v51;
              v61 = v41;
              goto label_103562c08;
            }
            if ((char (*)[16])0xa1 <= v50) {
label_1035625d4:
              v62 = 0x19;
              v72 = v17;
              goto label_1035625dc;
            }
            v55 = NULL;
            v46 = v50;
            if ((char (*)[16])0x20 <= v50)
              v46 = (char (*)[16])0x20;
            do {
              if ((*v55)[(long)v51[1]] != '\n') goto label_1035625a4;
              v55 = (char (*)[16])&(*v55)[1];
            } while (v46 != v55);
            v55 = v46;
label_1035625a4:
            if (0x80 < (unsigned long)((long)v50 - (long)v55)) goto label_1035625d4;
            v72 = v17;
            if (v55 <= v50) {
              v46 = v55;
              do {
                if (v50 == v46) {
                  if (((long)v50 - (long)v55) + 0x20UL < -(long)v55 + 0x20U) goto label_103562dc8;
                  v55 = (char (*)[16])(-(long)v55 + 0x107eb1670);
                  v62 = 0x18;
                  v46 = v50;
                  goto label_1035623d8;
                }
                v39 = *v46;
                v46 = (char (*)[16])&(*v46)[1];
              } while (v39[(long)v51[1]] == ' ');
              goto label_1035625d4;
            }
          }
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v55,v50,v50,0x1096ec6c8);
          (*(void *)SoftwareBreakpoint(1,0x103562df8))(); // jump-as-call, return-dupe
          return;
        }
        if (v33) {
          v60 = *(char (**)[16])a1[4];
          v48 = *(char (**)[16])&a1[4][8];
          if (!v51) {
            v55 = (char (*)[16])0xff;
            v42 = v47;
            goto label_103562c04;
          }
          *(unsigned __int128 *)v20 = *v55;
          v107 = v37;
          v30 = v42;
          v108 = v41;
          v109 = v47;
          __RNCNvCsdNV5Aq88hmr_5agent35message_content_from_thread_contents_0B3_(&v19,v20);
          v55 = (char (*)[16])(unsigned long)v19;
          v96 = SUB43(CONCAT13(v67,CONCAT21(v66,v65)) >> 8,0);
          v115 = CONCAT13(v65,CONCAT12(v64,v63));
          v62 = (char)v27;
          v94 = SUB43(CONCAT13(v70,CONCAT21(v69,v68)) >> 8,0);
          v22 = CONCAT13(v68,SUB43(v27,1));
          v46 = (char (*)[16])CONCAT17(v72,v71);
          v50 = (char (*)[16])CONCAT44(v73,v23);
          a1 = (char (*)[16])(unsigned long)(unsigned char)v74;
          v114 = (undefined3)((unsigned int)v75 >> 8);
          v113._0_3_ = (undefined3)((unsigned int)v74 >> 8);
          ((char *)&v113)[3] = (char)v75;
          v61 = v78;
          v42 = v77;
          v56 = v76;
          goto label_103562c04;
        }
        *(unsigned __int128 *)v24 = *v55;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
        v47 = v37;
        v55 = v42;
        if (v35) {
          *(unsigned __int128 *)v20 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsdNV5Aq88hmr_5agent(&v51[1],v50);
          v67 = (char)((unsigned long)v20 >> 0x38);
          v66 = (unsigned short)((unsigned long)v20 >> 0x28);
          v65 = (char)((unsigned long)v20 >> 0x20);
          v64 = (char)((unsigned long)v20 >> 0x18);
          v63 = (unsigned short)((unsigned long)v20 >> 8);
          v19 = (unsigned char)v20;
          v70 = 0;
          v69 = 0;
          v68 = 1;
          v27 = 0x3579090;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v35[1],0x107eb0e81,&v19);
          *v35 = 0x8000000000000001;
          *a0 = 1;
          a0[1] = (unsigned long)v35;
          a0[2] = 1;
          v33 = *(long *)*v51;
          *(long *)*v51 = v33 + -1;
          LORelease();
          if (v33 != 1)
            return;
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v24);
          return;
        }
      }
      else {
        v47 = *(char (**)[16])&(*a1)[8];
        v49 = *(char (**)[16])a1[1];
        v76 = *(char (**)[16])&a1[1][8];
        v67 = (char)((unsigned long)v49 >> 0x38);
        v66 = (unsigned short)((unsigned long)v49 >> 0x28);
        v65 = (char)((unsigned long)v49 >> 0x20);
        v64 = (char)((unsigned long)v49 >> 0x18);
        v63 = (unsigned short)((unsigned long)v49 >> 8);
        v19 = (unsigned char)v49;
        v70 = (char)((unsigned long)v76 >> 0x38);
        v69 = (unsigned short)((unsigned long)v76 >> 0x28);
        v68 = (char)((unsigned long)v76 >> 0x20);
        v27 = SUB84(v76,0);
        v72 = 0;
        v71 = 0;
        v73 = 0;
        v23 = 0;
        v75 = (unsigned int)((unsigned long)v49 >> 0x20);
        v74 = SUB84(v49,0);
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&v18,&v19);
        if (v18 == -1) {
          v25 = v86;
          v38 = v86;
          if (dat_109a3e0f8) {
            *(unsigned long *)&v24[8] = (unsigned long)__RNvXs3_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            *(unsigned long *)v24 = (long)&v25;
            *(unsigned long *)&v6[8] = 0;
            *(unsigned long *)v6 = *(unsigned long *)&v20[8];
            *(unsigned __int128 *)v20 = *(unsigned __int128 *)v6 << 0x40;
            v78 = (char (*)[16])0x107eb0f6f;
            v79 = 5;
            v82 = v24;
            v81 = 0x1093ae435;
            v67 = 0;
            v66 = 0;
            v65 = 0;
            v64 = 0;
            v63 = 0;
            v19 = 0;
            v70 = 0;
            v69 = 0;
            v68 = 1;
            v27 = 0x7eb0f6f;
            v72 = (char)((unsigned long)dat_10774e6b0 >> 0x38);
            v71 = (undefined7)dat_10774e6b0;
            v73 = (unsigned int)((unsigned long)dat_10774e6b8 >> 0x20);
            v23 = (unsigned int)dat_10774e6b8;
            v75 = 1;
            v74 = 0x9350fd7;
            v76 = dat_107397500;
            v77 = dat_107397508;
            v80 = dat_107eb0ba0;
            v83 = v20;
            v84 = 0x1096ed418;
            __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v26,&v19);
            v38 = v25;
          }
          *a0 = 0;
          a0[1] = 8;
          a0[2] = 0;
          if (*v38 != 1) { // branch-flip
            if ((!*v38) && (v38[2]))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38[1],v38[2],1);
          }
          else {
            v45 = v38[1] & 3;
            if (2 <= v45 - 2 && v45) {
              v33 = v38[1] - 1;
              v70 = (char)((unsigned long)v33 >> 0x38);
              v69 = (unsigned short)((unsigned long)v33 >> 0x28);
              v68 = (char)((unsigned long)v33 >> 0x20);
              v27 = (unsigned int)v33;
              v19 = 3;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v27);
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,0x28,8);
          if (!v47)
            return;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v47,1); // return-dupe
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = (struct_15 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
        if (v36) {
          v36->field_0x18 = v87;
          v36->field_0x20 = v88;
          *&v36->field_0x28 = *(unsigned __int128 *)v89;
          v36->field_0x38 = v90;
          v36->field_0x40 = v91;
          v36->field_0x48 = v92;
          v36->field_0x8 = v18;
          v36->field_0x10 = v86;
          v36->field_0x0 = 0x8000000000000007;
          *a0 = 1;
          a0[1] = (unsigned long)v36;
          a0[2] = 1;
          if (!v47)
            return;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v47,1);
          return;
        }
      }
    }
    else if (v45 != 3) { // branch-flip
      v49 = *(char (**)[16])&a1[9][8];
      v50 = *(char (**)[16])a1[10];
      *(unsigned __int128 *)v20 = *a1;
      v107 = *(char (**)[16])a1[1];
      v51 = *(char (**)[16])a1[3];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v37 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v37) {
        v33 = *(long *)*v49;
        *(long *)*v49 = v33 + 1;
        if (0 <= v33) {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v19,v20);
          v43 = *(unsigned long *)a1[2];
          v73 = (unsigned int)((unsigned long)*(unsigned long *)&a1[1][8] >> 0x20);
          v23 = (unsigned int)*(unsigned long *)&a1[1][8];
          v75 = (unsigned int)((unsigned long)v43 >> 0x20);
          v74 = (unsigned int)v43;
          v76 = *(char (**)[16])&a1[2][8];
          *(unsigned __int128 *)v6 = a1[2];
          *(unsigned short *)&v2[1] = v63;
          v2[0] = v19;
          v2[3] = v64;
          v2[4] = v65;
          *(unsigned short *)&v2[5] = v66;
          v2[7] = v67;
          *(unsigned int *)&v2[8] = v27;
          v2[0xc] = v68;
          *(unsigned short *)&v2[0xd] = v69;
          v2[0xf] = v70;
          v3[7] = v72;
          memcpy(&v3,&v71,7);
          *(unsigned int *)&v3[8] = v23;
          *(unsigned int *)&v3[0xc] = v73;
          v85 = *(unsigned long *)a1[9];
          v81 = *(unsigned long *)a1[7];
          v82 = *(char **)&a1[7][8];
          v83 = *(char **)a1[8];
          v84 = *(unsigned long *)&a1[8][8];
          *(unsigned long *)v37[5] = v81;
          *(char **)&v37[5][8] = v82;
          *(char **)v37[6] = v83;
          *(unsigned long *)&v37[6][8] = v84;
          *(unsigned __int128 *)v1 = a1[5];
          v59 = a1[6];
          v78 = SUB168(*(unsigned __int128 *)v1,8);
          v77 = SUB168(*(unsigned __int128 *)v1,0);
          v80 = SUB168(v59,8);
          v79 = SUB168(v59,0);
          v37[3] = *(unsigned __int128 *)v1;
          v37[4] = v59;
          v37[1] = *(unsigned __int128 *)v3;
          v37[2] = *(unsigned __int128 *)v6;
          *v37 = *(unsigned __int128 *)v2;
          *(unsigned long *)v37[7] = v85;
          *(char (**)[16])&v37[7][8] = v49;
          *(char (**)[16])v37[8] = v50;
          v67 = 0;
          v66 = 0;
          v65 = 0;
          v64 = 0;
          v63 = 0;
          v19 = 1;
          v70 = (char)((unsigned long)v37 >> 0x38);
          v69 = (unsigned short)((unsigned long)v37 >> 0x28);
          v68 = (char)((unsigned long)v37 >> 0x20);
          v27 = SUB84(v37,0);
          v72 = 0;
          v71 = 1;
          if (v51 != (char (*)[16])0xffffffffffffffff) { // branch-flip
            v39 = *(char **)&a1[3][8];
            v43 = *(unsigned long *)a1[4];
            v52 = a1[4][8];
          }
          else {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v39 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8);
            v42 = v55;
            if (!v39) goto label_103562d4c;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v40 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1b,1);
            if (!v40) {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1b);
label_103562e04:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
label_103562e10:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
label_103562e1c:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,2);
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v40->field_0x0 = dat_107eb0f54;
            v40->field_0x8 = CONCAT53(dat_107eb0f5f,dat_107eb0f5c);
            memcpy(&v1[5],&dat_107eb0f64,0xb);
            memcpy(&v1,&dat_107eb0f5f,5);
            *(char (*)[16])((long)&v40->field_0x8 + 3) = *(unsigned __int128 *)v1;
            *v39 = 0;
            *(unsigned long *)&v39[8] = 0x1b;
            *(struct_16 **)&v39[0x10] = v40;
            *(unsigned long *)&v39[0x18] = 0x1b;
            v52 = 1;
            v43 = 1;
            v51 = (char (*)[16])0x1;
          }
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent14MessageContentE8grow_oneBO_(&v19);
          v33 = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
          *(unsigned long *)(v33 + 0x88) = 0x8000000000000004;
          v57 = *(unsigned long *)&(*a1)[8];
          *(unsigned long *)(v33 + 0x90) = *(unsigned long *)*a1;
          *(unsigned long *)(v33 + 0x98) = v57;
          *(unsigned long *)(v33 + 0xa0) = *(unsigned long *)a1[1];
          *(char (**)[16])(v33 + 0xa8) = v51;
          *(char **)(v33 + 0xb0) = v39;
          *(unsigned long *)(v33 + 0xb8) = v43;
          *(char (**)[16])(v33 + 0xc0) = v49;
          *(char (**)[16])(v33 + 200) = v50;
          *(char *)(v33 + 0xd0) = v52;
          a0[2] = 2;
          *a0 = CONCAT17(v67,CONCAT25(v66,CONCAT14(v65,CONCAT13(v64,CONCAT21(v63,v19)))));
          a0[1] = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
          return;
        }
        (*(void *)SoftwareBreakpoint(1,0x103562df8))();
        return;
      }
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v35) {
        v43 = *(unsigned long *)a1[1];
        v35[1] = *(unsigned long *)&(*a1)[8];
        v35[2] = v43;
        v35[3] = *(unsigned long *)&a1[1][8];
        v43 = *(unsigned long *)&a1[2][8];
        v35[4] = *(unsigned long *)a1[2];
        v35[5] = v43;
        v35[6] = *(unsigned long *)a1[3];
        v43 = 0x8000000000000006;
        goto label_103562000;
      }
    }
  }
  else if (v45) { // branch-flip
    if (v45 != 1) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v35) {
        v43 = *(unsigned long *)a1[1];
        *(unsigned long *)((long)v35 + 9) = *(unsigned long *)&(*a1)[8];
        *(unsigned long *)((long)v35 + 0x11) = v43;
        *(unsigned int *)((long)v35 + 0x19) = *(unsigned int *)&a1[1][8];
        *v35 = 0x8000000000000003;
        *(char *)&v35[1] = 0;
        goto label_103562c84;
      }
    }
    else {
      v47 = *(char (**)[16])&(*a1)[8];
      v49 = *(char (**)[16])a1[1];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v35) {
        *v35 = 0x8000000000000002;
        v35[1] = (unsigned long)v47;
        v35[2] = (unsigned long)v49;
        goto label_103562c84;
      }
    }
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
    if (v35) {
      v43 = *(unsigned long *)a1[1];
      v35[1] = *(unsigned long *)&(*a1)[8];
      v35[2] = v43;
      v35[3] = *(unsigned long *)&a1[1][8];
      v43 = 0x8000000000000000;
label_103562000:
      *v35 = v43;
      goto label_103562c84;
    }
  }
  do {
    v37 = v47;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
    v42 = v55;
label_103562d4c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
    v55 = v50;
label_103562d58:
    v41 = v49;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
label_103562d64:
    *(unsigned __int128 *)v6 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v101 = SUB168(*(unsigned __int128 *)v6,8);
    v28 = SUB168(*(unsigned __int128 *)v6,0);
    *(unsigned long *)&(*v55)[8] = v101;
    v55[1][0] = 1;
    v50 = v42;
label_103562700:
    *(long *)*v55 = v28 + 1;
    memcpy(&v6,&dat_1096ec218,0x10);
    v25 = NULL;
    v99 = 8;
    *(char (*)[16])&v56[4][8] = dat_1096ec208;
    *(char (*)[16])&v56[5][8] = *(unsigned __int128 *)v6;
    v100 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1);
    if (!v42) goto label_103562e04;
    *(unsigned int *)*v42 = 0x65707974;
    v29 = 4;
    v105 = v42;
    v106 = 4;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1);
    if (!v42) goto label_103562e10;
    v53 = &v25;
    *(unsigned short *)&(*v42)[8] = 0x6e6f;
    *(unsigned long *)*v42 = dat_107eb0f7a;
    memcpy(&v20,&dat_107bc1a10,0x10);
    v107 = v42;
    v30 = (char (*)[16])0xa;
    v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&v28,&v29);
    *(unsigned __int128 *)v24 = v56[0xc];
    v102 = (char (*)[16])v106;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&v19,&v25,v43,v24,v20);
    *(long *)v24 = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
    v24[0xf] = v72;
    memcpy(&v24[8],&v71,7);
    v102 = (char (*)[16])CONCAT44(v73,v23);
    v103 = CONCAT44(v75,v74);
    *(unsigned long *)&v4[8] = (unsigned long)v77;
    *(unsigned long *)v4 = (unsigned long)v76;
    *(unsigned long *)&v5[8] = v79;
    *(unsigned long *)v5 = (unsigned long)v78;
    v104 = v80;
    if (*(long *)v24 != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(2,1);
    if (!v42) goto label_103562e1c;
    v46 = v97;
    v54 = v32;
    *(unsigned short *)*v42 = 0x6469;
    v29 = 2;
    v105 = v42;
    v106 = 2;
    v62 = SUB81(a1,0);
    if (v32) {
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsdNV5Aq88hmr_5agent(&v19,v97,0,1,1);
      a1 = (char (*)[16])CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
      if (!(v19 & 1)) {
        v51 = (char (*)[16])CONCAT17(v72,v71);
        if (v46)
          memcpy(v51,&v54[1],(unsigned long)v46);
        *(unsigned long *)v20 = 0x8000000000000003;
        v55 = v46;
        goto label_103562928;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,CONCAT17(v72,v71));
label_103562d84:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorOutputOther",0x37,v26,0x1096ec2f0,0x1096ec3d0);
label_103562da8:
      v55 = (char (*)[16])__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v54,v53);
      v50 = v46;
      v42 = v50;
      v17 = v72;
      v46 = v31;
      v48 = v98;
      goto label_103562db4;
    }
    *(unsigned long *)v20 = 0x8000000000000000;
label_103562928:
    *(unsigned long *)&v20[8] = (unsigned long)a1;
    v107 = v51;
    v30 = v55;
    v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&v28,&v29);
    *(unsigned __int128 *)v24 = v56[0xc];
    v102 = (char (*)[16])v106;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&v19,&v25,v43,v24,v20);
    *(long *)v24 = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
    v24[0xf] = v72;
    memcpy(&v24[8],&v71,7);
    v102 = (char (*)[16])CONCAT44(v73,v23);
    v103 = CONCAT44(v75,v74);
    *(unsigned long *)&v4[8] = (unsigned long)v77;
    *(unsigned long *)v4 = (unsigned long)v76;
    *(unsigned long *)&v5[8] = v79;
    *(unsigned long *)v5 = (unsigned long)v78;
    v104 = v80;
    if (*(long *)v24 != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v55 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1);
    if (!v55) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
    }
    v42 = v98;
    v55[1][0] = 0x74;
    *v55 = dat_107eb0f43;
    v29 = 0x11;
    v105 = v55;
    v106 = 0x11;
    if (0 <= (long)v98) goto label_1035629e8;
    v43 = 0;
    do {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,v42);
label_1035629e8:
      v55 = v31;
      if (!v42) {
        v44 = (void *)0x1;
        goto label_103562a20;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v43 = 1;
      v44 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v42,1);
    } while (!v44);
    memcpy(v44,&v55[1],(unsigned long)v42);
label_103562a20:
    *(unsigned long *)&v20[8] = (unsigned long)v42;
    *(unsigned long *)v20 = 0x8000000000000003;
    v30 = v42;
    v107 = v44;
    v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&v28,&v29);
    *(unsigned __int128 *)v24 = v56[0xc];
    v102 = (char (*)[16])v106;
    v46 = &v24;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&v19,&v25,v43,v24,v20);
    *(long *)v24 = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
    v24[0xf] = v72;
    memcpy(&v24[8],&v71,7);
    v102 = (char (*)[16])CONCAT44(v73,v23);
    v103 = CONCAT44(v75,v74);
    *(unsigned long *)&v4[8] = (unsigned long)v77;
    *(unsigned long *)v4 = (unsigned long)v76;
    *(unsigned long *)&v5[8] = v79;
    *(unsigned long *)v5 = (unsigned long)v78;
    v104 = v80;
    if (*(long *)v24 != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    v43 = *(unsigned long *)&v56[5][8];
    v57 = *(unsigned long *)v56[6];
    v58 = *(unsigned long *)&v56[6][8];
    *(unsigned long *)v41[2] = *(unsigned long *)v56[5];
    *(unsigned long *)&v41[2][8] = v43;
    *(unsigned long *)v41[3] = v57;
    *(unsigned long *)&v41[3][8] = v58;
    *(unsigned long *)v41[4] = v101;
    v43 = *(unsigned long *)v56[4];
    v57 = *(unsigned long *)&v56[4][8];
    *v41 = v56[3];
    *(unsigned long *)v41[1] = v43;
    *(unsigned long *)&v41[1][8] = v57;
    v72 = (char)((unsigned long)v41 >> 0x38);
    v71 = SUB87(v41,0);
    v73 = 0;
    v23 = 1;
    v70 = SUB161(dat_107e08d20,0xf);
    v69 = SUB162(dat_107e08d20,0xd);
    v68 = SUB161(dat_107e08d20,0xc);
    v27 = SUB164(dat_107e08d20,8);
    v67 = SUB161(dat_107e08d20,7);
    v66 = SUB162(dat_107e08d20,5);
    v65 = SUB161(dat_107e08d20,4);
    v64 = SUB161(dat_107e08d20,3);
    v63 = SUB162(dat_107e08d20,1);
    v19 = SUB161(dat_107e08d20,0);
    *(unsigned __int128 *)v24 = ZEXT816(1) << 0x40;
    v102 = NULL;
    v107 = (char (*)[16])0x60000020;
    *(unsigned long *)&v20[8] = 0x1096ec3a0;
    *(unsigned long *)v20 = (unsigned long)v46;
    v34 = __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v19,v20);
    v60 = v102;
    v54 = v55;
    if (v34) goto label_103562d84;
    v46 = (char (*)[16])*(unsigned long *)v24;
    v43 = *(unsigned long *)&v24[8];
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v30,0x107eb0f24,0x1f);
    *(unsigned __int128 *)v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v60);
    v53 = SUB168(*(unsigned __int128 *)v6,8);
    v54 = SUB168(*(unsigned __int128 *)v6,0);
    if (v53) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v61 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v53,v54);
    }
    else {
      v61 = v54;
    }
    if (!v61) goto label_103562da8;
    *(unsigned long *)*v61 = 1;
    *(unsigned long *)&(*v61)[8] = 1;
    memcpy(&v61[1],(void *)v43,(unsigned long)v60);
    if (v46)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v46,1);
    v42 = v109;
    v41 = v108;
    v22 = v21;
    *(unsigned int *)&(*v56)[3] = CONCAT31(v111,v110);
    a1 = (char (*)[16])((unsigned long)v30 & 0xff);
    v114 = (undefined3)((unsigned long)v30 >> 0x28);
    v113._0_3_ = (undefined3)*(unsigned int *)&v56[0xf][1];
    ((char *)&v113)[3] = (char)((unsigned long)v30 >> 0x20);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&v19);
    v33 = *(long *)*v55;
    *(long *)*v55 = v33 + -1;
    LORelease();
    if (v33 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v31);
    }
    if (v32) {
      v33 = *(long *)*v32;
      *(long *)*v32 = v33 + -1;
      LORelease();
      if (v33 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v32);
      }
    }
    v55 = (char (*)[16])0xfe;
    v48 = v37;
    v46 = v37;
    v56 = v41;
label_103562c04:
    v47 = v48;
    v48 = v50;
    v37 = v56;
label_103562c08:
    v49 = (char (*)[16])&v21;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
    v50 = v48;
    v51 = v60;
    v56 = v37;
  } while (!v35);
  *(unsigned int *)((long)v35 + 9) = v115;
  ((unsigned int *)v35)[3] = CONCAT31(v96,v95);
  *(char *)&v35[2] = v62;
  *(unsigned int *)((long)v35 + 0x11) = v22;
  ((unsigned int *)v35)[5] = CONCAT31(v94,v93);
  v35[3] = (unsigned long)v46;
  v35[4] = (unsigned long)v48;
  *(char *)&v35[5] = (char)a1;
  *(unsigned int *)((long)v35 + 0x29) = v113;
  ((unsigned int *)v35)[0xb] = CONCAT31(v114,((char *)&v113)[3]);
  v35[6] = (unsigned long)v37;
  v35[7] = (unsigned long)v42;
  *v35 = 0x8000000000000008;
  *(char *)&v35[1] = (char)v55;
  v35[8] = (unsigned long)v61;
  v35[9] = (unsigned long)v60;
  v35[10] = (unsigned long)v47;
label_103562c84:
  *a0 = 1;
  a0[1] = (unsigned long)v35;
  a0[2] = 1;
  return;
}

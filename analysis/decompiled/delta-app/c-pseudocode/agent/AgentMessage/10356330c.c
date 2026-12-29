// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::AgentMessage>::from_thread_messages
// Address: 0x10356330c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMCsdNV5Aq88hmr_5agentNtB2_12AgentMessage20from_thread_messages(long *a0,unsigned long *a1)
{
  char (*v1)[16]; // x8
  bool v2; // tmp
  char v3 [16]; // q1 | stack - 0x108
  char v4 [16]; // q1 | stack - 0x108
  char v5 [16]; // q0 | stack - 0x238 | stack - 0x240 | stack - 0xf0 | stack - 0xf8 | x8
  char v6 [16]; // q0 | stack - 0x220 | stack - 0x228 | stack - 0xf0 | stack - 0xf8 | x8
  unsigned long v7; // stack - 0x2b0 | x8 | x9
  long v8; // stack - 0x240 | x8
  long *v9; // stack - 0x128 | stack - 0x1f0 | x25 | x8
  long v10; // stack - 0x130 | stack - 0x1e0 | x28
  long *v11; // d0 | stack - 0x118 | stack - 0x280 | x10 | x8 | x9
  long v12; // stack - 0x228 | x8
  char v13 [16]; // d1 | q0 | q1 | stack - 0x190 | stack - 0x290 | x8
  long v14; // d0 | stack - 0x2e8 | x8
  long v15; // stack - 0x1d0 | x8
  long *v16; // stack - 0x210 | stack - 0x280 | x10 | x8
  unsigned long *v17; // stack - 0x2c8 | stack - 0x2d0 | x20
  unsigned long *v18; // x8
  long *v19; // stack - 0x128 | stack - 0x1c8 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x208 | stack - 0x280 | x10 | x25 | x8 | x9
  long v20; // stack - 0x228 | stack - 0x230 | stack - 0x240 | x21 | x8
  long *v21; // stack - 0x118 | stack - 0x1d8 | x21 | x9
  unsigned long *v22; // stack - 0x2c8 | stack - 0x2d0 | x20 | x8
  unsigned long *v23; // stack - 0x2b8 | stack - 0x2c8 | stack - 0x2f0 | x20 | x28
  unsigned long *v24; // stack - 0x2b8 | stack - 0x2f0 | x20 | x28
  long v25; // stack - 0x130 | stack - 0x1e0 | stack - 0x218 | stack - 0x220 | stack - 0x238 | stack - 0x2d8 | x0 | x21 | x28 | x8
  long v26; // q0 | stack - 0x2e0 | x8
  long v27; // stack - 0x2d8 | x21 | x8
  unsigned long *v28; // stack - 0x2b8 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x2f0 | x20 | x28
  unsigned long v29; // stack - 0x2c0 | x8
  unsigned long *v30; // stack - 0x2b8 | stack - 0x2f0 | x20 | x28
  unsigned long v31; // d2 | stack - 0x2a8 | x8
  unsigned long v32; // q2 | stack - 0x2a0 | x1
  unsigned long v33; // d1 | stack - 0x298 | x2
  unsigned long v34; // q1 | stack - 0x190 | stack - 0x290 | x0 | x8
  unsigned long v35; // d0 | stack - 0x288 | x9
  long *v36; // q0 | stack - 0x280 | x10 | x8
  char v37 [16]; // q2 | stack - 0x278 | x1 | x10 | x11
  char v38 [16]; // q0 | stack - 0x268
  char v39 [16]; // q1 | stack - 0x258
  unsigned long v40; // stack - 0x248 | x9
  long v41; // stack - 0x238 | x0 | x8
  long v42; // stack - 0x230 | x21 | x8
  long v43; // stack - 0x220 | x0 | x8
  long v44; // stack - 0x218 | x21 | x8
  long *v45; // stack - 0x208 | stack - 0x280 | x10 | x8
  unsigned long v46; // stack - 0x200 | stack - 0x288 | x9
  long *v47; // stack - 0x1f8 | x11 | x9
  long *v48; // stack - 0x128 | stack - 0x1e8 | stack - 0x1f0 | x25 | x8
  long v49; // stack - 0x130 | stack - 0x1e0 | x28
  long *v50; // stack - 0x1d8 | x21 | x8
  long *v51; // stack - 0x1c8 | x8 | x9
  long *v52; // stack - 0x1b8 | x9
  char v53 [16]; // d0 | q0 | stack - 0x1b0 | stack - 0x2a8 | stack - 0x2b0
  char v54 [16]; // d1 | q1 | stack - 0x1a0 | stack - 0x298 | stack - 0x2a0
  char v55 [16]; // d0 | d1 | q0 | q1 | stack - 0x180
  char v56 [16]; // d0 | q0 | stack - 0x170
  char v57 [16]; // d2 | q1 | q2 | stack - 0x160
  long v58; // d0 | d2 | stack - 0x150
  long v59; // q0 | q2 | stack - 0x148
  long v60; // d1 | d2 | d3 | stack - 0x140
  long v61; // q1 | q2 | q3 | stack - 0x138
  long *v62; // stack - 0x128 | stack - 0x1f0 | x25
  long v63; // stack - 0x120 | x8
  long *v64; // d0 | q0 | stack - 0x110 | stack - 0x280 | x10 | x8
  unsigned long v65; // q0 | stack - 0x108 | stack - 0x288 | x9
  long *v66; // stack - 0x100 | x10
  long v67; // stack - 0x228 | stack - 0x240 | stack - 0xf8 | x8
  long v68; // d0 | stack - 0x220 | stack - 0x238 | stack - 0xf0 | x8
  long v69; // q0 | stack - 0x218 | stack - 0x230 | stack - 0xe8 | x8 | x9
  long v70; // d0 | stack - 0xe0
  long v71; // q0 | stack - 0xd8
  long v72; // d0 | stack - 0xd0
  long v73; // q0 | stack - 0xc8
  long v74; // d0 | stack - 0xc0
  long v75; // q0 | stack - 0xb8
  long v76; // d0 | stack - 0xb0
  long v77; // q0 | stack - 0xa8
  long v78; // d0 | stack - 0xa0
  long v79; // q0 | stack - 0x98
  long v80; // d0 | stack - 0x90
  long v81; // q0 | stack - 0x88
  long v82; // d0 | stack - 0x80
  long v83; // q0 | stack - 0x78
  
  v14 = 0;
  v26 = 8;
  v29 = *a1;
  v22 = (unsigned long *)a1[1];
  v24 = &v22[a1[2] * 0xe];
  v27 = 0;
  v17 = v22;
  v28 = v22;
  v30 = v24;
  if (a1[2]) {
    do {
      v23 = &v22[0xe];
      if (*v22 == 0xffffffffffffffff) goto label_1035638d4;
      v35 = v22[5];
      v36 = (long *)v22[6];
      v33 = v22[3];
      v34 = v22[4];
      v31 = v22[1];
      v32 = v22[2];
      *(unsigned __int128 *)v38 = *(char (*)[16])&v22[9];
      *(unsigned __int128 *)v39 = *(char (*)[16])&v22[0xb];
      v40 = v22[0xd];
      *(unsigned __int128 *)v37 = *(char (*)[16])&v22[7];
      v7 = *v22;
      __RNvMs1_NtCsd3o7nXBhynO_6thread16request_messagesNtB5_7Message19prepend_sender_name(&v7);
      if (v7 == 1) {
        v47 = &v36[*(unsigned long *)v37 * 0x15];
        v16 = v36;
        v45 = v36;
        v8 = 0;
        v41 = 8;
        v42 = 0;
        v12 = 0;
        v43 = 8;
        v44 = 0;
        v46 = v35;
        v9 = NULL;
        v15 = 0;
label_10356346c:
        while( true ) {
          v19 = v45;
          if (v16) goto label_103563550;
label_103563604:
          v45 = v19;
          if (!v15) {
label_103563728:
            if (v16)
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsd3o7nXBhynO_6thread16request_messages12ContentBlockENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&v16);
            if (v9)
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&v9);
            if (v15)
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&v15);
            v25 = v27;
            if ((v42) || (!v44)) {
              v68 = v41;
              v67 = v8;
              v69 = v42;
              if (v27 == v14)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent12AgentMessageE8grow_oneBO_(&v14);
              v18 = (unsigned long *)(v26 + v25 * 0x40);
              *v18 = 1;
              *(unsigned long *)&v3[8] = (unsigned long)v66;
              *(unsigned long *)v3 = v65;
              v18[1] = (unsigned long)v11;
              v18[2] = (unsigned long)v64;
              *(char (*)[16])&v18[3] = *(unsigned __int128 *)v3;
              *(unsigned long *)&v5[8] = v68;
              *(unsigned long *)v5 = v67;
              *(char (*)[16])&v18[5] = *(unsigned __int128 *)v5;
              v18[7] = v69;
              v27 = v25 + 1;
              if (v44) {
                v2 = 0;
                v25 = v27;
                goto label_1035637f0;
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBH_(&v12);
              if (v12) {
                v25 = v43;
                v20 = v12;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v20 * 0x88,8); // crossjump-dupe
              }
            }
            else {
              v2 = 1;
label_1035637f0:
              v68 = v43;
              v67 = v12;
              v69 = v44;
              if (v25 == v14)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent12AgentMessageE8grow_oneBO_(&v14);
              v18 = (unsigned long *)(v26 + v25 * 0x40);
              *v18 = 0;
              *(unsigned long *)&v4[8] = (unsigned long)v66;
              *(unsigned long *)v4 = v65;
              v18[1] = (unsigned long)v11;
              v18[2] = (unsigned long)v64;
              *(char (*)[16])&v18[3] = *(unsigned __int128 *)v4;
              *(unsigned long *)&v6[8] = v68;
              *(unsigned long *)v6 = v67;
              *(char (*)[16])&v18[5] = *(unsigned __int128 *)v6;
              v18[7] = v69;
              v27 = v25 + 1;
              if ((v2) && (__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBH_(&v8), v8)) {
                v25 = v41;
                v20 = v8;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v20 * 0x88,8);
              }
            }
            if (2 <= v7)
              (**(void **)(v31 + 0x20))(v34,v32,v33);
            goto label_1035638b0;
          }
          v19 = v51;
          if (v51 == v52) {
label_10356371c:
            v51 = v19;
            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&v15);
            v15 = 0;
            goto label_103563728;
          }
          v19 = &v51[0x11];
          v25 = *v51;
          if (v25 == -1) goto label_10356371c;
          *(unsigned __int128 *)v56 = *(char (*)[16])&v51[9];
          *(unsigned __int128 *)v57 = *(char (*)[16])&v51[0xb];
          v58 = v51[0xd];
          v59 = v51[0xe];
          v60 = v51[0xf];
          v61 = v51[0x10];
          *(unsigned __int128 *)v53 = *(char (*)[16])&v51[1];
          *(unsigned __int128 *)v54 = *(char (*)[16])&v51[3];
          *(unsigned __int128 *)v13 = *(char (*)[16])&v51[5];
          *(unsigned __int128 *)v55 = *(char (*)[16])&v51[7];
          v51 = v19;
          if (v25 != -0x7ffffffffffffffc) goto label_1035634d4;
label_103563668:
          v25 = v44;
          if (v44 == v12)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent14MessageContentE8grow_oneBO_(&v12);
          v18 = (unsigned long *)(v43 + v25 * 0x88);
          v18[1] = *(unsigned long *)v53;
          v18[2] = *(unsigned long *)&v53[8];
          v18[9] = *(unsigned long *)v56;
          v18[10] = *(unsigned long *)&v56[8];
          v18[0xb] = *(unsigned long *)v57;
          v18[0xc] = *(unsigned long *)&v57[8];
          v18[0xd] = v58;
          v18[0xe] = v59;
          v18[0xf] = v60;
          v18[0x10] = v61;
          v18[3] = *(unsigned long *)v54;
          v18[4] = *(unsigned long *)&v54[8];
          *(char (*)[16])&v18[5] = *(unsigned __int128 *)v13;
          *v18 = 0x8000000000000004;
          v18[7] = *(unsigned long *)v55;
          v18[8] = *(unsigned long *)&v55[8];
          v44 = v25 + 1;
          if (v9) {
            while( true ) {
              v19 = v48;
              if (v48 == v50) goto label_10356353c;
label_103563488:
              v48 = &v19[0x11];
              v25 = *v19;
              if (v25 == -1) {
label_10356353c:
                do {
                  while( true ) {
                    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&v9);
                    v9 = NULL;
                    v19 = v45;
                    if (!v16) goto label_103563604;
label_103563550:
                    v19 = v45;
                    if (v45 == v47) goto label_103563604;
                    v19 = &v45[0x15];
                    v21 = (long *)*v45;
                    if (v21 == (long *)0xffffffffffffffff) goto label_103563604;
                    v76 = v45[0xd];
                    v77 = v45[0xe];
                    v78 = v45[0xf];
                    v79 = v45[0x10];
                    v80 = v45[0x11];
                    v81 = v45[0x12];
                    v82 = v45[0x13];
                    v83 = v45[0x14];
                    v68 = v45[5];
                    v69 = v45[6];
                    v70 = v45[7];
                    v71 = v45[8];
                    v72 = v45[9];
                    v73 = v45[10];
                    v74 = v45[0xb];
                    v75 = v45[0xc];
                    v64 = (long *)v45[1];
                    v65 = v45[2];
                    v67 = SUB168(*(char (*)[16])&v45[3],8);
                    v66 = SUB168(*(char (*)[16])&v45[3],0);
                    v45 = v19;
                    v11 = v21;
                    __RNvCsdNV5Aq88hmr_5agent35message_content_from_thread_content(&v10,&v11);
                    v25 = v10;
                    v19 = v45;
                    if (v10 == -1) goto label_103563604;
                    v19 = v62;
                    v21 = &v62[v63 * 0x11];
                    if (v9) break;
                    v48 = v62;
                    v9 = v62;
                    v49 = v10;
                    v50 = v21;
                    if (v62 != v21) goto label_103563488;
                  }
                  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&v9);
                  v9 = v19;
                  v48 = v19;
                  v49 = v25;
                  v50 = v21;
                } while (v19 == v21);
                goto label_103563488;
              }
              *(unsigned __int128 *)v53 = *(char (*)[16])&v19[1];
              *(unsigned __int128 *)v54 = *(char (*)[16])&v19[3];
              *(unsigned __int128 *)v13 = *(char (*)[16])&v19[5];
              *(unsigned __int128 *)v55 = *(char (*)[16])&v19[7];
              *(unsigned __int128 *)v56 = *(char (*)[16])&v19[9];
              *(unsigned __int128 *)v57 = *(char (*)[16])&v19[0xb];
              v58 = v19[0xd];
              v59 = v19[0xe];
              v60 = v19[0xf];
              v61 = v19[0x10];
              if (v25 == -0x7ffffffffffffffc) goto label_103563668;
label_1035634d4:
              v20 = v42;
              if (v42 == v8)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent14MessageContentE8grow_oneBO_(&v8);
              v19 = (long *)(v41 + v20 * 0x88);
              v19[1] = *(unsigned long *)v53;
              v19[2] = *(unsigned long *)&v53[8];
              v19[9] = *(unsigned long *)v56;
              v19[10] = *(unsigned long *)&v56[8];
              v19[0xb] = *(unsigned long *)v57;
              v19[0xc] = *(unsigned long *)&v57[8];
              v19[0xd] = v58;
              v19[0xe] = v59;
              v19[0xf] = v60;
              v19[0x10] = v61;
              v19[3] = *(unsigned long *)v54;
              v19[4] = *(unsigned long *)&v54[8];
              *(char (*)[16])&v19[5] = *(unsigned __int128 *)v13;
              *v19 = v25;
              v19[7] = *(unsigned long *)v55;
              v19[8] = *(unsigned long *)&v55[8];
              v42 = v20 + 1;
              if (!v9) goto label_10356346c;
            }
          }
        }
      }
      v66 = &v36[*(unsigned long *)v37 * 0x15];
      v11 = v36;
      v64 = v36;
      v65 = v35;
      v67 = 0;
      v71 = 0;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCsdNV5Aq88hmr_5agent14MessageContentEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB4_9into_iter8IntoIterNtNtCsd3o7nXBhynO_6thread16request_messages12ContentBlockEBR_NvB13_35message_content_from_thread_contentEE9from_iterB13_(&v13[8],&v11);
      v25 = v27;
      *(unsigned long *)&v53[8] = v31;
      *(unsigned long *)v53 = v7;
      *(unsigned long *)&v54[8] = v33;
      *(unsigned long *)v54 = v32;
      *(unsigned long *)v13 = v34;
      if (v27 == v14)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent12AgentMessageE8grow_oneBO_(&v14);
      v1 = (char (*)[16])(v26 + v25 * 0x40);
      *(unsigned long *)v1[2] = *(unsigned long *)v13;
      *(unsigned long *)&v1[2][8] = *(unsigned long *)&v13[8];
      *(unsigned long *)v1[3] = *(unsigned long *)v55;
      *(unsigned long *)&v1[3][8] = *(unsigned long *)&v55[8];
      *v1 = *(unsigned __int128 *)v53;
      *(unsigned long *)v1[1] = *(unsigned long *)v54;
      *(unsigned long *)&v1[1][8] = *(unsigned long *)&v54[8];
      v27 = v25 + 1;
label_1035638b0:
      if ((*(unsigned long *)&v37[8] != -1) && (*(unsigned long *)&v37[8]))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v38,*(unsigned long *)&v37[8],1);
      v22 = v23;
    } while (v23 != v24);
    v23 = v24;
label_1035638d4:
    v28 = v23;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsd3o7nXBhynO_6thread16request_messages7MessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&v17);
  *a0 = v14;
  a0[1] = v26;
  a0[2] = v27;
  return;
}

// Generated c pseudocode; not original source.
// Address: 0x105e5fa90; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend33decode_checkpoint_publication_row(unsigned long *a0,unsigned long *a1,unsigned long a2,unsigned long a3) // return-dupe x3
{
  unsigned int v1; // stack - 0x14c | w10 | w12
  unsigned long v2; // stack - 0x158 | x13 | x8
  int v3; // w8
  long v4; // x20
  char v5 [16]; // d0 | q0 | stack - 0x13c | stack - 0x140 | stack - 0xa5 | stack - 0xa6 | stack - 0xa8 | stack - 0xb0 | stack - 0xb4
  char v6 [16]; // q0 | stack - 0x9c | stack - 0xa0 | stack - 0xa4 | stack - 0xa5 | stack - 0xa6 | stack - 0xa8
  char v7 [16]; // d0 | q0 | stack - 0x110 | stack - 0x9c | stack - 0xa0 | stack - 0xa4 | stack - 0xa5 | stack - 0xa6 | stack - 0xa8
  char v8 [16]; // q0 | stack - 0x9c | stack - 0xa0 | stack - 0xa4 | stack - 0xa5 | stack - 0xa6 | stack - 0xa8
  char v9 [16]; // q0 | stack - 0x9c | stack - 0xa0 | stack - 0xa4 | stack - 0xa5 | stack - 0xa6 | stack - 0xa8 | stack - 0xf0
  char v10 [16]; // q0 | q1 | stack - 0x80 | stack - 0x88 | x1:x0
  char v11 [16]; // q0 | stack - 0x80 | stack - 0x88
  char v12 [16]; // q0 | stack - 0x80 | stack - 0x88
  char v13 [16]; // q0 | stack - 0x80 | stack - 0x88 | x1:x0
  int v14; // stack - 0x13c | stack - 0x144 | w11 | w8
  char v15; // stack - 0x12d | stack - 0x148 | w10 | w8
  long v16; // stack - 0xd0 | x23
  long v17; // stack - 0x168 | stack - 0xd0 | x1 | x8
  unsigned long v18; // stack - 0x178 | stack - 0xc8 | x1
  char v19; // stack - 0xb7 | w26
  unsigned long v20; // stack - 0xb0 | x19
  unsigned long v21; // stack - 0x160 | stack - 0xb0 | x10 | x8
  unsigned long v22; // stack - 0x180 | stack - 0xb0 | x0 | x10 | x11 | x8
  unsigned long v23; // stack - 0xb0 | x10 | x25
  unsigned long v24; // stack - 0x170 | stack - 0x90 | x12 | x26 | x8
  unsigned long v25; // stack - 0x188 | stack - 0x90 | x12 | x25 | x8
  char v26; // stack - 0xb8 | w8
  int v27; // stack - 0x140 | stack - 0xb4 | stack - 0xb8 | w8
  long v28; // stack - 0x168 | stack - 0xd0 | x1 | x23 | x8
  unsigned long v29; // d0 | stack - 0x13c | stack - 0x160 | stack - 0x180 | stack - 0x190 | stack - 0xb0 | x0 | x10 | x11 | x19 | x25 | x8 | x9
  unsigned long v30; // stack - 0xc8 | x0 | x1 | x22 | x23
  long v31; // x1 | x24
  unsigned long v32; // stack - 0x190 | stack - 0xb0 | x1 | x10 | x8
  unsigned long *v33; // x8
  unsigned long v34; // q0
  int v35; // stack - 0x13c | stack - 0x144 | w11 | w8
  unsigned int v36; // stack - 0x138
  unsigned int v37; // stack - 0x134
  unsigned int v38; // stack - 0x130 | stack - 0x148 | stack - 0xa4 | w10 | w8
  unsigned int v39; // stack - 0x12c | stack - 0xa0
  unsigned int v40; // stack - 0x128 | stack - 0x9c
  unsigned int v41; // stack - 0x124 | stack - 0x98 | w9
  unsigned int v42; // stack - 0x120 | stack - 0x94 | w9
  unsigned long v43; // stack - 0x100 | x10 | x8
  unsigned long v44; // stack - 0xe0 | x10 | x8
  unsigned long v45; // stack - 0x178 | stack - 0xc8 | x1 | x22
  unsigned long v46; // stack - 0xc0
  char v47; // stack - 0xb7 | w26
  unsigned short v48; // stack - 0xb6
  int v49; // stack - 0x13c | stack - 0x144 | stack - 0xb4 | w11 | w8 | w9
  unsigned short v50; // stack - 0xa8
  char v51; // stack - 0xa6
  char v52; // stack - 0x12d | stack - 0x148 | stack - 0xa5 | w10 | w8
  unsigned int v53; // stack - 0x12c | stack - 0xa4
  unsigned int v54; // stack - 0x128 | stack - 0xa0
  unsigned int v55; // stack - 0x124 | stack - 0x9c | w9
  unsigned int v56; // stack - 0x98
  unsigned int v57; // stack - 0x94 | w9
  unsigned long v58; // d2 | q1 | stack - 0x170 | stack - 0x188 | stack - 0x90 | x12 | x25 | x26 | x8
  unsigned long v59; // d1 | q2 | stack - 0x88
  unsigned long v60; // d2 | q1 | stack - 0x80
  unsigned long v61; // q2 | stack - 0x78 | x10 | x11 | x13
  
  *(unsigned __int128 *)v10 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(a3,0x1091e08ff,0xe);
  v30 = SUB168(*(unsigned __int128 *)v10,8);
  if (SUB168(*(unsigned __int128 *)v10,0) != 1) {
    *(unsigned __int128 *)v13 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(a3,0x1091e090d,0x12);
    v30 = SUB168(*(unsigned __int128 *)v13,8);
    if (SUB168(*(unsigned __int128 *)v13,0) != 1) {
      __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEEBa_(&v26,a3,"publication_uuiddeltadb::history",0x10);
      v20 = v29;
      v4 = CONCAT44(v49,CONCAT22(v48,CONCAT11(v47,v26)));
      if (v4 == -1) {
        *(unsigned int *)&a0[2] = 10;
        a0[3] = v29;
        goto label_105e5fb08;
      }
      __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&v27,v29,CONCAT44(v53,CONCAT13(v52,CONCAT12(v51,v50))));
      v14 = v35;
      v2 = CONCAT44(v37,v36);
      v1 = v38 & 0xffffff;
      v15 = ((char *)&v38)[3];
      if (v27 != -1) { // branch-flip
        v54 = v40;
        v53 = v39;
        v55 = v41;
        v50 = (unsigned short)v38;
        v51 = (char)(v38 >> 0x10);
        v52 = ((char *)&v38)[3];
        v48 = (unsigned short)((unsigned int)v27 >> 0x10);
        v47 = (char)((unsigned int)v27 >> 8);
        v26 = v27;
        v49 = v35;
        v30 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsghpBqRFaYSg_4uuid5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(&v26);
        *(unsigned int *)&a0[2] = 10;
        a0[3] = v30;
      }
      else {
        *(unsigned __int128 *)v13 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(a3,0x1091e02f6,10);
        v31 = SUB168(*(unsigned __int128 *)v13,8);
        if (SUB168(*(unsigned __int128 *)v13,0) != 1) { // branch-flip
          v28 = 0x1091e2217;
          v45 = 0x21;
          if (v31 <= -1) {
            v35 = (unsigned long)&v28 >> 0x20;
            v27 = (int)&v28;
            v37 = 1;
            v36 = 0x62ff84c;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v29,0x109436771,&v27);
            a0[4] = CONCAT44(v53,CONCAT13(v52,CONCAT12(v51,v50)));
            a0[5] = CONCAT44(v55,v54);
            a0[6] = CONCAT44(v57,v56);
            a0[7] = v58;
            *(unsigned long *)&v10[8] = v60;
            *(unsigned long *)v10 = v59;
            *(char (*)[16])&a0[8] = *(unsigned __int128 *)v10;
            a0[10] = v61;
            *(unsigned int *)&a0[2] = 2;
            ((int *)a0)[5] = v49;
            a0[3] = v29;
            *(char *)&a0[1] = 2;
            goto label_105e5fda8;
          }
          __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15decode_delta_id(&v26,a2,SUB168(*(unsigned __int128 *)v10,8),v30);
          v3 = CONCAT22(v48,CONCAT11(v47,v26));
          v35 = v29;
          v36 = (unsigned int)((unsigned long)v29 >> 0x20);
          if (v3 != -1) { // branch-flip
            *(unsigned long *)&v5[4] = v29;
            *(unsigned int *)v5 = v49;
            *(unsigned short *)&v5[0xc] = v50;
            v5[0xe] = v51;
            v5[0xf] = v52;
            v37 = SUB164(*(unsigned __int128 *)v5,0xc);
            v27 = v49;
            v39 = v54;
            v38 = v53;
            v41 = v56;
            v40 = v55;
            v42 = v57;
            a0[7] = v58;
            a0[8] = v59;
            a0[9] = v60;
            a0[10] = v61;
            *(char (*)[16])((long)a0 + 0x14) = *(unsigned __int128 *)v5;
            *(unsigned long *)((long)a0 + 0x24) = CONCAT44(v54,v53);
            *(unsigned long *)((long)a0 + 0x2c) = CONCAT44(v56,v55);
            ((unsigned int *)a0)[0xd] = v57;
            *(int *)&a0[2] = v3;
          }
          else {
            v37 = CONCAT13(v52,CONCAT12(v51,v50));
            v38 = v53;
            v42 = v57;
            v41 = v56;
            v40 = v55;
            v39 = v54;
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtNtCshxvaOLs88l5_5alloc6string6StringEBa_(&v28,a3,0x1091f1e8c,0xc);
            v30 = v45;
            v16 = v28;
            if (v28 != -1) {
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19decode_version_text(&v26,a2,v45,v46);
              v3 = CONCAT22(v48,CONCAT11(v47,v26));
              if (v3 != -1) { // branch-flip
                v6[2] = v51;
                *(unsigned short *)v6 = v50;
                v6[3] = v52;
                *(unsigned int *)&v6[4] = v53;
                *(unsigned int *)&v6[8] = v54;
                *(unsigned int *)&v6[0xc] = v55;
                a0[8] = v59;
                a0[9] = v60;
                a0[10] = v61;
                a0[3] = v29;
                *(char (*)[16])&a0[4] = *(unsigned __int128 *)v6;
                a0[6] = CONCAT44(v57,v56);
                a0[7] = v58;
                *(int *)&a0[2] = v3;
                ((int *)a0)[5] = v49;
                *(char *)&a0[1] = 2;
              }
              else {
                v24 = v58;
                v21 = v29;
                v7[2] = v51;
                *(unsigned short *)v7 = v50;
                v7[3] = v52;
                *(unsigned int *)&v7[4] = v53;
                *(unsigned int *)&v7[8] = v54;
                *(unsigned int *)&v7[0xc] = v55;
                v43 = CONCAT44(v57,v56);
                __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtNtCshxvaOLs88l5_5alloc6string6StringEBa_(&v28,a3,0x1091e3169,0xe);
                v18 = v45;
                v17 = v28;
                if (v28 != -1) { // branch-flip
                  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19decode_version_text(&v26,a2,v45,v46);
                  v3 = CONCAT22(v48,CONCAT11(v47,v26));
                  if (v3 != -1) { // branch-flip
                    v8[2] = v51;
                    *(unsigned short *)v8 = v50;
                    v8[3] = v52;
                    *(unsigned int *)&v8[4] = v53;
                    *(unsigned int *)&v8[8] = v54;
                    *(unsigned int *)&v8[0xc] = v55;
                    a0[8] = v59;
                    a0[9] = v60;
                    a0[10] = v61;
                    a0[3] = v29;
                    *(char (*)[16])&a0[4] = *(unsigned __int128 *)v8;
                    a0[6] = CONCAT44(v57,v56);
                    a0[7] = v58;
                    *(int *)&a0[2] = v3;
                    ((int *)a0)[5] = v49;
                    *(char *)&a0[1] = 2;
                  }
                  else {
                    v25 = v58;
                    v22 = v29;
                    v9[2] = v51;
                    *(unsigned short *)v9 = v50;
                    v9[3] = v52;
                    *(unsigned int *)&v9[4] = v53;
                    *(unsigned int *)&v9[8] = v54;
                    *(unsigned int *)&v9[0xc] = v55;
                    v44 = CONCAT44(v57,v56);
                    *(unsigned __int128 *)v10 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(a3,0x1091f1e98,0x1b);
                    if (SUB168(*(unsigned __int128 *)v10,0) != 1) { // branch-flip
                      __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v26,SUB168(*(unsigned __int128 *)v10,8),0x1091e2238,0x2a);
                      v3 = CONCAT22(v48,CONCAT11(v47,v26));
                      if (v3 != -1) { // branch-flip
                        a0[4] = CONCAT44(v53,CONCAT13(v52,CONCAT12(v51,v50)));
                        a0[5] = CONCAT44(v55,v54);
                        a0[6] = CONCAT44(v57,v56);
                        a0[7] = v58;
                        *(unsigned long *)&v11[8] = v60;
                        *(unsigned long *)v11 = v59;
                        *(char (*)[16])&a0[8] = *(unsigned __int128 *)v11;
                        a0[10] = v61;
                        *(int *)&a0[2] = v3;
                        ((int *)a0)[5] = v49;
                        a0[3] = v29;
                        *(char *)&a0[1] = 2;
                      }
                      else {
                        v23 = v29;
                        *(unsigned __int128 *)v10 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(a3,0x1091f1eb3,5);
                        v32 = SUB168(*(unsigned __int128 *)v10,8);
                        if (SUB168(*(unsigned __int128 *)v10,0) != 1) { // branch-flip
                          __RNvMs_NtCs3D23YHuNlAj_7deltadb22checkpoint_publicationNtB4_26CheckpointPublicationPhase8from_sql(&v26,v32);
                          if (v26 != '\x01') { // branch-flip
                            v19 = v47;
                            *(unsigned __int128 *)v10 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(a3,0x1091f1eb8,0xd);
                            v32 = SUB168(*(unsigned __int128 *)v10,8);
                            if (SUB168(*(unsigned __int128 *)v10,0) == 1) goto label_105e5ff84;
                            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v26,v32,0x1091e2262,0x24);
                            v3 = CONCAT22(v48,CONCAT11(v47,v26));
                            if (v3 == -1) {
                              v32 = v29;
                              *(unsigned __int128 *)v10 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(a3,0x1091f1ec5,0xd);
                              if (SUB168(*(unsigned __int128 *)v10,0) != 1) { // branch-flip
                                __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v26,SUB168(*(unsigned __int128 *)v10,8),0x1091e2286,0x22);
                                v3 = CONCAT22(v48,CONCAT11(v47,v26));
                                if (v3 == -1) {
                                  v33 = (unsigned long *)((unsigned long)&v27 | 4);
                                  v34 = a1[1];
                                  a0[6] = *a1;
                                  a0[7] = v34;
                                  v34 = v33[1];
                                  *(unsigned __int128 *)v10 = *(char (*)[16])&v33[2];
                                  *a0 = *v33;
                                  a0[1] = v34;
                                  *(char (*)[16])&a0[2] = *(unsigned __int128 *)v10;
                                  a0[10] = *(unsigned long *)v7;
                                  a0[0xb] = *(unsigned long *)&v7[8];
                                  a0[0xc] = v43;
                                  a0[0xd] = v24;
                                  a0[0xe] = v22;
                                  *(char (*)[16])&a0[0xf] = *(unsigned __int128 *)v9;
                                  a0[0x11] = v44;
                                  a0[0x12] = v25;
                                  *(int *)&a0[4] = v14;
                                  *(unsigned long *)((long)a0 + 0x24) = v2;
                                  ((char *)a0)[0x2e] = v1 >> 0x10;
                                  ((unsigned short *)a0)[0x16] = (short)v1;
                                  ((char *)a0)[0x2f] = v15;
                                  a0[8] = v31;
                                  a0[9] = v21;
                                  a0[0x13] = v23;
                                  a0[0x14] = v32;
                                  a0[0x15] = v29;
                                  *(char *)&a0[0x16] = v19;
                                  if (v17)
                                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v17,1);
                                  if (v16)
                                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v16,1);
                                  if (!v4)
                                    return;
                                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v4,1); // tail-call
                                  return;
                                }
                                a0[4] = CONCAT44(v53,CONCAT13(v52,CONCAT12(v51,v50)));
                                a0[5] = CONCAT44(v55,v54);
                                a0[6] = CONCAT44(v57,v56);
                                a0[7] = v58;
                                *(unsigned long *)&v13[8] = v60;
                                *(unsigned long *)v13 = v59;
                                *(char (*)[16])&a0[8] = *(unsigned __int128 *)v13;
                                a0[10] = v61;
                                *(int *)&a0[2] = v3;
                                ((int *)a0)[5] = v49;
                                a0[3] = v29;
                              }
                              else {
                                *(unsigned int *)&a0[2] = 10;
                                a0[3] = SUB168(*(unsigned __int128 *)v10,8);
                              }
                              *(char *)&a0[1] = 2;
                              if (2 <= v25)
                                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v25 << 5,8);
                              goto label_105e60144;
                            }
                            a0[4] = CONCAT44(v53,CONCAT13(v52,CONCAT12(v51,v50)));
                            a0[5] = CONCAT44(v55,v54);
                            a0[6] = CONCAT44(v57,v56);
                            a0[7] = v58;
                            *(unsigned long *)&v12[8] = v60;
                            *(unsigned long *)v12 = v59;
                            *(char (*)[16])&a0[8] = *(unsigned __int128 *)v12;
                            a0[10] = v61;
                            *(int *)&a0[2] = v3;
                            ((int *)a0)[5] = v49;
                            a0[3] = v29;
                          }
                          else {
                            *(unsigned int *)&a0[2] = 10;
                            a0[3] = v29;
                          }
                        }
                        else {
label_105e5ff84:
                          *(unsigned int *)&a0[2] = 10;
                          a0[3] = v32;
                        }
                        *(char *)&a0[1] = 2;
                      }
                    }
                    else {
                      *(unsigned int *)&a0[2] = 10;
                      a0[3] = SUB168(*(unsigned __int128 *)v10,8);
                      *(char *)&a0[1] = 2;
                    }
                    if (2 <= v25)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v25 << 5,8);
                  }
label_105e60144:
                  if (2 <= v24)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v24 << 5,8);
                  if (v17)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v17,1);
                }
                else {
                  *(unsigned int *)&a0[2] = 10;
                  a0[3] = v45;
                  *(char *)&a0[1] = 2;
                  if (2 <= v24)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v24 << 5,8);
                }
              }
              if (v16)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v16,1);
              goto label_105e5fda8;
            }
            *(unsigned int *)&a0[2] = 10;
            a0[3] = v45;
          }
        }
        else {
          *(unsigned int *)&a0[2] = 10;
          a0[3] = v31;
        }
      }
      *(char *)&a0[1] = 2;
label_105e5fda8:
      if (!v4)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v4,1);
      return;
    }
  }
  *(unsigned int *)&a0[2] = 10;
  a0[3] = v30;
label_105e5fb08:
  *(char *)&a0[1] = 2;
  return;
}

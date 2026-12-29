// Generated c pseudocode; not original source.
// Address: 0x1062f8980; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext8rollback(void *a0)
{
  long *v1; // stack - 0x70 | x20 | x22 | x8
  int v2; // w12
  unsigned int v3; // w13
  char v4; // stack - 0x9c | w8 | w9
  unsigned long v5; // tmp
  char *v6; // tmp
  unsigned char *v7; // tmp
  char v8 [16]; // q1 | ram 0x10994f728 | stack - 0x80
  char v9 [16]; // q2 | ram 0x10994f738 | stack - 0x90
  long *v10; // stack - 0x68 | x27 | x8
  unsigned long v11; // d0 | ram 0x1099f7578 | tmp_stxn | x12 | x13 | x15 | x16
  char *v12; // stack - 0x98 | x0 | x8
  unsigned long *v13; // x0 | x11 | x9
  long *v14; // x1
  long *v15; // ram 0x1099f7590 | x1
  long v16; // x8 | x9
  unsigned long v17; // x10 | x13 | x8
  unsigned char v18; // b0 | d0 | h0 | s0 | w9
  long v19; // x8 | x9
  char v20; // w10 | w12
  unsigned long v21; // x11 | x14 | x17
  unsigned char v22; // b0 | b1 | d0 | h0 | s0 | w12 | w15
  unsigned long v23; // tmp_ldxn | x11 | x12 | x14 | x8
  long *v24; // stack - 0xa8 | x14 | x21 | x24
  unsigned long v25; // x13 | x14 | x15
  long v26; // x11 | x14 | x17
  unsigned long v27; // stack - 0x70 | stack - 0xa8 | x20 | x21 | x8 | x9
  unsigned long v28; // stack - 0x70 | stack - 0xa8 | x20 | x21 | x8 | x9
  long *v29; // stack - 0x70 | stack - 0xa8 | x20 | x21 | x24 | x8
  long *v30; // stack - 0xa8 | x21 | x24
  void *v31; // pc | x24
  long *v32; // stack - 0x68 | x22 | x24 | x27 | x8
  long v33; // x23 | x28 | x8
  long v34; // d0 | tmp_ldxn | x0 | x10 | x23 | x8
  unsigned long v35; // d0
  unsigned long v36; // d0
  char v37; // h0
  char v38; // s0
  char v39; // s0
  char v40; // d0
  char v41; // d0
  char v42; // d0
  char v43; // d0
  char v44; // b1
  char v45 [16]; // d1 | q1
  char v46; // h1
  unsigned char v47; // h1
  char v48; // s1
  unsigned char v49; // s1
  char v50; // s1
  unsigned char v51; // s1
  char v52; // d1
  unsigned char v53; // d1
  char v54; // d1
  unsigned char v55; // d1
  char v56; // d1
  unsigned char v57; // d1
  char v58; // d1
  unsigned char v59; // d1
  unsigned long v60; // d1 | stack - 0x90
  unsigned long v61; // q1 | stack - 0x88
  unsigned long v62; // d2 | stack - 0x80
  unsigned long v63; // q2 | stack - 0x78
  
  v12 = (char *)(*dat_1099fccf8)();
  v4 = *v12;
  *v12 = 1;
  if (((long *)a0)[8]) { // branch-flip
label_1062f9230:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e3c0);
label_1062f923c:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e390);
  }
  else {
    ((unsigned long *)a0)[8] = 0xffffffffffffffff;
    v9 = dat_10994f738;
    v8 = dat_10994f728;
    v30 = ((long **)a0)[9];
    v28 = ((unsigned long *)a0)[10];
    v34 = *v30;
    v33 = ((long *)a0)[0xc];
    *(char (*)[16])((long)a0 + 0x48) = dat_10994f728;
    *(char (*)[16])((long)a0 + 0x58) = v9;
    if (v33) {
      v27 = CONCAT17(-(0 <= v34),CONCAT16(-('\0' <= (char)((unsigned long)v34 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v34 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v34 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v34 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v34 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v34 >> 8)),-('\0' <= (char)v34)))))))) & 0x8080808080808080;
      v1 = &v30[1];
      v29 = v30;
label_1062f8a30:
      while (!v27) {
        v32 = &v1[1];
        v34 = *v1;
        v29 = &v29[-0x10];
        v27 = CONCAT17(-(0 <= v34),CONCAT16(-('\0' <= (char)((unsigned long)v34 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v34 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v34 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v34 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v34 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v34 >> 8)),-('\0' <= (char)v34)))))))) & 0x8080808080808080;
        v1 = v32;
      }
      v11 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
      v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
      v27 = v27 - 1 & v27;
      v11 = LZCOUNT(v11 >> 0x20 | v11 << 0x20) & 0x78;
      v33 -= 1;
      v2 = *(int *)((long)v29 + v11 * -2 + -8);
      if (v2 != -1) {
        v32 = *(long **)((long)v29 + v11 * -2 + -0x10);
        v3 = *(unsigned int *)((long)v29 + v11 * -2 + -4);
        v10 = v32;
        if (!v32[2]) {
          v32[2] = -1;
          if (!((long *)a0)[4]) {
            ((unsigned long *)a0)[4] = 0xffffffffffffffff;
            v34 = ((long *)a0)[5];
            if (*(long *)(v34 + 0x48)) {
              v23 = 0;
              v19 = v32[4];
              v21 = v19 * 0x517cc1b727220a95;
              v16 = *(long *)(v34 + 0x30);
              v17 = *(unsigned long *)(v34 + 0x38);
              v22 = v21 >> 0x39;
              v35 = CONCAT17(v22,CONCAT16(v22,CONCAT15(v22,CONCAT14(v22,CONCAT13(v22,CONCAT12(v22,CONCAT11(v22,v22)))))));
              v25 = v21 & v17;
              *(unsigned long *)v45 = *(unsigned long *)(v16 + v25);
              *(unsigned long *)&v45[8] = 0;
              v11 = CONCAT17(-((unsigned char)(*(unsigned long *)v45 >> 0x38) == v22),CONCAT16(-((unsigned char)(*(unsigned long *)v45 >> 0x30) == v22),CONCAT15(-((unsigned char)(*(unsigned long *)v45 >> 0x28) == v22),CONCAT14(-((unsigned char)(*(unsigned long *)v45 >> 0x20) == v22),CONCAT13(-((unsigned char)(*(unsigned long *)v45 >> 0x18) == v22),CONCAT12(-((unsigned char)(*(unsigned long *)v45 >> 0x10) == v22),CONCAT11(-((unsigned char)(*(unsigned long *)v45 >> 8) == v22),-((unsigned char)*(unsigned long *)v45 == v22)))))))) & 0x8080808080808080;
              while( true ) {
                if (!v11) {
                  if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v45,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v45,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v45,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v45,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v45,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v45,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v45,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v45,0) == '\xff')))))))),1) & 1)) {
                    v23 += 8;
                    v25 = v25 + v23 & v17;
                    *(unsigned long *)v45 = *(unsigned long *)(v16 + v25);
                    *(unsigned long *)&v45[8] = 0;
                    v11 = CONCAT17(-((unsigned char)(*(unsigned long *)v45 >> 0x38) == v22),CONCAT16(-((unsigned char)(*(unsigned long *)v45 >> 0x30) == v22),CONCAT15(-((unsigned char)(*(unsigned long *)v45 >> 0x28) == v22),CONCAT14(-((unsigned char)(*(unsigned long *)v45 >> 0x20) == v22),CONCAT13(-((unsigned char)(*(unsigned long *)v45 >> 0x18) == v22),CONCAT12(-((unsigned char)(*(unsigned long *)v45 >> 0x10) == v22),CONCAT11(-((unsigned char)(*(unsigned long *)v45 >> 8) == v22),-((unsigned char)*(unsigned long *)v45 == v22)))))))) & 0x8080808080808080;
                    continue;
                  }
                  break;
                }
                v5 = (v11 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v11 >> 7 & 0xff00ff00ff00ff) << 8;
                v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
                v26 = v16 + (v25 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v17) * -0x10;
                if (v19 == *(long *)(v26 + -0x10)) {
                  v24 = *(long **)(v26 + -8);
                  if ((v24 != (long *)0xffffffffffffffff) && (*v24)) {
                    if (v2) {
                      if (v2 != 1) // branch-flip
                        __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState11unload_node(v34,&v32[3]);
                      else {
                        *(unsigned int *)&v32[3] = 1;
                        ((unsigned int *)v32)[7] = v3;
                      }
                      goto label_1062f8d94;
                    }
                    if (v32[5]) {
                      __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState12clock_unlink(v34,&v32[3]);
                      v19 = v32[4];
                      v16 = *(long *)(v34 + 0x30);
                      v17 = *(unsigned long *)(v34 + 0x38);
                      v21 = v19 * 0x517cc1b727220a95;
                      v22 = v21 >> 0x39;
                      v35 = CONCAT17(v22,CONCAT16(v22,CONCAT15(v22,CONCAT14(v22,CONCAT13(v22,CONCAT12(v22,CONCAT11(v22,v22)))))));
                    }
                    v23 = 0;
                    v21 &= v17;
                    v6 = (char *)(v16 + v21);
                    v44 = *v6;
                    v46 = v6[1];
                    v48 = v6[2];
                    v50 = v6[3];
                    v52 = v6[4];
                    v54 = v6[5];
                    v56 = v6[6];
                    v58 = v6[7];
                    v37 = (unsigned long)v35 >> 8;
                    v38 = (unsigned long)v35 >> 0x10;
                    v39 = (unsigned long)v35 >> 0x18;
                    v40 = (unsigned long)v35 >> 0x20;
                    v41 = (unsigned long)v35 >> 0x28;
                    v42 = (unsigned long)v35 >> 0x30;
                    v43 = (unsigned long)v35 >> 0x38;
                    v11 = CONCAT17(-(v58 == v43),CONCAT16(-(v56 == v42),CONCAT15(-(v54 == v41),CONCAT14(-(v52 == v40),CONCAT13(-(v50 == v39),CONCAT12(-(v48 == v38),CONCAT11(-(v46 == v37),-(v44 == (char)v35)))))))) & 0x8080808080808080;
                    goto label_1062f8bd4;
                  }
                  break;
                }
                v11 = v11 - 1 & v11;
              }
            }
            ((unsigned long *)a0)[4] = 0;
            v32[2] = v32[2] + 1;
            v34 = *v32;
            *v32 = v34 + -1;
            LORelease();
            goto label_1062f8b80;
          }
          goto label_1062f9224;
        }
        goto label_1062f9218;
      }
      for (; v33; v33 = v33 + -1) {
        while (!v27) {
          v32 = &v1[1];
          v34 = *v1;
          v29 = &v29[-0x10];
          v27 = CONCAT17(-(0 <= v34),CONCAT16(-('\0' <= (char)((unsigned long)v34 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v34 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v34 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v34 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v34 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v34 >> 8)),-('\0' <= (char)v34)))))))) & 0x8080808080808080;
          v1 = v32;
        }
        v11 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
        v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
        v13 = (unsigned long *)((long)v29 + (LZCOUNT(v11 >> 0x20 | v11 << 0x20) & 0x78U) * -2 + -0x10);
        v32 = (long *)*v13;
        v34 = *v32;
        *v32 = v34 + -1;
        LORelease();
        if (v34 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(v13);
        }
        v27 = v27 - 1 & v27;
      }
    }
label_1062f8e38:
    if (v28)
      _quirks_memset.memset(v30,0xff,v28 + 9);
    v27 = v28;
    if (8 <= v28)
      v27 = (v28 + 1 >> 3) * 7;
    ((unsigned long *)a0)[10] = v28;
    ((unsigned long *)a0)[0xb] = v27;
    ((unsigned long *)a0)[0xc] = 0;
    ((long *)a0)[8] = ((long *)a0)[8] + 1;
    ((long **)a0)[9] = v30;
    if (((long *)a0)[0xd]) goto label_1062f923c;
    ((unsigned long *)a0)[0xd] = 0xffffffffffffffff;
    v1 = ((long **)a0)[0xe];
    v28 = ((unsigned long *)a0)[0xf];
    v34 = *v1;
    v33 = ((long *)a0)[0x11];
    v60 = SUB168(v9,0);
    v61 = SUB168(v9,8);
    v62 = SUB168(v8,0);
    v63 = SUB168(v8,8);
    ((unsigned long *)a0)[0xe] = v62;
    ((unsigned long *)a0)[0xf] = v63;
    ((unsigned long *)a0)[0x10] = v60;
    ((unsigned long *)a0)[0x11] = v61;
    if (v33) {
      v27 = CONCAT17(-(0 <= v34),CONCAT16(-('\0' <= (char)((unsigned long)v34 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v34 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v34 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v34 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v34 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v34 >> 8)),-('\0' <= (char)v34)))))))) & 0x8080808080808080;
      v30 = &v1[1];
      v29 = v1;
      do {
        while (!v27) {
          v32 = &v30[1];
          v34 = *v30;
          v29 = &v29[-8];
          v27 = CONCAT17(-(0 <= v34),CONCAT16(-('\0' <= (char)((unsigned long)v34 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v34 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v34 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v34 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v34 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v34 >> 8)),-('\0' <= (char)v34)))))))) & 0x8080808080808080;
          v30 = v32;
        }
        v11 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
        v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
        v32 = *(long **)((long)v29 + (0xfffffffffffffff8 - (LZCOUNT(v11 >> 0x20 | v11 << 0x20) & 0x78U)));
        v10 = v32;
        if (0x7fffffffffffffff <= (unsigned long)v32[2]) {
          __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994d698);
label_1062f920c:
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e378);
label_1062f9218:
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e148);
label_1062f9224:
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e3a8);
          goto label_1062f9230;
        }
        v32[2] = v32[2] + 1;
        if (((long *)a0)[4]) goto label_1062f920c;
        v34 = 0;
        v27 = v27 - 1 & v27;
        v33 -= 1;
        ((unsigned long *)a0)[4] = 0xffffffffffffffff;
        v19 = ((long *)a0)[5];
        v23 = v32[4];
        v25 = (v32[5] ^ ((unsigned long)(v23 * 0x517cc1b727220a95) >> 0x3b | v23 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v18 = v25 >> 0x39;
        v16 = *(long *)(v19 + 0x10);
        v17 = *(unsigned long *)(v19 + 0x18);
        v25 &= v17;
        v7 = (unsigned char *)(v16 + v25);
        v22 = *v7;
        v47 = v7[1];
        v49 = v7[2];
        v51 = v7[3];
        v53 = v7[4];
        v55 = v7[5];
        v57 = v7[6];
        v59 = v7[7];
        v11 = CONCAT17(-(v59 == v18),CONCAT16(-(v57 == v18),CONCAT15(-(v55 == v18),CONCAT14(-(v53 == v18),CONCAT13(-(v51 == v18),CONCAT12(-(v49 == v18),CONCAT11(-(v47 == v18),-(v22 == v18)))))))) & 0x8080808080808080;
label_1062f8f6c:
        if (!v11) {
          if (!(NEON_umaxv(CONCAT17(-(v59 == 0xff),CONCAT16(-(v57 == 0xff),CONCAT15(-(v55 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v51 == 0xff),CONCAT12(-(v49 == 0xff),CONCAT11(-(v47 == 0xff),-(v22 == 0xff)))))))),1) & 1)) {
            v34 += 8;
            v25 = v25 + v34 & v17;
            v7 = (unsigned char *)(v16 + v25);
            v22 = *v7;
            v47 = v7[1];
            v49 = v7[2];
            v51 = v7[3];
            v53 = v7[4];
            v55 = v7[5];
            v57 = v7[6];
            v59 = v7[7];
            v11 = CONCAT17(-(v59 == v18),CONCAT16(-(v57 == v18),CONCAT15(-(v55 == v18),CONCAT14(-(v53 == v18),CONCAT13(-(v51 == v18),CONCAT12(-(v49 == v18),CONCAT11(-(v47 == v18),-(v22 == v18)))))))) & 0x8080808080808080;
            goto label_1062f8f6c;
          }
          goto label_1062f908c;
        }
        v21 = (v11 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v11 >> 7 & 0xff00ff00ff00ff) << 8;
        v21 = (v21 & 0xffff0000ffff0000) >> 0x10 | (v21 & 0xffff0000ffff) << 0x10;
        v21 = v25 + ((unsigned long)LZCOUNT(v21 >> 0x20 | v21 << 0x20) >> 3) & v17;
        v26 = v16 + v21 * -0x18;
        if (v32[5] != *(unsigned long *)(v26 + -0x10) || v23 != *(long *)(v26 + -0x18)) {
          v11 = v11 - 1 & v11;
          goto label_1062f8f6c;
        }
        v34 = ((long)(v21 * 0x18) >> 3) * -0x5555555555555555;
        v13 = (unsigned long *)(v16 + (v34 - 8U & v17));
        v35 = *v13;
        v36 = *(unsigned long *)(v16 + v34);
        v11 = CONCAT17(-((char)((unsigned long)v36 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v36 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v36 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v36 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v36 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v36 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v36 >> 8) == '\xff'),-((char)v36 == '\xff'))))))));
        v11 = (v11 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v11 & 0x5555555555555555) << 1;
        v11 = (v11 & 0xcccccccccccccccc) >> 2 | (v11 & 0x3333333333333333) << 2;
        v11 = (v11 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v11 & 0xf0f0f0f0f0f0f0f) << 4;
        v11 = (v11 & 0xff00ff00ff00ff00) >> 8 | (v11 & 0xff00ff00ff00ff) << 8;
        v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
        if (8 <= ((unsigned long)LZCOUNT(v11 >> 0x20 | v11 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v35 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v35 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v35 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v35 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v35 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v35 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v35 >> 8) == '\xff'),-((char)v35 == '\xff'))))))))) >> 3)) // branch-flip
          v20 = 0x80;
        else {
          *(long *)(v19 + 0x20) = *(long *)(v19 + 0x20) + 1;
          v20 = 0xff;
        }
        *(char *)(v16 + v34) = v20;
        *(char *)&v13[1] = v20;
        *(long *)(v19 + 0x28) = *(long *)(v19 + 0x28) + -1;
        v34 = *(long *)(v26 + -8);
        if ((unsigned long)(v34 - 1U) <= 0xfffffffffffffffd) {
          v23 = *(long *)(v34 + 8);
          *(long *)(v34 + 8) = v23 + -1;
          LORelease();
          if (v23 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x38,8);
          }
        }
label_1062f908c:
        ((long *)a0)[4] = ((long *)a0)[4] + 1;
        v32[2] = v32[2] + -1;
        v34 = *v10;
        *v10 = v34 + -1;
        LORelease();
        if (v34 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&v10);
        }
      } while (v33);
    }
    if (v28)
      _quirks_memset.memset(v1,0xff,v28 + 9);
    v27 = v28;
    if (8 <= v28)
      v27 = (v28 + 1 >> 3) * 7;
    ((unsigned long *)a0)[0xf] = v28;
    ((unsigned long *)a0)[0x10] = v27;
    ((unsigned long *)a0)[0x11] = 0;
    ((long *)a0)[0xd] = ((long *)a0)[0xd] + 1;
    ((long **)a0)[0xe] = v1;
    if (!((long *)a0)[0x12]) {
      ((unsigned long *)a0)[0x12] = 0xffffffffffffffff;
      v33 = 0;
      if (((long *)a0)[0x16]) {
        v28 = ((unsigned long *)a0)[0x14];
        if (v28) { // branch-flip
          _quirks_memset.memset(((unsigned long *)a0)[0x13],0xff,v28 + 9);
          if (8 <= v28)
            v28 = (v28 + 1 >> 3) * 7;
          v33 = ((long *)a0)[0x12] + 1;
        }
        else {
          v33 = 0;
          v28 = 0;
        }
        ((unsigned long *)a0)[0x15] = v28;
        ((unsigned long *)a0)[0x16] = 0;
      }
      ((long *)a0)[0x12] = v33;
      v24 = v30;
      if (!((long *)a0)[0x1d]) {
        ((unsigned long *)a0)[0x1d] = 0xffffffffffffffff;
        v33 = 0;
        if (((long *)a0)[0x21]) {
          v28 = ((unsigned long *)a0)[0x1f];
          if (v28) { // branch-flip
            _quirks_memset.memset(((unsigned long *)a0)[0x1e],0xff,v28 + 9);
            if (8 <= v28)
              v28 = (v28 + 1 >> 3) * 7;
            v33 = ((long *)a0)[0x1d] + 1;
          }
          else {
            v33 = 0;
            v28 = 0;
          }
          ((unsigned long *)a0)[0x20] = v28;
          ((unsigned long *)a0)[0x21] = 0;
        }
        ((long *)a0)[0x1d] = v33;
        *v12 = v4;
        return;
      }
      goto label_1062f9254;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e360);
  v24 = v30;
label_1062f9254:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e348);
  v15 = v14;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v15,0x10994d578); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
label_1062f8bd4:
  if (!v11) {
    if (!(NEON_umaxv(CONCAT17(-(v58 == '\xff'),CONCAT16(-(v56 == '\xff'),CONCAT15(-(v54 == '\xff'),CONCAT14(-(v52 == '\xff'),CONCAT13(-(v50 == '\xff'),CONCAT12(-(v48 == '\xff'),CONCAT11(-(v46 == '\xff'),-(v44 == '\xff')))))))),1) & 1)) {
      v23 += 8;
      v21 = v21 + v23 & v17;
      v6 = (char *)(v16 + v21);
      v44 = *v6;
      v46 = v6[1];
      v48 = v6[2];
      v50 = v6[3];
      v52 = v6[4];
      v54 = v6[5];
      v56 = v6[6];
      v58 = v6[7];
      v11 = CONCAT17(-(v58 == v43),CONCAT16(-(v56 == v42),CONCAT15(-(v54 == v41),CONCAT14(-(v52 == v40),CONCAT13(-(v50 == v39),CONCAT12(-(v48 == v38),CONCAT11(-(v46 == v37),-(v44 == (char)v35)))))))) & 0x8080808080808080;
      goto label_1062f8bd4;
    }
    goto label_1062f8ce8;
  }
  v25 = (v11 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v11 >> 7 & 0xff00ff00ff00ff) << 8;
  v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
  v25 = v21 + ((unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3) & v17;
  v26 = v16 + v25 * -0x10;
  if (v19 != *(long *)(v26 + -0x10)) {
    v11 = v11 - 1 & v11;
    goto label_1062f8bd4;
  }
  v13 = (unsigned long *)(v16 + (v25 - 8 & v17));
  v35 = *v13;
  v36 = *(unsigned long *)(v16 + v25);
  v11 = CONCAT17(-((char)((unsigned long)v36 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v36 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v36 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v36 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v36 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v36 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v36 >> 8) == '\xff'),-((char)v36 == '\xff'))))))));
  v11 = (v11 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v11 & 0x5555555555555555) << 1;
  v11 = (v11 & 0xcccccccccccccccc) >> 2 | (v11 & 0x3333333333333333) << 2;
  v11 = (v11 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v11 & 0xf0f0f0f0f0f0f0f) << 4;
  v11 = (v11 & 0xff00ff00ff00ff00) >> 8 | (v11 & 0xff00ff00ff00ff) << 8;
  v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
  if (8 <= ((unsigned long)LZCOUNT(v11 >> 0x20 | v11 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v35 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v35 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v35 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v35 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v35 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v35 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v35 >> 8) == '\xff'),-((char)v35 == '\xff'))))))))) >> 3)) // branch-flip
    v20 = 0x80;
  else {
    *(long *)(v34 + 0x40) = *(long *)(v34 + 0x40) + 1;
    v20 = 0xff;
  }
  *(char *)(v16 + v25) = v20;
  *(char *)&v13[1] = v20;
  *(long *)(v34 + 0x48) = *(long *)(v34 + 0x48) + -1;
  v34 = *(long *)(v26 + -8);
  if (v34 != -1) {
    v23 = *(long *)(v34 + 8);
    *(long *)(v34 + 8) = v23 + -1;
    LORelease();
    if (v23 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x50,8);
    }
  }
label_1062f8ce8:
  v34 = v32[5];
  v32[5] = 0;
  if (v34) {
    v24 = (long *)(unsigned long)*(unsigned short *)&v32[9];
    if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0);
    else {
      dat_1099f7578 += 0x10;
    }
    v15 = dat_1099f7590;
    if (dat_1099f7590 <= v24) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v15,0x10994d578);
    }
    v31 = *(void **)(dat_1099f7588 + (long)v24 * 0x60 + 0x30);
    v11 = dat_1099f7578 - 0x10;
    LORelease();
    v17 = dat_1099f7578 & 0xfffffffffffffff2;
    dat_1099f7578 = v11;
    if (v17 == 0x12)
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
    (*v31)(v34);
  }
label_1062f8d94:
  ((long *)a0)[4] = ((long *)a0)[4] + 1;
  v32[2] = v32[2] + 1;
  v34 = *v10;
  *v10 = v34 + -1;
  LORelease();
label_1062f8b80:
  if (v34 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v10);
  }
  if (!v33) goto label_1062f8e38;
  goto label_1062f8a30;
}

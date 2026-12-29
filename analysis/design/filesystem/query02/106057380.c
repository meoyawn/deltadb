// Generated c pseudocode; not original source.
// Address: 0x106057380; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMs6_NtCs3D23YHuNlAj_7deltadb9file_treeNtB5_12FileContents18clean_text_endings(unsigned char *a0,unsigned char *a1) // return-dupe
{
  unsigned short v1; // q0 | q1 | q2 | q3
  unsigned short v2; // q2
  bool v3; // tmp
  unsigned int v4 [6]; // stack - 0x38 | w8
  unsigned char *v5; // x0 | x1 | x19 | x9
  unsigned char *v6; // x0 | x11 | x20 | x8 | x9
  unsigned long v7; // x8
  unsigned long v8; // x1 | x11 | x8 | x9
  unsigned char *v9; // x0 | x1 | x11 | x20 | x8 | x9
  unsigned char *v10; // x0 | x12 | x20 | x8 | x9
  unsigned char *v11; // x9
  unsigned char *v12; // x9
  unsigned char *v13; // x10
  unsigned char *v14; // x10
  long v15; // x12
  unsigned short v16; // h0 | h1 | h2 | h3 | q1 | q2
  unsigned int v17; // s0 | s1 | s2 | s3
  undefined6 v18; // d0 | d1 | d2 | d3
  char v19 [16]; // d0 | q0
  char v20 [16]; // d0 | q0
  char v21 [16]; // d0 | q0
  char v22 [16]; // d0 | q0
  unsigned char v23; // b1 | b2
  char v24 [16]; // b1 | d1 | h1 | q1 | s1
  unsigned short v25; // h1 | q0 | q1 | q2 | q3
  char v26 [16]; // d1 | q1
  char v27 [16]; // d1 | q1
  char v28 [16]; // d1 | q1
  unsigned char v29; // h1 | h2
  unsigned char v30; // s1 | s2
  unsigned char v31; // s1 | s2
  unsigned char v32; // d1 | d2
  unsigned char v33; // d1 | d2
  unsigned char v34; // d1 | d2
  unsigned char v35; // d1 | d2
  unsigned char v36; // b2 | q2
  unsigned short v37; // h2 | q0 | q1 | q2 | q3
  unsigned int v38; // s2
  undefined6 v39; // d2
  char v40 [16]; // d2 | q2
  char v41 [16]; // d2 | q2
  char v42 [16]; // d2 | q2
  char v43 [16]; // d2 | q2
  char v44 [16]; // d2 | q2
  unsigned char v45; // h2 | q2
  unsigned char v46; // q2 | s2
  unsigned char v47; // q2 | s2
  unsigned char v48; // d2 | q2
  unsigned char v49; // d2 | q2
  unsigned char v50; // d2 | q2
  unsigned char v51; // d2 | q2
  char v52 [16]; // b3 | d3 | h3 | q3 | s3
  char v53 [16]; // d3 | q3
  unsigned char v54; // b4
  unsigned char v55; // b4
  unsigned char v56; // h4
  unsigned char v57; // h4
  unsigned char v58; // s4
  unsigned char v59; // s4
  unsigned char v60; // s4
  unsigned char v61; // s4
  unsigned char v62; // d4
  unsigned char v63; // d4
  unsigned char v64; // d4
  unsigned char v65; // d4
  unsigned char v66; // d4
  unsigned char v67; // d4
  unsigned char v68; // d4
  unsigned char v69; // d4
  unsigned char v70; // q4
  unsigned char v71; // q4
  unsigned char v72; // q4
  unsigned char v73; // q4
  unsigned char v74; // q4
  unsigned char v75; // q4
  unsigned char v76; // q4
  unsigned char v77; // q4
  unsigned char v78; // q4
  unsigned char v79; // q4
  unsigned char v80; // q4
  unsigned char v81; // q4
  unsigned char v82; // q4
  unsigned char v83; // q4
  unsigned char v84; // q4
  unsigned char v85; // q4
  char v86 [16]; // b7 | d7 | h7 | q7 | s7
  
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v4);
  if (v4[0] & 1)
    return 2;
  if (!a1)
    return 0;
  v14 = &a0[(long)a1];
  if ((unsigned char *)0x10 <= a1) {
    v16 = CONCAT11(-(a0[1] == 0) | -(a0[1] == 0xd),-(*a0 == 0) | -(*a0 == 0xd));
    v17 = CONCAT13(-(a0[3] == 0) | -(a0[3] == 0xd),CONCAT12(-(a0[2] == 0) | -(a0[2] == 0xd),v16));
    v18 = CONCAT15(-(a0[5] == 0) | -(a0[5] == 0xd),CONCAT14(-(a0[4] == 0) | -(a0[4] == 0xd),v17));
    *(unsigned long *)v19 = CONCAT17(-(a0[7] == 0) | -(a0[7] == 0xd),CONCAT16(-(a0[6] == 0) | -(a0[6] == 0xd),v18));
    v19[8] = -(a0[8] == 0) | -(a0[8] == 0xd);
    v19[9] = -(a0[9] == 0) | -(a0[9] == 0xd);
    v19[10] = -(a0[10] == 0) | -(a0[10] == 0xd);
    v19[0xb] = -(a0[0xb] == 0) | -(a0[0xb] == 0xd);
    v19[0xc] = -(a0[0xc] == 0) | -(a0[0xc] == 0xd);
    v19[0xd] = -(a0[0xd] == 0) | -(a0[0xd] == 0xd);
    v19[0xe] = -(a0[0xe] == 0) | -(a0[0xe] == 0xd);
    v19[0xf] = -(a0[0xf] == 0) | -(a0[0xf] == 0xd);
    v1 = CONCAT11(v19[9],v19[8]);
    v37 = CONCAT11(v19[0xb],v19[10]);
    v25 = CONCAT11(v19[0xd],v19[0xc]);
    v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v19,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v19 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
    if (!v8) goto label_106057444;
    v8 >>= 3;
    v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
    v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
    v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
    v6 = &a0[(unsigned long)LZCOUNT(v8 >> 0x20 | v8 << 0x20) >> 2];
    v5 = &v6[-(long)a0];
    goto label_106057430;
  }
  v6 = a0;
  v5 = a1;
  while (*v6 && *v6 != 0xd) {
    v6 = &v6[1];
    v5 = &v5[-1];
    if (!v5)
      return 0;
  }
label_10605754c:
  v5 = &v6[-(long)a0];
label_106057430:
  if (a1 <= v5) {
    while( true ) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v5,a1,s_10993fde0);
      v14 = v13;
label_106057444:
      v5 = (unsigned char *)(0x10 - ((unsigned long)a0 & 0xf));
      v6 = &a0[(long)v5];
      if ((a1 <= (unsigned char *)0x1f) || (&a1[-0x20] < v5)) {
label_1060574a4:
        goto label_1060574ac;
      }
      while( true ) {
        v36 = -(*v6 == 0xd) | -(*v6 == 0);
        v45 = -(v6[1] == 0xd) | -(v6[1] == 0);
        v37 = CONCAT11(v45,v36);
        v46 = -(v6[2] == 0xd) | -(v6[2] == 0);
        v47 = -(v6[3] == 0xd) | -(v6[3] == 0);
        v38 = CONCAT13(v47,CONCAT12(v46,v37));
        v48 = -(v6[4] == 0xd) | -(v6[4] == 0);
        v49 = -(v6[5] == 0xd) | -(v6[5] == 0);
        v39 = CONCAT15(v49,CONCAT14(v48,v38));
        v50 = -(v6[6] == 0xd) | -(v6[6] == 0);
        v51 = -(v6[7] == 0xd) | -(v6[7] == 0);
        *(unsigned long *)v40 = CONCAT17(v51,CONCAT16(v50,v39));
        v40[8] = -(v6[8] == 0xd) | -(v6[8] == 0);
        v40[9] = -(v6[9] == 0xd) | -(v6[9] == 0);
        v40[10] = -(v6[10] == 0xd) | -(v6[10] == 0);
        v40[0xb] = -(v6[0xb] == 0xd) | -(v6[0xb] == 0);
        v40[0xc] = -(v6[0xc] == 0xd) | -(v6[0xc] == 0);
        v40[0xd] = -(v6[0xd] == 0xd) | -(v6[0xd] == 0);
        v40[0xe] = -(v6[0xe] == 0xd) | -(v6[0xe] == 0);
        v40[0xf] = -(v6[0xf] == 0xd) | -(v6[0xf] == 0);
        v23 = -(v6[0x10] == 0xd) | -(v6[0x10] == 0);
        v29 = -(v6[0x11] == 0xd) | -(v6[0x11] == 0);
        v25 = CONCAT11(v29,v23);
        v30 = -(v6[0x12] == 0xd) | -(v6[0x12] == 0);
        v31 = -(v6[0x13] == 0xd) | -(v6[0x13] == 0);
        v17 = CONCAT13(v31,CONCAT12(v30,v25));
        v32 = -(v6[0x14] == 0xd) | -(v6[0x14] == 0);
        v33 = -(v6[0x15] == 0xd) | -(v6[0x15] == 0);
        v18 = CONCAT15(v33,CONCAT14(v32,v17));
        v34 = -(v6[0x16] == 0xd) | -(v6[0x16] == 0);
        v35 = -(v6[0x17] == 0xd) | -(v6[0x17] == 0);
        *(unsigned long *)v26 = CONCAT17(v35,CONCAT16(v34,v18));
        v26[8] = -(v6[0x18] == 0xd) | -(v6[0x18] == 0);
        v26[9] = -(v6[0x19] == 0xd) | -(v6[0x19] == 0);
        v26[10] = -(v6[0x1a] == 0xd) | -(v6[0x1a] == 0);
        v26[0xb] = -(v6[0x1b] == 0xd) | -(v6[0x1b] == 0);
        v26[0xc] = -(v6[0x1c] == 0xd) | -(v6[0x1c] == 0);
        v26[0xd] = -(v6[0x1d] == 0xd) | -(v6[0x1d] == 0);
        v26[0xe] = -(v6[0x1e] == 0xd) | -(v6[0x1e] == 0);
        v26[0xf] = -(v6[0x1f] == 0xd) | -(v6[0x1f] == 0);
        v52[0] = v23 | v36;
        v52[1] = v29 | v45;
        v52[2] = v30 | v46;
        v52[3] = v31 | v47;
        v52[4] = v32 | v48;
        v52[5] = v33 | v49;
        v52[6] = v34 | v50;
        v52[7] = v35 | v51;
        v52[8] = v26[8] | v40[8];
        v52[9] = v26[9] | v40[9];
        v52[10] = v26[10] | v40[10];
        v52[0xb] = v26[0xb] | v40[0xb];
        v52[0xc] = v26[0xc] | v40[0xc];
        v52[0xd] = v26[0xd] | v40[0xd];
        v52[0xe] = v26[0xe] | v40[0xe];
        v52[0xf] = v26[0xf] | v40[0xf];
        if (SUB168(NEON_umaxp(*(unsigned __int128 *)v52,*(unsigned __int128 *)v52,1),0)) break;
        v6 = &v6[0x20];
        if (&v14[-0x20] < v6) goto label_1060574a4;
      }
      v2 = CONCAT11(v40[9],v40[8]);
      v16 = CONCAT11(v40[0xb],v40[10]);
      v1 = CONCAT11(v40[0xd],v40[0xc]);
      v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v40,0xe) >> 4),CONCAT16((char)(v1 >> 4),CONCAT15((char)(v16 >> 4),CONCAT14((char)(v2 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v40 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v39 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v38 >> 0x14),(char)(v37 >> 4)))))))) & 0x8888888888888888;
      if (v8) goto label_106057538;
      v16 = CONCAT11(v26[9],v26[8]);
      v1 = CONCAT11(v26[0xb],v26[10]);
      v37 = CONCAT11(v26[0xd],v26[0xc]);
      v8 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v26,0xe) >> 4),CONCAT16((char)(v37 >> 4),CONCAT15((char)(v1 >> 4),CONCAT14((char)(v16 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v26 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888) >> 3;
      v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
      v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
      v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
      v6 = &v6[((unsigned long)LZCOUNT(v8 >> 0x20 | v8 << 0x20) >> 2) + 0x10];
      v5 = &v6[-(long)a0];
      if (v5 < a1) break;
    }
  }
  v9 = &a0[(long)v5];
  if (*v9 != 0xd)
    return 2;
  if (a0 < v6) {
    if (0x10 <= v5) { // branch-flip
      v16 = CONCAT11(-(a0[1] == 10),-(*a0 == 10));
      v17 = CONCAT13(-(a0[3] == 10),CONCAT12(-(a0[2] == 10),v16));
      v18 = CONCAT15(-(a0[5] == 10),CONCAT14(-(a0[4] == 10),v17));
      *(unsigned long *)v21 = CONCAT17(-(a0[7] == 10),CONCAT16(-(a0[6] == 10),v18));
      v21[8] = -(a0[8] == 10);
      v21[9] = -(a0[9] == 10);
      v21[10] = -(a0[10] == 10);
      v21[0xb] = -(a0[0xb] == 10);
      v21[0xc] = -(a0[0xc] == 10);
      v21[0xd] = -(a0[0xd] == 10);
      v21[0xe] = -(a0[0xe] == 10);
      v21[0xf] = -(a0[0xf] == 10);
      v1 = CONCAT11(v21[9],v21[8]);
      v37 = CONCAT11(v21[0xb],v21[10]);
      v25 = CONCAT11(v21[0xd],v21[0xc]);
      if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v21,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v21 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888)
        return 2;
      v15 = 0x10 - ((unsigned long)a0 & 0xf);
      v10 = &a0[v15];
      if ((0x40 <= v5) && (v15 <= (long)&v5[-0x40])) {
        do {
          v24[0] = -((char)((-(v10[0x30] == 10) | -(v10[0x10] == 10) | -(*v10 == 10) | -(v10[0x20] == 10)) << 7) < '\0');
          v24[1] = -((char)((-(v10[0x31] == 10) | -(v10[0x11] == 10) | -(v10[1] == 10) | -(v10[0x21] == 10)) << 7) < '\0');
          v24[2] = -((char)((-(v10[0x32] == 10) | -(v10[0x12] == 10) | -(v10[2] == 10) | -(v10[0x22] == 10)) << 7) < '\0');
          v24[3] = -((char)((-(v10[0x33] == 10) | -(v10[0x13] == 10) | -(v10[3] == 10) | -(v10[0x23] == 10)) << 7) < '\0');
          v24[4] = -((char)((-(v10[0x34] == 10) | -(v10[0x14] == 10) | -(v10[4] == 10) | -(v10[0x24] == 10)) << 7) < '\0');
          v24[5] = -((char)((-(v10[0x35] == 10) | -(v10[0x15] == 10) | -(v10[5] == 10) | -(v10[0x25] == 10)) << 7) < '\0');
          v24[6] = -((char)((-(v10[0x36] == 10) | -(v10[0x16] == 10) | -(v10[6] == 10) | -(v10[0x26] == 10)) << 7) < '\0');
          v24[7] = -((char)((-(v10[0x37] == 10) | -(v10[0x17] == 10) | -(v10[7] == 10) | -(v10[0x27] == 10)) << 7) < '\0');
          v24[8] = -((char)((-(v10[0x38] == 10) | -(v10[0x18] == 10) | -(v10[8] == 10) | -(v10[0x28] == 10)) << 7) < '\0');
          v24[9] = -((char)((-(v10[0x39] == 10) | -(v10[0x19] == 10) | -(v10[9] == 10) | -(v10[0x29] == 10)) << 7) < '\0');
          v24[10] = -((char)((-(v10[0x3a] == 10) | -(v10[0x1a] == 10) | -(v10[10] == 10) | -(v10[0x2a] == 10)) << 7) < '\0');
          v24[0xb] = -((char)((-(v10[0x3b] == 10) | -(v10[0x1b] == 10) | -(v10[0xb] == 10) | -(v10[0x2b] == 10)) << 7) < '\0');
          v24[0xc] = -((char)((-(v10[0x3c] == 10) | -(v10[0x1c] == 10) | -(v10[0xc] == 10) | -(v10[0x2c] == 10)) << 7) < '\0');
          v24[0xd] = -((char)((-(v10[0x3d] == 10) | -(v10[0x1d] == 10) | -(v10[0xd] == 10) | -(v10[0x2d] == 10)) << 7) < '\0');
          v24[0xe] = -((char)((-(v10[0x3e] == 10) | -(v10[0x1e] == 10) | -(v10[0xe] == 10) | -(v10[0x2e] == 10)) << 7) < '\0');
          v24[0xf] = -((char)((-(v10[0x3f] == 10) | -(v10[0x1f] == 10) | -(v10[0xf] == 10) | -(v10[0x2f] == 10)) << 7) < '\0');
          if (SUB168(NEON_umaxp(*(unsigned __int128 *)v24,*(unsigned __int128 *)v24,1),0))
            return 2;
          v10 = &v10[0x40];
        } while (v10 <= &v9[-0x40]);
      }
      while (v10 <= &v9[-0x10]) {
        v11 = &v10[0x10];
        v16 = CONCAT11(-(v10[1] == 10),-(*v10 == 10));
        v17 = CONCAT13(-(v10[3] == 10),CONCAT12(-(v10[2] == 10),v16));
        v18 = CONCAT15(-(v10[5] == 10),CONCAT14(-(v10[4] == 10),v17));
        *(unsigned long *)v28 = CONCAT17(-(v10[7] == 10),CONCAT16(-(v10[6] == 10),v18));
        v28[8] = -(v10[8] == 10);
        v28[9] = -(v10[9] == 10);
        v28[10] = -(v10[10] == 10);
        v28[0xb] = -(v10[0xb] == 10);
        v28[0xc] = -(v10[0xc] == 10);
        v28[0xd] = -(v10[0xd] == 10);
        v28[0xe] = -(v10[0xe] == 10);
        v28[0xf] = -(v10[0xf] == 10);
        v1 = CONCAT11(v28[9],v28[8]);
        v37 = CONCAT11(v28[0xb],v28[10]);
        v25 = CONCAT11(v28[0xd],v28[0xc]);
        v10 = v11;
        if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v28,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v28 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888)
          return 2;
      }
      if (v10 < v6) {
        v16 = CONCAT11(-(v6[-0xf] == 10),-(v6[-0x10] == 10));
        v17 = CONCAT13(-(v6[-0xd] == 10),CONCAT12(-(v6[-0xe] == 10),v16));
        v18 = CONCAT15(-(v6[-0xb] == 10),CONCAT14(-(v6[-0xc] == 10),v17));
        *(unsigned long *)v22 = CONCAT17(-(v6[-9] == 10),CONCAT16(-(v6[-10] == 10),v18));
        v22[8] = -(v6[-8] == 10);
        v22[9] = -(v6[-7] == 10);
        v22[10] = -(v6[-6] == 10);
        v22[0xb] = -(v6[-5] == 10);
        v22[0xc] = -(v6[-4] == 10);
        v22[0xd] = -(v6[-3] == 10);
        v22[0xe] = -(v6[-2] == 10);
        v22[0xf] = -(v6[-1] == 10);
        v1 = CONCAT11(v22[9],v22[8]);
        v37 = CONCAT11(v22[0xb],v22[10]);
        v25 = CONCAT11(v22[0xd],v22[0xc]);
        if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v22,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v22 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888)
          return 2;
      }
    }
    else {
      v8 = (unsigned long)v5 & 3;
      v9 = a0;
      if (v8) {
        v10 = a0;
        do {
          v9 = &v10[1];
          if (*v10 == 10)
            return 2;
          v8 -= 1;
          v10 = v9;
        } while (v8);
      }
      if ((unsigned char *)0x3 <= &v5[-1]) {
        do {
          if (*v9 == 10)
            return 2;
          if (v9[1] == 10)
            return 2;
          if (v9[2] == 10)
            return 2;
          if (v9[3] == 10)
            return 2;
          v9 = &v9[4];
        } while (v9 != v6);
      }
    }
  }
  v6 = &v5[1];
  if (a1 <= v6)
    return 2;
  v10 = &a0[(long)v6];
  v7 = 2;
  v3 = 1;
  v9 = &a0[(long)v6];
  while( true ) {
    if (0x10 <= (unsigned long)(v14 - v9)) { // branch-flip
      v23 = *v9;
      v29 = v9[1];
      v30 = v9[2];
      v31 = v9[3];
      v32 = v9[4];
      v33 = v9[5];
      v34 = v9[6];
      v35 = v9[7];
      v36 = v9[8];
      v45 = v9[9];
      v46 = v9[10];
      v47 = v9[0xb];
      v48 = v9[0xc];
      v49 = v9[0xd];
      v50 = v9[0xe];
      v51 = v9[0xf];
      v16 = CONCAT11(-(v29 == 10) | -(v29 == 0) | -(v29 == 0xd),-(v23 == 10) | -(v23 == 0) | -(v23 == 0xd));
      v17 = CONCAT13(-(v31 == 10) | -(v31 == 0) | -(v31 == 0xd),CONCAT12(-(v30 == 10) | -(v30 == 0) | -(v30 == 0xd),v16));
      v18 = CONCAT15(-(v33 == 10) | -(v33 == 0) | -(v33 == 0xd),CONCAT14(-(v32 == 10) | -(v32 == 0) | -(v32 == 0xd),v17));
      *(unsigned long *)v41 = CONCAT17(-(v35 == 10) | -(v35 == 0) | -(v35 == 0xd),CONCAT16(-(v34 == 10) | -(v34 == 0) | -(v34 == 0xd),v18));
      v41[8] = -(v36 == 10) | -(v36 == 0) | -(v36 == 0xd);
      v41[9] = -(v45 == 10) | -(v45 == 0) | -(v45 == 0xd);
      v41[10] = -(v46 == 10) | -(v46 == 0) | -(v46 == 0xd);
      v41[0xb] = -(v47 == 10) | -(v47 == 0) | -(v47 == 0xd);
      v41[0xc] = -(v48 == 10) | -(v48 == 0) | -(v48 == 0xd);
      v41[0xd] = -(v49 == 10) | -(v49 == 0) | -(v49 == 0xd);
      v41[0xe] = -(v50 == 10) | -(v50 == 0) | -(v50 == 0xd);
      v41[0xf] = -(v51 == 10) | -(v51 == 0) | -(v51 == 0xd);
      v1 = CONCAT11(v41[9],v41[8]);
      v37 = CONCAT11(v41[0xb],v41[10]);
      v25 = CONCAT11(v41[0xd],v41[0xc]);
      v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v41,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v41 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
      if (!v8) {
        v11 = (unsigned char *)(((unsigned long)v9 & 0xfffffffffffffff0) + 0x10);
        if (0x20 <= (unsigned long)(v14 - v9)) {
          for (; v11 <= &v14[-0x20]; v11 = &v11[0x20]) {
            v23 = *v11;
            v29 = v11[1];
            v30 = v11[2];
            v31 = v11[3];
            v32 = v11[4];
            v33 = v11[5];
            v34 = v11[6];
            v35 = v11[7];
            v36 = v11[8];
            v45 = v11[9];
            v46 = v11[10];
            v47 = v11[0xb];
            v48 = v11[0xc];
            v49 = v11[0xd];
            v50 = v11[0xe];
            v51 = v11[0xf];
            v54 = v11[0x10];
            v56 = v11[0x11];
            v58 = v11[0x12];
            v60 = v11[0x13];
            v62 = v11[0x14];
            v64 = v11[0x15];
            v66 = v11[0x16];
            v68 = v11[0x17];
            v70 = v11[0x18];
            v72 = v11[0x19];
            v74 = v11[0x1a];
            v76 = v11[0x1b];
            v78 = v11[0x1c];
            v80 = v11[0x1d];
            v82 = v11[0x1e];
            v84 = v11[0x1f];
            v55 = -(v54 == 0) | -(v54 == 0xd);
            v57 = -(v56 == 0) | -(v56 == 0xd);
            v59 = -(v58 == 0) | -(v58 == 0xd);
            v61 = -(v60 == 0) | -(v60 == 0xd);
            v63 = -(v62 == 0) | -(v62 == 0xd);
            v65 = -(v64 == 0) | -(v64 == 0xd);
            v67 = -(v66 == 0) | -(v66 == 0xd);
            v69 = -(v68 == 0) | -(v68 == 0xd);
            v71 = -(v70 == 0) | -(v70 == 0xd);
            v73 = -(v72 == 0) | -(v72 == 0xd);
            v75 = -(v74 == 0) | -(v74 == 0xd);
            v77 = -(v76 == 0) | -(v76 == 0xd);
            v79 = -(v78 == 0) | -(v78 == 0xd);
            v81 = -(v80 == 0) | -(v80 == 0xd);
            v83 = -(v82 == 0) | -(v82 == 0xd);
            v85 = -(v84 == 0) | -(v84 == 0xd);
            v86[0] = -(v23 == 0) | -(v23 == 10) | -(v23 == 0xd) | -(v54 == 10) | v55;
            v86[1] = -(v29 == 0) | -(v29 == 10) | -(v29 == 0xd) | -(v56 == 10) | v57;
            v86[2] = -(v30 == 0) | -(v30 == 10) | -(v30 == 0xd) | -(v58 == 10) | v59;
            v86[3] = -(v31 == 0) | -(v31 == 10) | -(v31 == 0xd) | -(v60 == 10) | v61;
            v86[4] = -(v32 == 0) | -(v32 == 10) | -(v32 == 0xd) | -(v62 == 10) | v63;
            v86[5] = -(v33 == 0) | -(v33 == 10) | -(v33 == 0xd) | -(v64 == 10) | v65;
            v86[6] = -(v34 == 0) | -(v34 == 10) | -(v34 == 0xd) | -(v66 == 10) | v67;
            v86[7] = -(v35 == 0) | -(v35 == 10) | -(v35 == 0xd) | -(v68 == 10) | v69;
            v86[8] = -(v36 == 0) | -(v36 == 10) | -(v36 == 0xd) | -(v70 == 10) | v71;
            v86[9] = -(v45 == 0) | -(v45 == 10) | -(v45 == 0xd) | -(v72 == 10) | v73;
            v86[10] = -(v46 == 0) | -(v46 == 10) | -(v46 == 0xd) | -(v74 == 10) | v75;
            v86[0xb] = -(v47 == 0) | -(v47 == 10) | -(v47 == 0xd) | -(v76 == 10) | v77;
            v86[0xc] = -(v48 == 0) | -(v48 == 10) | -(v48 == 0xd) | -(v78 == 10) | v79;
            v86[0xd] = -(v49 == 0) | -(v49 == 10) | -(v49 == 0xd) | -(v80 == 10) | v81;
            v86[0xe] = -(v50 == 0) | -(v50 == 10) | -(v50 == 0xd) | -(v82 == 10) | v83;
            v86[0xf] = -(v51 == 0) | -(v51 == 10) | -(v51 == 0xd) | -(v84 == 10) | v85;
            if (SUB168(NEON_umaxp(*(unsigned __int128 *)v86,*(unsigned __int128 *)v86,1),0)) {
              v16 = CONCAT11(-(v29 == 0) | -(v29 == 0xd) | -(v29 == 10),-(v23 == 0) | -(v23 == 0xd) | -(v23 == 10));
              v17 = CONCAT13(-(v31 == 0) | -(v31 == 0xd) | -(v31 == 10),CONCAT12(-(v30 == 0) | -(v30 == 0xd) | -(v30 == 10),v16));
              v18 = CONCAT15(-(v33 == 0) | -(v33 == 0xd) | -(v33 == 10),CONCAT14(-(v32 == 0) | -(v32 == 0xd) | -(v32 == 10),v17));
              *(unsigned long *)v53 = CONCAT17(-(v35 == 0) | -(v35 == 0xd) | -(v35 == 10),CONCAT16(-(v34 == 0) | -(v34 == 0xd) | -(v34 == 10),v18));
              v53[8] = -(v36 == 0) | -(v36 == 0xd) | -(v36 == 10);
              v53[9] = -(v45 == 0) | -(v45 == 0xd) | -(v45 == 10);
              v53[10] = -(v46 == 0) | -(v46 == 0xd) | -(v46 == 10);
              v53[0xb] = -(v47 == 0) | -(v47 == 0xd) | -(v47 == 10);
              v53[0xc] = -(v48 == 0) | -(v48 == 0xd) | -(v48 == 10);
              v53[0xd] = -(v49 == 0) | -(v49 == 0xd) | -(v49 == 10);
              v53[0xe] = -(v50 == 0) | -(v50 == 0xd) | -(v50 == 10);
              v53[0xf] = -(v51 == 0) | -(v51 == 0xd) | -(v51 == 10);
              v1 = CONCAT11(v53[9],v53[8]);
              v37 = CONCAT11(v53[0xb],v53[10]);
              v25 = CONCAT11(v53[0xd],v53[0xc]);
              v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v53,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v53 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
              if (v8) {
                v8 >>= 3;
                v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
                v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
                v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
                v8 = v8 >> 0x20 | v8 << 0x20;
                goto label_106057878;
              }
              v16 = CONCAT11(v57 | -(v56 == 10),v55 | -(v54 == 10));
              v17 = CONCAT13(v61 | -(v60 == 10),CONCAT12(v59 | -(v58 == 10),v16));
              v18 = CONCAT15(v65 | -(v64 == 10),CONCAT14(v63 | -(v62 == 10),v17));
              *(unsigned long *)v44 = CONCAT17(v69 | -(v68 == 10),CONCAT16(v67 | -(v66 == 10),v18));
              v44[8] = v71 | -(v70 == 10);
              v44[9] = v73 | -(v72 == 10);
              v44[10] = v75 | -(v74 == 10);
              v44[0xb] = v77 | -(v76 == 10);
              v44[0xc] = v79 | -(v78 == 10);
              v44[0xd] = v81 | -(v80 == 10);
              v44[0xe] = v83 | -(v82 == 10);
              v44[0xf] = v85 | -(v84 == 10);
              v1 = CONCAT11(v44[9],v44[8]);
              v37 = CONCAT11(v44[0xb],v44[10]);
              v25 = CONCAT11(v44[0xd],v44[0xc]);
              v8 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v44,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v44 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888) >> 3;
              v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
              v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
              v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
              v9 = &v11[((unsigned long)LZCOUNT(v8 >> 0x20 | v8 << 0x20) >> 2) + 0x10];
              v11 = &v9[v6 - v10];
              goto label_1060578f8;
            }
          }
        }
        for (; v11 <= &v14[-0x10]; v11 = &v11[0x10]) {
          v23 = *v11;
          v29 = v11[1];
          v30 = v11[2];
          v31 = v11[3];
          v32 = v11[4];
          v33 = v11[5];
          v34 = v11[6];
          v35 = v11[7];
          v36 = v11[8];
          v45 = v11[9];
          v46 = v11[10];
          v47 = v11[0xb];
          v48 = v11[0xc];
          v49 = v11[0xd];
          v50 = v11[0xe];
          v51 = v11[0xf];
          v16 = CONCAT11(-(v29 == 10) | -(v29 == 0xd) | -(v29 == 0),-(v23 == 10) | -(v23 == 0xd) | -(v23 == 0));
          v17 = CONCAT13(-(v31 == 10) | -(v31 == 0xd) | -(v31 == 0),CONCAT12(-(v30 == 10) | -(v30 == 0xd) | -(v30 == 0),v16));
          v18 = CONCAT15(-(v33 == 10) | -(v33 == 0xd) | -(v33 == 0),CONCAT14(-(v32 == 10) | -(v32 == 0xd) | -(v32 == 0),v17));
          *(unsigned long *)v42 = CONCAT17(-(v35 == 10) | -(v35 == 0xd) | -(v35 == 0),CONCAT16(-(v34 == 10) | -(v34 == 0xd) | -(v34 == 0),v18));
          v42[8] = -(v36 == 10) | -(v36 == 0xd) | -(v36 == 0);
          v42[9] = -(v45 == 10) | -(v45 == 0xd) | -(v45 == 0);
          v42[10] = -(v46 == 10) | -(v46 == 0xd) | -(v46 == 0);
          v42[0xb] = -(v47 == 10) | -(v47 == 0xd) | -(v47 == 0);
          v42[0xc] = -(v48 == 10) | -(v48 == 0xd) | -(v48 == 0);
          v42[0xd] = -(v49 == 10) | -(v49 == 0xd) | -(v49 == 0);
          v42[0xe] = -(v50 == 10) | -(v50 == 0xd) | -(v50 == 0);
          v42[0xf] = -(v51 == 10) | -(v51 == 0xd) | -(v51 == 0);
          v1 = CONCAT11(v42[9],v42[8]);
          v37 = CONCAT11(v42[0xb],v42[10]);
          v25 = CONCAT11(v42[0xd],v42[0xc]);
          v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v42,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v42 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
          if (v8) goto label_106057874;
        }
        if (v14 <= v11)
          return v7;
        v11 = &a0[(long)&a1[-0x10]];
        v23 = *v11;
        v29 = a0[(long)&a1[-0xf]];
        v30 = a0[(long)&a1[-0xe]];
        v31 = a0[(long)&a1[-0xd]];
        v32 = a0[(long)&a1[-0xc]];
        v33 = a0[(long)&a1[-0xb]];
        v34 = a0[(long)&a1[-10]];
        v35 = a0[(long)&a1[-9]];
        v36 = a0[(long)&a1[-8]];
        v45 = a0[(long)&a1[-7]];
        v46 = a0[(long)&a1[-6]];
        v47 = a0[(long)&a1[-5]];
        v48 = a0[(long)&a1[-4]];
        v49 = a0[(long)&a1[-3]];
        v50 = a0[(long)&a1[-2]];
        v51 = a0[(long)&a1[-1]];
        v16 = CONCAT11(-(v29 == 10) | -(v29 == 0xd) | -(v29 == 0),-(v23 == 10) | -(v23 == 0xd) | -(v23 == 0));
        v17 = CONCAT13(-(v31 == 10) | -(v31 == 0xd) | -(v31 == 0),CONCAT12(-(v30 == 10) | -(v30 == 0xd) | -(v30 == 0),v16));
        v18 = CONCAT15(-(v33 == 10) | -(v33 == 0xd) | -(v33 == 0),CONCAT14(-(v32 == 10) | -(v32 == 0xd) | -(v32 == 0),v17));
        *(unsigned long *)v43 = CONCAT17(-(v35 == 10) | -(v35 == 0xd) | -(v35 == 0),CONCAT16(-(v34 == 10) | -(v34 == 0xd) | -(v34 == 0),v18));
        v43[8] = -(v36 == 10) | -(v36 == 0xd) | -(v36 == 0);
        v43[9] = -(v45 == 10) | -(v45 == 0xd) | -(v45 == 0);
        v43[10] = -(v46 == 10) | -(v46 == 0xd) | -(v46 == 0);
        v43[0xb] = -(v47 == 10) | -(v47 == 0xd) | -(v47 == 0);
        v43[0xc] = -(v48 == 10) | -(v48 == 0xd) | -(v48 == 0);
        v43[0xd] = -(v49 == 10) | -(v49 == 0xd) | -(v49 == 0);
        v43[0xe] = -(v50 == 10) | -(v50 == 0xd) | -(v50 == 0);
        v43[0xf] = -(v51 == 10) | -(v51 == 0xd) | -(v51 == 0);
        v1 = CONCAT11(v43[9],v43[8]);
        v37 = CONCAT11(v43[0xb],v43[10]);
        v25 = CONCAT11(v43[0xd],v43[0xc]);
        v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v43,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v43 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
        if (!v8)
          return v7;
label_106057874:
        v8 = (v8 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
        v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
        v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
        v8 = v8 >> 0x20 | v8 << 0x20;
label_106057878:
        v9 = &v11[(unsigned long)LZCOUNT(v8) >> 2];
        goto label_106057880;
      }
      v8 >>= 3;
      v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
      v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
      v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
      v9 = &v9[(unsigned long)LZCOUNT(v8 >> 0x20 | v8 << 0x20) >> 2];
      v11 = &v9[v6 - v10];
label_1060578f8:
      if (v3) goto label_10605788c;
label_106057788:
      if (a1 <= v11) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v11,a1,s_10993fe10);
        v11 = v12;
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v11,a1,s_10993fdf8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v7 = 2;
      v5 = v11;
      if (a0[(long)v11] != 0xd)
        return 2;
    }
    else {
      while (0xe <= *v9 || !(1 << (unsigned long)(*v9 & 0x1f) & 0x2401U)) {
        v9 = &v9[1];
        if (v9 == v14)
          return v7;
      }
label_106057880:
      v11 = &v9[v6 - v10];
      if (!v3) goto label_106057788;
label_10605788c:
      if (v11 != &v5[1])
        return 2;
      if (a1 <= v11) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v11,a1,s_10993fdf8);
      }
      if (a0[(long)v11] != 10)
        return 2;
      v7 = 1;
      v5 = v11;
    }
    v9 = &v9[1];
    v3 = (bool)(v3 ^ 1);
    if (v14 <= v9)
      return v7;
  }
label_1060574ac:
  if (&v14[-0x10] < v6) goto label_1060574e0;
  v16 = CONCAT11(-(v6[1] == 0xd) | -(v6[1] == 0),-(*v6 == 0xd) | -(*v6 == 0));
  v17 = CONCAT13(-(v6[3] == 0xd) | -(v6[3] == 0),CONCAT12(-(v6[2] == 0xd) | -(v6[2] == 0),v16));
  v18 = CONCAT15(-(v6[5] == 0xd) | -(v6[5] == 0),CONCAT14(-(v6[4] == 0xd) | -(v6[4] == 0),v17));
  *(unsigned long *)v27 = CONCAT17(-(v6[7] == 0xd) | -(v6[7] == 0),CONCAT16(-(v6[6] == 0xd) | -(v6[6] == 0),v18));
  v27[8] = -(v6[8] == 0xd) | -(v6[8] == 0);
  v27[9] = -(v6[9] == 0xd) | -(v6[9] == 0);
  v27[10] = -(v6[10] == 0xd) | -(v6[10] == 0);
  v27[0xb] = -(v6[0xb] == 0xd) | -(v6[0xb] == 0);
  v27[0xc] = -(v6[0xc] == 0xd) | -(v6[0xc] == 0);
  v27[0xd] = -(v6[0xd] == 0xd) | -(v6[0xd] == 0);
  v27[0xe] = -(v6[0xe] == 0xd) | -(v6[0xe] == 0);
  v27[0xf] = -(v6[0xf] == 0xd) | -(v6[0xf] == 0);
  v1 = CONCAT11(v27[9],v27[8]);
  v37 = CONCAT11(v27[0xb],v27[10]);
  v25 = CONCAT11(v27[0xd],v27[0xc]);
  v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v27,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v27 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
  if (v8) {
    v8 >>= 3;
    v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
    v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
    v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
    v8 = v8 >> 0x20 | v8 << 0x20;
    goto label_106057544;
  }
  v6 = &v6[0x10];
  goto label_1060574ac;
label_1060574e0:
  if (v14 <= v6)
    return 0;
  v6 = &a0[(long)&a1[-0x10]];
  v16 = CONCAT11(-(a0[(long)&a1[-0xf]] == 0xd) | -(a0[(long)&a1[-0xf]] == 0),-(*v6 == 0xd) | -(*v6 == 0));
  v17 = CONCAT13(-(a0[(long)&a1[-0xd]] == 0xd) | -(a0[(long)&a1[-0xd]] == 0),CONCAT12(-(a0[(long)&a1[-0xe]] == 0xd) | -(a0[(long)&a1[-0xe]] == 0),v16));
  v18 = CONCAT15(-(a0[(long)&a1[-0xb]] == 0xd) | -(a0[(long)&a1[-0xb]] == 0),CONCAT14(-(a0[(long)&a1[-0xc]] == 0xd) | -(a0[(long)&a1[-0xc]] == 0),v17));
  *(unsigned long *)v20 = CONCAT17(-(a0[(long)&a1[-9]] == 0xd) | -(a0[(long)&a1[-9]] == 0),CONCAT16(-(a0[(long)&a1[-10]] == 0xd) | -(a0[(long)&a1[-10]] == 0),v18));
  v20[8] = -(a0[(long)&a1[-8]] == 0xd) | -(a0[(long)&a1[-8]] == 0);
  v20[9] = -(a0[(long)&a1[-7]] == 0xd) | -(a0[(long)&a1[-7]] == 0);
  v20[10] = -(a0[(long)&a1[-6]] == 0xd) | -(a0[(long)&a1[-6]] == 0);
  v20[0xb] = -(a0[(long)&a1[-5]] == 0xd) | -(a0[(long)&a1[-5]] == 0);
  v20[0xc] = -(a0[(long)&a1[-4]] == 0xd) | -(a0[(long)&a1[-4]] == 0);
  v20[0xd] = -(a0[(long)&a1[-3]] == 0xd) | -(a0[(long)&a1[-3]] == 0);
  v20[0xe] = -(a0[(long)&a1[-2]] == 0xd) | -(a0[(long)&a1[-2]] == 0);
  v20[0xf] = -(a0[(long)&a1[-1]] == 0xd) | -(a0[(long)&a1[-1]] == 0);
  v1 = CONCAT11(v20[9],v20[8]);
  v37 = CONCAT11(v20[0xb],v20[10]);
  v25 = CONCAT11(v20[0xd],v20[0xc]);
  v8 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v20,0xe) >> 4),CONCAT16((char)(v25 >> 4),CONCAT15((char)(v37 >> 4),CONCAT14((char)(v1 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v20 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
  if (!v8)
    return 0;
label_106057538:
  v8 = (v8 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
  v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
  v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
  v8 = v8 >> 0x20 | v8 << 0x20;
label_106057544:
  v6 = &v6[(unsigned long)LZCOUNT(v8) >> 2];
  goto label_10605754c;
}

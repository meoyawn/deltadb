// Generated c pseudocode; not original source.
// Address: 0x106068c14; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb9file_tree21classify_line_endings(undefined16 a0,char a1[16],long *a2,unsigned char *a3,unsigned char *a4) // return-dupe
{
  unsigned char *v1; // x23
  unsigned short v2; // q0 | q1 | q2
  unsigned short v3; // q0 | q1 | q2
  bool v4; // tmp
  unsigned char *v5; // stack - 0x68 | x20 | x22
  int v6; // w9
  long v7; // stack - 0x78 | x1 | x8 | x9
  char v8; // tmpzr | zr
  long *v9; // stack - 0x80 | x0
  char *v10; // x2 | x8
  unsigned char *v11; // x2 | x20 | x21 | x22 | x3 | x8 | x9
  unsigned char *v12; // stack - 0x90 | x1 | x13 | x8
  unsigned char *v13; // x8
  unsigned char *v14; // x8
  unsigned char *v15; // x8
  int v16; // w9
  int v17; // w9
  unsigned char *v18; // stack - 0x98 | x1 | x10 | x22 | x24 | x28 | x8 | x9
  unsigned char *v19; // stack - 0x98 | x1 | x22 | x26 | x28 | x8 | x9
  unsigned char *v20; // x2 | x20 | x21 | x28 | x3 | x8 | x9
  unsigned char *v21; // x10 | x21 | x3 | x8
  long v22; // x11
  unsigned char *v23; // stack - 0x68 | x20 | x21 | x22 | x3 | x8
  unsigned long v24; // x10 | x11 | x21 | x8 | x9
  unsigned short v25; // h0 | h1 | q2
  unsigned int v26; // s0 | s1 | s2
  undefined6 v27; // d0 | d1 | d2
  char v28 [16]; // d0 | q0 | x1:x0
  char v29 [16]; // d0 | q0
  char v30 [16]; // d0 | q0
  char v31 [16]; // d0 | q0
  char v32 [16]; // d0 | q0
  char v33 [16]; // d0 | q0
  char v34 [16]; // d0 | q0
  char v35 [16]; // d0 | q0
  unsigned char v36; // q0
  unsigned char v37; // q0
  unsigned char v38; // q0
  unsigned char v39; // q0
  unsigned char v40; // q0
  unsigned char v41; // q0
  unsigned char v42; // q0
  unsigned char v43; // q0
  char v44 [16]; // b1 | d1 | h1 | q1 | s1
  char v45 [16]; // b1 | d1 | h1 | q1 | s1 | x10 | x11 | x9
  char v46 [16]; // d1 | q1
  char v47 [16]; // d1 | q1
  char v48 [16]; // d1 | q1
  unsigned char v49; // b0 | b2
  unsigned char v50; // b2
  unsigned char v51; // b2
  unsigned short v52; // h2 | q0 | q1
  char v53 [16]; // d2 | q2
  unsigned char v54; // h0 | h2
  unsigned char v55; // h2
  unsigned char v56; // h2
  unsigned char v57; // s0 | s2
  unsigned char v58; // s2
  unsigned char v59; // s2
  unsigned char v60; // s0 | s2
  unsigned char v61; // s2
  unsigned char v62; // s2
  unsigned char v63; // d0 | d2
  unsigned char v64; // d2
  unsigned char v65; // d2
  unsigned char v66; // d0 | d2
  unsigned char v67; // d2
  unsigned char v68; // d2
  unsigned char v69; // d0 | d2
  unsigned char v70; // d2
  unsigned char v71; // d2
  unsigned char v72; // d0 | d2
  unsigned char v73; // d2
  unsigned char v74; // d2
  unsigned char v75; // q2
  unsigned char v76; // q2
  unsigned char v77; // q2
  unsigned char v78; // q2
  unsigned char v79; // q2
  unsigned char v80; // q2
  unsigned char v81; // q2
  unsigned char v82; // q2
  unsigned char v83; // q2
  unsigned char v84; // q2
  unsigned char v85; // q2
  unsigned char v86; // q2
  unsigned char v87; // q2
  unsigned char v88; // q2
  unsigned char v89; // q2
  unsigned char v90; // q2
  char v91 [16]; // b3 | d3 | h3 | q3 | s3
  char v92 [16]; // b5 | d5 | h5 | q5 | s5
  unsigned char *v93; // stack - 0x88 | x2 | x9
  long *v94; // stack - 0x80 | x0
  long v95; // d0 | stack - 0x70 | x9
  unsigned char *v96; // stack - 0x68 | x20 | x22
  
  v7 = 0;
  v95 = 1;
  v96 = NULL;
  if (a4) {
    v1 = &a3[(long)a4];
    if (0x10 <= a4) { // branch-flip
      v45[0] = -(*a3 == 0);
      v45[1] = -(a3[1] == 0);
      v45[2] = -(a3[2] == 0);
      v45[3] = -(a3[3] == 0);
      v45[4] = -(a3[4] == 0);
      v45[5] = -(a3[5] == 0);
      v45[6] = -(a3[6] == 0);
      v45[7] = -(a3[7] == 0);
      v45[8] = -(a3[8] == 0);
      v45[9] = -(a3[9] == 0);
      v45[10] = -(a3[10] == 0);
      v45[0xb] = -(a3[0xb] == 0);
      v45[0xc] = -(a3[0xc] == 0);
      v45[0xd] = -(a3[0xd] == 0);
      v45[0xe] = -(a3[0xe] == 0);
      v45[0xf] = -(a3[0xf] == 0);
      v25 = CONCAT11(v45[1] | -(a3[1] == 0xd),v45[0] | -(*a3 == 0xd));
      v26 = CONCAT13(v45[3] | -(a3[3] == 0xd),CONCAT12(v45[2] | -(a3[2] == 0xd),v25));
      v27 = CONCAT15(v45[5] | -(a3[5] == 0xd),CONCAT14(v45[4] | -(a3[4] == 0xd),v26));
      *(unsigned long *)v28 = CONCAT17(v45[7] | -(a3[7] == 0xd),CONCAT16(v45[6] | -(a3[6] == 0xd),v27));
      v28[8] = v45[8] | -(a3[8] == 0xd);
      v28[9] = v45[9] | -(a3[9] == 0xd);
      v28[10] = v45[10] | -(a3[10] == 0xd);
      v28[0xb] = v45[0xb] | -(a3[0xb] == 0xd);
      v28[0xc] = v45[0xc] | -(a3[0xc] == 0xd);
      v28[0xd] = v45[0xd] | -(a3[0xd] == 0xd);
      v28[0xe] = v45[0xe] | -(a3[0xe] == 0xd);
      v28[0xf] = v45[0xf] | -(a3[0xf] == 0xd);
      v3 = CONCAT11(v28[9],v28[8]);
      v2 = CONCAT11(v28[0xb],v28[10]);
      v52 = CONCAT11(v28[0xd],v28[0xc]);
      v24 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v28,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v28 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888;
      if (v24) {
        v24 >>= 3;
        v24 = (v24 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 & 0xf0f0f0f0f0f0f0f) << 4;
        v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
        v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
        v12 = &a3[(unsigned long)LZCOUNT(v24 >> 0x20 | v24 << 0x20) >> 2];
        v11 = &v12[-(long)a3];
label_106068cb0:
        v8 = v11 == a4;
        if (a4 <= v11) goto label_1060693b0;
        while (v18 = &a3[(long)v11], v9 = a2, *v18 == 0xd) {
          if (a3 < v12) {
            if (0x10 <= v11) { // branch-flip
              v45[8] = 10;
              *(unsigned long *)v45 = 0xa0a0a0a0a0a0a0a;
              v45[9] = 10;
              v45[10] = 10;
              v45[0xb] = 10;
              v45[0xc] = 10;
              v45[0xd] = 10;
              v45[0xe] = 10;
              v45[0xf] = 10;
              v25 = CONCAT11(-(a3[1] == 10),-(*a3 == 10));
              v26 = CONCAT13(-(a3[3] == 10),CONCAT12(-(a3[2] == 10),v25));
              v27 = CONCAT15(-(a3[5] == 10),CONCAT14(-(a3[4] == 10),v26));
              *(unsigned long *)v30 = CONCAT17(-(a3[7] == 10),CONCAT16(-(a3[6] == 10),v27));
              v30[8] = -(a3[8] == 10);
              v30[9] = -(a3[9] == 10);
              v30[10] = -(a3[10] == 10);
              v30[0xb] = -(a3[0xb] == 10);
              v30[0xc] = -(a3[0xc] == 10);
              v30[0xd] = -(a3[0xd] == 10);
              v30[0xe] = -(a3[0xe] == 10);
              v30[0xf] = -(a3[0xf] == 10);
              v3 = CONCAT11(v30[9],v30[8]);
              v2 = CONCAT11(v30[0xb],v30[10]);
              v52 = CONCAT11(v30[0xd],v30[0xc]);
              if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v30,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v30 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888) break;
              v22 = 0x10 - ((unsigned long)a3 & 0xf);
              v19 = &a3[v22];
              if (((unsigned char *)0x40 <= v11) && (v22 <= (long)&v11[-0x40])) {
                do {
                  v44[0] = -((char)((-(v19[0x30] == 10) | -(v19[0x10] == 10) | -(*v19 == 10) | -(v19[0x20] == 10)) << 7) < '\0');
                  v44[1] = -((char)((-(v19[0x31] == 10) | -(v19[0x11] == 10) | -(v19[1] == 10) | -(v19[0x21] == 10)) << 7) < '\0');
                  v44[2] = -((char)((-(v19[0x32] == 10) | -(v19[0x12] == 10) | -(v19[2] == 10) | -(v19[0x22] == 10)) << 7) < '\0');
                  v44[3] = -((char)((-(v19[0x33] == 10) | -(v19[0x13] == 10) | -(v19[3] == 10) | -(v19[0x23] == 10)) << 7) < '\0');
                  v44[4] = -((char)((-(v19[0x34] == 10) | -(v19[0x14] == 10) | -(v19[4] == 10) | -(v19[0x24] == 10)) << 7) < '\0');
                  v44[5] = -((char)((-(v19[0x35] == 10) | -(v19[0x15] == 10) | -(v19[5] == 10) | -(v19[0x25] == 10)) << 7) < '\0');
                  v44[6] = -((char)((-(v19[0x36] == 10) | -(v19[0x16] == 10) | -(v19[6] == 10) | -(v19[0x26] == 10)) << 7) < '\0');
                  v44[7] = -((char)((-(v19[0x37] == 10) | -(v19[0x17] == 10) | -(v19[7] == 10) | -(v19[0x27] == 10)) << 7) < '\0');
                  v44[8] = -((char)((-(v19[0x38] == 10) | -(v19[0x18] == 10) | -(v19[8] == 10) | -(v19[0x28] == 10)) << 7) < '\0');
                  v44[9] = -((char)((-(v19[0x39] == 10) | -(v19[0x19] == 10) | -(v19[9] == 10) | -(v19[0x29] == 10)) << 7) < '\0');
                  v44[10] = -((char)((-(v19[0x3a] == 10) | -(v19[0x1a] == 10) | -(v19[10] == 10) | -(v19[0x2a] == 10)) << 7) < '\0');
                  v44[0xb] = -((char)((-(v19[0x3b] == 10) | -(v19[0x1b] == 10) | -(v19[0xb] == 10) | -(v19[0x2b] == 10)) << 7) < '\0');
                  v44[0xc] = -((char)((-(v19[0x3c] == 10) | -(v19[0x1c] == 10) | -(v19[0xc] == 10) | -(v19[0x2c] == 10)) << 7) < '\0');
                  v44[0xd] = -((char)((-(v19[0x3d] == 10) | -(v19[0x1d] == 10) | -(v19[0xd] == 10) | -(v19[0x2d] == 10)) << 7) < '\0');
                  v44[0xe] = -((char)((-(v19[0x3e] == 10) | -(v19[0x1e] == 10) | -(v19[0xe] == 10) | -(v19[0x2e] == 10)) << 7) < '\0');
                  v44[0xf] = -((char)((-(v19[0x3f] == 10) | -(v19[0x1f] == 10) | -(v19[0xf] == 10) | -(v19[0x2f] == 10)) << 7) < '\0');
                  *(unsigned __int128 *)v45 = NEON_umaxp(*(unsigned __int128 *)v44,*(unsigned __int128 *)v44,1);
                  if (SUB168(*(unsigned __int128 *)v45,0)) goto label_1060692fc;
                  v19 = &v19[0x40];
                } while (v19 <= &v18[-0x40]);
              }
              while (v19 <= &v18[-0x10]) {
                v20 = &v19[0x10];
                v25 = CONCAT11(-(v19[1] == 10),-(*v19 == 10));
                v26 = CONCAT13(-(v19[3] == 10),CONCAT12(-(v19[2] == 10),v25));
                v27 = CONCAT15(-(v19[5] == 10),CONCAT14(-(v19[4] == 10),v26));
                *(unsigned long *)v47 = CONCAT17(-(v19[7] == 10),CONCAT16(-(v19[6] == 10),v27));
                v47[8] = -(v19[8] == 10);
                v47[9] = -(v19[9] == 10);
                v47[10] = -(v19[10] == 10);
                v47[0xb] = -(v19[0xb] == 10);
                v47[0xc] = -(v19[0xc] == 10);
                v47[0xd] = -(v19[0xd] == 10);
                v47[0xe] = -(v19[0xe] == 10);
                v47[0xf] = -(v19[0xf] == 10);
                v3 = CONCAT11(v47[9],v47[8]);
                v2 = CONCAT11(v47[0xb],v47[10]);
                v52 = CONCAT11(v47[0xd],v47[0xc]);
                *(unsigned long *)v45 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v47,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v47 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4))))))));
                *(unsigned long *)&v45[8] = 0;
                v19 = v20;
                if (*(unsigned long *)v45 & 0x8888888888888888) goto label_1060692fc;
              }
              if (v19 < v12) {
                v45[8] = 10;
                *(unsigned long *)v45 = 0xa0a0a0a0a0a0a0a;
                v45[9] = 10;
                v45[10] = 10;
                v45[0xb] = 10;
                v45[0xc] = 10;
                v45[0xd] = 10;
                v45[0xe] = 10;
                v45[0xf] = 10;
                v25 = CONCAT11(-(v12[-0xf] == 10),-(v12[-0x10] == 10));
                v26 = CONCAT13(-(v12[-0xd] == 10),CONCAT12(-(v12[-0xe] == 10),v25));
                v27 = CONCAT15(-(v12[-0xb] == 10),CONCAT14(-(v12[-0xc] == 10),v26));
                *(unsigned long *)v31 = CONCAT17(-(v12[-9] == 10),CONCAT16(-(v12[-10] == 10),v27));
                v31[8] = -(v12[-8] == 10);
                v31[9] = -(v12[-7] == 10);
                v31[10] = -(v12[-6] == 10);
                v31[0xb] = -(v12[-5] == 10);
                v31[0xc] = -(v12[-4] == 10);
                v31[0xd] = -(v12[-3] == 10);
                v31[0xe] = -(v12[-2] == 10);
                v31[0xf] = -(v12[-1] == 10);
                v3 = CONCAT11(v31[9],v31[8]);
                v2 = CONCAT11(v31[0xb],v31[10]);
                v52 = CONCAT11(v31[0xd],v31[0xc]);
                if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v31,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v31 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888) break;
              }
            }
            else {
              v24 = (unsigned long)v11 & 3;
              v18 = a3;
              if (v24) {
                v19 = a3;
                do {
                  v18 = &v19[1];
                  if (*v19 == 10) goto label_1060692fc;
                  v24 -= 1;
                  v19 = v18;
                } while (v24);
              }
              if ((unsigned char *)0x3 <= &v11[-1]) {
                do {
                  if ((((*v18 == 10) || (v18[1] == 10)) || (v18[2] == 10)) || (v18[3] == 10)) goto label_1060692fc;
                  v18 = &v18[4];
                } while (v18 != v12);
              }
            }
          }
          v12 = &v11[1];
          if (a4 <= v12) break;
          v23 = NULL;
          v19 = &a3[(long)v12];
          v4 = 1;
          v18 = &a3[(long)v12];
          v20 = NULL;
          v6 = 2;
          do {
            while( true ) {
              v16 = v6;
              v10 = (char *)a4;
              if ((unsigned long)(v1 - v18) <= 0xf) break;
              v49 = *v18;
              v54 = v18[1];
              v57 = v18[2];
              v60 = v18[3];
              v63 = v18[4];
              v66 = v18[5];
              v69 = v18[6];
              v72 = v18[7];
              v36 = v18[8];
              v37 = v18[9];
              v38 = v18[10];
              v39 = v18[0xb];
              v40 = v18[0xc];
              v41 = v18[0xd];
              v42 = v18[0xe];
              v43 = v18[0xf];
              v45[0] = -(v49 == 0) | -(v49 == 0xd);
              v45[1] = -(v54 == 0) | -(v54 == 0xd);
              v45[2] = -(v57 == 0) | -(v57 == 0xd);
              v45[3] = -(v60 == 0) | -(v60 == 0xd);
              v45[4] = -(v63 == 0) | -(v63 == 0xd);
              v45[5] = -(v66 == 0) | -(v66 == 0xd);
              v45[6] = -(v69 == 0) | -(v69 == 0xd);
              v45[7] = -(v72 == 0) | -(v72 == 0xd);
              v45[8] = -(v36 == 0) | -(v36 == 0xd);
              v45[9] = -(v37 == 0) | -(v37 == 0xd);
              v45[10] = -(v38 == 0) | -(v38 == 0xd);
              v45[0xb] = -(v39 == 0) | -(v39 == 0xd);
              v45[0xc] = -(v40 == 0) | -(v40 == 0xd);
              v45[0xd] = -(v41 == 0) | -(v41 == 0xd);
              v45[0xe] = -(v42 == 0) | -(v42 == 0xd);
              v45[0xf] = -(v43 == 0) | -(v43 == 0xd);
              v25 = CONCAT11(-(v54 == 10) | v45[1],-(v49 == 10) | v45[0]);
              v26 = CONCAT13(-(v60 == 10) | v45[3],CONCAT12(-(v57 == 10) | v45[2],v25));
              v27 = CONCAT15(-(v66 == 10) | v45[5],CONCAT14(-(v63 == 10) | v45[4],v26));
              *(unsigned long *)v32 = CONCAT17(-(v72 == 10) | v45[7],CONCAT16(-(v69 == 10) | v45[6],v27));
              v32[8] = -(v36 == 10) | v45[8];
              v32[9] = -(v37 == 10) | v45[9];
              v32[10] = -(v38 == 10) | v45[10];
              v32[0xb] = -(v39 == 10) | v45[0xb];
              v32[0xc] = -(v40 == 10) | v45[0xc];
              v32[0xd] = -(v41 == 10) | v45[0xd];
              v32[0xe] = -(v42 == 10) | v45[0xe];
              v32[0xf] = -(v43 == 10) | v45[0xf];
              v3 = CONCAT11(v32[9],v32[8]);
              v2 = CONCAT11(v32[0xb],v32[10]);
              v52 = CONCAT11(v32[0xd],v32[0xc]);
              v24 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v32,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v32 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888;
              if (!v24) {
                v21 = (unsigned char *)(((unsigned long)v18 & 0xfffffffffffffff0) + 0x10);
                if (0x20 <= (unsigned long)(v1 - v18)) {
                  for (; v21 <= &v1[-0x20]; v21 = &v21[0x20]) {
                    v49 = *v21;
                    v54 = v21[1];
                    v57 = v21[2];
                    v60 = v21[3];
                    v63 = v21[4];
                    v66 = v21[5];
                    v69 = v21[6];
                    v72 = v21[7];
                    v36 = v21[8];
                    v37 = v21[9];
                    v38 = v21[10];
                    v39 = v21[0xb];
                    v40 = v21[0xc];
                    v41 = v21[0xd];
                    v42 = v21[0xe];
                    v43 = v21[0xf];
                    v50 = v21[0x10];
                    v55 = v21[0x11];
                    v58 = v21[0x12];
                    v61 = v21[0x13];
                    v64 = v21[0x14];
                    v67 = v21[0x15];
                    v70 = v21[0x16];
                    v73 = v21[0x17];
                    v75 = v21[0x18];
                    v77 = v21[0x19];
                    v79 = v21[0x1a];
                    v81 = v21[0x1b];
                    v83 = v21[0x1c];
                    v85 = v21[0x1d];
                    v87 = v21[0x1e];
                    v89 = v21[0x1f];
                    v45[0] = -(v49 == 0);
                    v45[1] = -(v54 == 0);
                    v45[2] = -(v57 == 0);
                    v45[3] = -(v60 == 0);
                    v45[4] = -(v63 == 0);
                    v45[5] = -(v66 == 0);
                    v45[6] = -(v69 == 0);
                    v45[7] = -(v72 == 0);
                    v45[8] = -(v36 == 0);
                    v45[9] = -(v37 == 0);
                    v45[10] = -(v38 == 0);
                    v45[0xb] = -(v39 == 0);
                    v45[0xc] = -(v40 == 0);
                    v45[0xd] = -(v41 == 0);
                    v45[0xe] = -(v42 == 0);
                    v45[0xf] = -(v43 == 0);
                    v51 = -(v50 == 0) | -(v50 == 0xd);
                    v56 = -(v55 == 0) | -(v55 == 0xd);
                    v59 = -(v58 == 0) | -(v58 == 0xd);
                    v62 = -(v61 == 0) | -(v61 == 0xd);
                    v65 = -(v64 == 0) | -(v64 == 0xd);
                    v68 = -(v67 == 0) | -(v67 == 0xd);
                    v71 = -(v70 == 0) | -(v70 == 0xd);
                    v74 = -(v73 == 0) | -(v73 == 0xd);
                    v76 = -(v75 == 0) | -(v75 == 0xd);
                    v78 = -(v77 == 0) | -(v77 == 0xd);
                    v80 = -(v79 == 0) | -(v79 == 0xd);
                    v82 = -(v81 == 0) | -(v81 == 0xd);
                    v84 = -(v83 == 0) | -(v83 == 0xd);
                    v86 = -(v85 == 0) | -(v85 == 0xd);
                    v88 = -(v87 == 0) | -(v87 == 0xd);
                    v90 = -(v89 == 0) | -(v89 == 0xd);
                    v92[0] = v45[0] | -(v49 == 10) | -(v49 == 0xd) | -(v50 == 10) | v51;
                    v92[1] = v45[1] | -(v54 == 10) | -(v54 == 0xd) | -(v55 == 10) | v56;
                    v92[2] = v45[2] | -(v57 == 10) | -(v57 == 0xd) | -(v58 == 10) | v59;
                    v92[3] = v45[3] | -(v60 == 10) | -(v60 == 0xd) | -(v61 == 10) | v62;
                    v92[4] = v45[4] | -(v63 == 10) | -(v63 == 0xd) | -(v64 == 10) | v65;
                    v92[5] = v45[5] | -(v66 == 10) | -(v66 == 0xd) | -(v67 == 10) | v68;
                    v92[6] = v45[6] | -(v69 == 10) | -(v69 == 0xd) | -(v70 == 10) | v71;
                    v92[7] = v45[7] | -(v72 == 10) | -(v72 == 0xd) | -(v73 == 10) | v74;
                    v92[8] = v45[8] | -(v36 == 10) | -(v36 == 0xd) | -(v75 == 10) | v76;
                    v92[9] = v45[9] | -(v37 == 10) | -(v37 == 0xd) | -(v77 == 10) | v78;
                    v92[10] = v45[10] | -(v38 == 10) | -(v38 == 0xd) | -(v79 == 10) | v80;
                    v92[0xb] = v45[0xb] | -(v39 == 10) | -(v39 == 0xd) | -(v81 == 10) | v82;
                    v92[0xc] = v45[0xc] | -(v40 == 10) | -(v40 == 0xd) | -(v83 == 10) | v84;
                    v92[0xd] = v45[0xd] | -(v41 == 10) | -(v41 == 0xd) | -(v85 == 10) | v86;
                    v92[0xe] = v45[0xe] | -(v42 == 10) | -(v42 == 0xd) | -(v87 == 10) | v88;
                    v92[0xf] = v45[0xf] | -(v43 == 10) | -(v43 == 0xd) | -(v89 == 10) | v90;
                    if (SUB168(NEON_umaxp(*(unsigned __int128 *)v92,*(unsigned __int128 *)v92,1),0)) {
                      v25 = CONCAT11(v45[1] | -(v54 == 0xd) | -(v54 == 10),v45[0] | -(v49 == 0xd) | -(v49 == 10));
                      v26 = CONCAT13(v45[3] | -(v60 == 0xd) | -(v60 == 10),CONCAT12(v45[2] | -(v57 == 0xd) | -(v57 == 10),v25));
                      v27 = CONCAT15(v45[5] | -(v66 == 0xd) | -(v66 == 10),CONCAT14(v45[4] | -(v63 == 0xd) | -(v63 == 10),v26));
                      *(unsigned long *)v48 = CONCAT17(v45[7] | -(v72 == 0xd) | -(v72 == 10),CONCAT16(v45[6] | -(v69 == 0xd) | -(v69 == 10),v27));
                      v48[8] = v45[8] | -(v36 == 0xd) | -(v36 == 10);
                      v48[9] = v45[9] | -(v37 == 0xd) | -(v37 == 10);
                      v48[10] = v45[10] | -(v38 == 0xd) | -(v38 == 10);
                      v48[0xb] = v45[0xb] | -(v39 == 0xd) | -(v39 == 10);
                      v48[0xc] = v45[0xc] | -(v40 == 0xd) | -(v40 == 10);
                      v48[0xd] = v45[0xd] | -(v41 == 0xd) | -(v41 == 10);
                      v48[0xe] = v45[0xe] | -(v42 == 0xd) | -(v42 == 10);
                      v48[0xf] = v45[0xf] | -(v43 == 0xd) | -(v43 == 10);
                      v3 = CONCAT11(v48[9],v48[8]);
                      v2 = CONCAT11(v48[0xb],v48[10]);
                      v52 = CONCAT11(v48[0xd],v48[0xc]);
                      *(unsigned long *)v45 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v48,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v48 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4))))))));
                      *(unsigned long *)&v45[8] = 0;
                      if (!(*(unsigned long *)v45 & 0x8888888888888888)) {
                        v25 = CONCAT11(v56 | -(v55 == 10),v51 | -(v50 == 10));
                        v26 = CONCAT13(v62 | -(v61 == 10),CONCAT12(v59 | -(v58 == 10),v25));
                        v27 = CONCAT15(v68 | -(v67 == 10),CONCAT14(v65 | -(v64 == 10),v26));
                        *(unsigned long *)v35 = CONCAT17(v74 | -(v73 == 10),CONCAT16(v71 | -(v70 == 10),v27));
                        v35[8] = v76 | -(v75 == 10);
                        v35[9] = v78 | -(v77 == 10);
                        v35[10] = v80 | -(v79 == 10);
                        v35[0xb] = v82 | -(v81 == 10);
                        v35[0xc] = v84 | -(v83 == 10);
                        v35[0xd] = v86 | -(v85 == 10);
                        v35[0xe] = v88 | -(v87 == 10);
                        v35[0xf] = v90 | -(v89 == 10);
                        v3 = CONCAT11(v35[9],v35[8]);
                        v2 = CONCAT11(v35[0xb],v35[10]);
                        v52 = CONCAT11(v35[0xd],v35[0xc]);
                        v24 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v35,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v35 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888) >> 3;
                        v24 = (v24 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 & 0xf0f0f0f0f0f0f0f) << 4;
                        v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
                        v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
                        v18 = &v21[((unsigned long)LZCOUNT(v24 >> 0x20 | v24 << 0x20) >> 2) + 0x10];
                        v21 = &v18[v12 - v19];
                        goto label_106069204;
                      }
                      v24 = (*(unsigned long *)v45 & 0x8888888888888888) >> 3;
                      v24 = (v24 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 & 0xf0f0f0f0f0f0f0f) << 4;
                      v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
                      v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
                      v24 = v24 >> 0x20 | v24 << 0x20;
                      goto label_1060690e4;
                    }
                  }
                }
                for (; v21 <= &v1[-0x10]; v21 = &v21[0x10]) {
                  v49 = *v21;
                  v54 = v21[1];
                  v57 = v21[2];
                  v60 = v21[3];
                  v63 = v21[4];
                  v66 = v21[5];
                  v69 = v21[6];
                  v72 = v21[7];
                  v36 = v21[8];
                  v37 = v21[9];
                  v38 = v21[10];
                  v39 = v21[0xb];
                  v40 = v21[0xc];
                  v41 = v21[0xd];
                  v42 = v21[0xe];
                  v43 = v21[0xf];
                  v45[0] = -(v49 == 0xd) | -(v49 == 0);
                  v45[1] = -(v54 == 0xd) | -(v54 == 0);
                  v45[2] = -(v57 == 0xd) | -(v57 == 0);
                  v45[3] = -(v60 == 0xd) | -(v60 == 0);
                  v45[4] = -(v63 == 0xd) | -(v63 == 0);
                  v45[5] = -(v66 == 0xd) | -(v66 == 0);
                  v45[6] = -(v69 == 0xd) | -(v69 == 0);
                  v45[7] = -(v72 == 0xd) | -(v72 == 0);
                  v45[8] = -(v36 == 0xd) | -(v36 == 0);
                  v45[9] = -(v37 == 0xd) | -(v37 == 0);
                  v45[10] = -(v38 == 0xd) | -(v38 == 0);
                  v45[0xb] = -(v39 == 0xd) | -(v39 == 0);
                  v45[0xc] = -(v40 == 0xd) | -(v40 == 0);
                  v45[0xd] = -(v41 == 0xd) | -(v41 == 0);
                  v45[0xe] = -(v42 == 0xd) | -(v42 == 0);
                  v45[0xf] = -(v43 == 0xd) | -(v43 == 0);
                  v25 = CONCAT11(-(v54 == 10) | v45[1],-(v49 == 10) | v45[0]);
                  v26 = CONCAT13(-(v60 == 10) | v45[3],CONCAT12(-(v57 == 10) | v45[2],v25));
                  v27 = CONCAT15(-(v66 == 10) | v45[5],CONCAT14(-(v63 == 10) | v45[4],v26));
                  *(unsigned long *)v33 = CONCAT17(-(v72 == 10) | v45[7],CONCAT16(-(v69 == 10) | v45[6],v27));
                  v33[8] = -(v36 == 10) | v45[8];
                  v33[9] = -(v37 == 10) | v45[9];
                  v33[10] = -(v38 == 10) | v45[10];
                  v33[0xb] = -(v39 == 10) | v45[0xb];
                  v33[0xc] = -(v40 == 10) | v45[0xc];
                  v33[0xd] = -(v41 == 10) | v45[0xd];
                  v33[0xe] = -(v42 == 10) | v45[0xe];
                  v33[0xf] = -(v43 == 10) | v45[0xf];
                  v3 = CONCAT11(v33[9],v33[8]);
                  v2 = CONCAT11(v33[0xb],v33[10]);
                  v52 = CONCAT11(v33[0xd],v33[0xc]);
                  v24 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v33,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v33 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888;
                  if (v24) goto label_1060690e0;
                }
                if (v21 < v1) {
                  v21 = &a3[(long)&a4[-0x10]];
                  v49 = *v21;
                  v54 = a3[(long)&a4[-0xf]];
                  v57 = a3[(long)&a4[-0xe]];
                  v60 = a3[(long)&a4[-0xd]];
                  v63 = a3[(long)&a4[-0xc]];
                  v66 = a3[(long)&a4[-0xb]];
                  v69 = a3[(long)&a4[-10]];
                  v72 = a3[(long)&a4[-9]];
                  v36 = a3[(long)&a4[-8]];
                  v37 = a3[(long)&a4[-7]];
                  v38 = a3[(long)&a4[-6]];
                  v39 = a3[(long)&a4[-5]];
                  v40 = a3[(long)&a4[-4]];
                  v41 = a3[(long)&a4[-3]];
                  v42 = a3[(long)&a4[-2]];
                  v43 = a3[(long)&a4[-1]];
                  v45[0] = -(v49 == 0xd) | -(v49 == 0);
                  v45[1] = -(v54 == 0xd) | -(v54 == 0);
                  v45[2] = -(v57 == 0xd) | -(v57 == 0);
                  v45[3] = -(v60 == 0xd) | -(v60 == 0);
                  v45[4] = -(v63 == 0xd) | -(v63 == 0);
                  v45[5] = -(v66 == 0xd) | -(v66 == 0);
                  v45[6] = -(v69 == 0xd) | -(v69 == 0);
                  v45[7] = -(v72 == 0xd) | -(v72 == 0);
                  v45[8] = -(v36 == 0xd) | -(v36 == 0);
                  v45[9] = -(v37 == 0xd) | -(v37 == 0);
                  v45[10] = -(v38 == 0xd) | -(v38 == 0);
                  v45[0xb] = -(v39 == 0xd) | -(v39 == 0);
                  v45[0xc] = -(v40 == 0xd) | -(v40 == 0);
                  v45[0xd] = -(v41 == 0xd) | -(v41 == 0);
                  v45[0xe] = -(v42 == 0xd) | -(v42 == 0);
                  v45[0xf] = -(v43 == 0xd) | -(v43 == 0);
                  v25 = CONCAT11(-(v54 == 10) | v45[1],-(v49 == 10) | v45[0]);
                  v26 = CONCAT13(-(v60 == 10) | v45[3],CONCAT12(-(v57 == 10) | v45[2],v25));
                  v27 = CONCAT15(-(v66 == 10) | v45[5],CONCAT14(-(v63 == 10) | v45[4],v26));
                  *(unsigned long *)v34 = CONCAT17(-(v72 == 10) | v45[7],CONCAT16(-(v69 == 10) | v45[6],v27));
                  v34[8] = -(v36 == 10) | v45[8];
                  v34[9] = -(v37 == 10) | v45[9];
                  v34[10] = -(v38 == 10) | v45[10];
                  v34[0xb] = -(v39 == 10) | v45[0xb];
                  v34[0xc] = -(v40 == 10) | v45[0xc];
                  v34[0xd] = -(v41 == 10) | v45[0xd];
                  v34[0xe] = -(v42 == 10) | v45[0xe];
                  v34[0xf] = -(v43 == 10) | v45[0xf];
                  v3 = CONCAT11(v34[9],v34[8]);
                  v2 = CONCAT11(v34[0xb],v34[10]);
                  v52 = CONCAT11(v34[0xd],v34[0xc]);
                  v24 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v34,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v34 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888;
                  if (v24) {
label_1060690e0:
                    v24 = (v24 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
                    v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
                    v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
                    v24 = v24 >> 0x20 | v24 << 0x20;
label_1060690e4:
                    v18 = &v21[(unsigned long)LZCOUNT(v24) >> 2];
                    goto label_1060690ec;
                  }
                }
                goto label_1060692f4;
              }
              v24 >>= 3;
              v24 = (v24 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 & 0xf0f0f0f0f0f0f0f) << 4;
              v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
              v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
              v18 = &v18[(unsigned long)LZCOUNT(v24 >> 0x20 | v24 << 0x20) >> 2];
              v21 = &v18[v12 - v19];
label_106069204:
              if (v4) goto label_1060690f8;
label_106069208:
              v11 = v21;
              if (a4 <= v11) {
                v10 = s_10993fe10;
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v11,a4,s_10993fe10);
                v21 = v11;
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v21,v10,s_10993fdf8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              if (a3[(long)v11] != 0xd) goto label_1060692fc;
              v16 = 2;
              v18 = &v18[1];
              v4 = (bool)(v4 ^ 1);
              v6 = 2;
              if (v1 <= v18) goto label_1060692f4;
            }
            while (0xe <= *v18 || !(1 << (unsigned long)(*v18 & 0x1f) & 0x2401U)) {
              v18 = &v18[1];
              if (v18 == v1) goto label_1060692f4;
            }
label_1060690ec:
            v21 = &v18[v12 - v19];
            if (!v4) goto label_106069208;
label_1060690f8:
            if (v21 != &v11[1]) goto label_1060692fc;
            if (a4 <= v21) {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v21,v10,s_10993fdf8);
            }
            if (a3[(long)v21] != 10) goto label_1060692fc;
            if ((!v20) && ((unsigned char *)(v7 - (long)v23) < a4)) {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v7,v23,a4,1,1);
              v23 = v11;
            }
            if (((a4 < v11) || (v23 = &v11[-(long)v20], v11 < v20)) || ((v20 != a4 && (((v20 && ((char)a3[(long)v20] <= '\xbf')) || ((v11 != a4 && ((char)a3[(long)v11] <= '\xbf')))))))) {
              *(unsigned __int128 *)v28 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a3,a4,v20,v11,s_109942490);
              a3 = SUB168(*(unsigned __int128 *)v28,8);
              v9 = SUB168(*(unsigned __int128 *)v28,0);
              v10 = (char *)v20;
              v20 = v13;
              v16 = v17;
              break;
            }
            v5 = v96;
            if ((unsigned char *)(v7 - (long)v96) < v23) {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v7,v96,v23,1,1);
              v5 = v96;
            }
            if (v11 != v20) {
              v96 = v5;
              memcpy(&v5[v95],&a3[(long)v20],(unsigned long)v23);
            }
            v23 = &v5[(long)v23];
            v16 = 1;
            v18 = &v18[1];
            v4 = (bool)(v4 ^ 1);
            v11 = v21;
            v20 = v21;
            v6 = 1;
            v96 = v23;
          } while (v18 < v1);
label_1060692f4:
          if (v16 == 2) break;
          v93 = a4;
          v94 = a2;
          if (!v20) {
label_1060693cc:
            v24 = (long)v10 - (long)v20;
            if ((unsigned long)(v7 - (long)v23) < v24) {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v7,v23,v93 - v20,1,1);
              v9 = v94;
              v23 = v96;
              v10 = (char *)v93;
            }
            a2 = v9;
            if ((unsigned char *)v10 != v20) {
              memcpy(&v23[v95],&a3[(long)v20],v24);
              a2 = v94;
            }
            a2[1] = v95;
            a2[2] = (long)&v23[v24];
            goto label_106068d88;
          }
          v8 = (unsigned char *)v10 == v20;
          if (v10 <= v20) goto label_1060693c8;
          if ('\xbf' < (char)a3[(long)v20]) goto label_1060693cc;
          while( true ) {
            a4 = v20;
            *(unsigned __int128 *)v28 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a3,v10,a4,v10,s_109942730);
            a3 = SUB168(*(unsigned __int128 *)v28,8);
            a2 = SUB168(*(unsigned __int128 *)v28,0);
            v12 = v14;
label_106069388:
            v24 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v45,0xe) >> 4),CONCAT16((char)(SUB162(*(unsigned __int128 *)v45,0xc) >> 4),CONCAT15((char)(SUB162(*(unsigned __int128 *)v45,10) >> 4),CONCAT14((char)(SUB162(*(unsigned __int128 *)v45,8) >> 4),CONCAT13((char)(SUB162(*(unsigned __int128 *)v45,6) >> 4),CONCAT12((char)(SUB162(*(unsigned __int128 *)v45,4) >> 4),CONCAT11((char)(SUB162(*(unsigned __int128 *)v45,2) >> 4),(char)(SUB162(*(unsigned __int128 *)v45,0) >> 4)))))))) & 0x8888888888888888) >> 3;
            v24 = (v24 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 & 0xf0f0f0f0f0f0f0f) << 4;
            v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
            v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
            v12 = &v12[((unsigned long)LZCOUNT(v24 >> 0x20 | v24 << 0x20) >> 2) + 0x10];
            v11 = &v12[-(long)a3];
            v8 = v11 == a4;
            if (v11 < a4) break;
label_1060693b0:
            v10 = s_10993fde0;
            *(unsigned __int128 *)v28 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v11,a4);
            a3 = SUB168(*(unsigned __int128 *)v28,8);
            v9 = SUB168(*(unsigned __int128 *)v28,0);
            v20 = v15;
label_1060693c8:
            if ((bool)v8) goto label_1060693cc;
          }
        }
label_1060692fc:
        *v9 = -2;
        if (v7) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v7,1); // tail-call
          return;
        }
        return;
      }
      v11 = (unsigned char *)(0x10 - ((unsigned long)a3 & 0xf));
      v12 = &a3[(long)v11];
      if (((unsigned char *)0x20 <= a4) && (v11 <= &a4[-0x20])) {
        do {
          v49 = -(*v12 == 0xd) | -(*v12 == 0);
          v54 = -(v12[1] == 0xd) | -(v12[1] == 0);
          v52 = CONCAT11(v54,v49);
          v57 = -(v12[2] == 0xd) | -(v12[2] == 0);
          v60 = -(v12[3] == 0xd) | -(v12[3] == 0);
          v26 = CONCAT13(v60,CONCAT12(v57,v52));
          v63 = -(v12[4] == 0xd) | -(v12[4] == 0);
          v66 = -(v12[5] == 0xd) | -(v12[5] == 0);
          v27 = CONCAT15(v66,CONCAT14(v63,v26));
          v69 = -(v12[6] == 0xd) | -(v12[6] == 0);
          v72 = -(v12[7] == 0xd) | -(v12[7] == 0);
          *(unsigned long *)v53 = CONCAT17(v72,CONCAT16(v69,v27));
          v53[8] = -(v12[8] == 0xd) | -(v12[8] == 0);
          v53[9] = -(v12[9] == 0xd) | -(v12[9] == 0);
          v53[10] = -(v12[10] == 0xd) | -(v12[10] == 0);
          v53[0xb] = -(v12[0xb] == 0xd) | -(v12[0xb] == 0);
          v53[0xc] = -(v12[0xc] == 0xd) | -(v12[0xc] == 0);
          v53[0xd] = -(v12[0xd] == 0xd) | -(v12[0xd] == 0);
          v53[0xe] = -(v12[0xe] == 0xd) | -(v12[0xe] == 0);
          v53[0xf] = -(v12[0xf] == 0xd) | -(v12[0xf] == 0);
          v45[0] = -(v12[0x10] == 0xd) | -(v12[0x10] == 0);
          v45[1] = -(v12[0x11] == 0xd) | -(v12[0x11] == 0);
          v45[2] = -(v12[0x12] == 0xd) | -(v12[0x12] == 0);
          v45[3] = -(v12[0x13] == 0xd) | -(v12[0x13] == 0);
          v45[4] = -(v12[0x14] == 0xd) | -(v12[0x14] == 0);
          v45[5] = -(v12[0x15] == 0xd) | -(v12[0x15] == 0);
          v45[6] = -(v12[0x16] == 0xd) | -(v12[0x16] == 0);
          v45[7] = -(v12[0x17] == 0xd) | -(v12[0x17] == 0);
          v45[8] = -(v12[0x18] == 0xd) | -(v12[0x18] == 0);
          v45[9] = -(v12[0x19] == 0xd) | -(v12[0x19] == 0);
          v45[10] = -(v12[0x1a] == 0xd) | -(v12[0x1a] == 0);
          v45[0xb] = -(v12[0x1b] == 0xd) | -(v12[0x1b] == 0);
          v45[0xc] = -(v12[0x1c] == 0xd) | -(v12[0x1c] == 0);
          v45[0xd] = -(v12[0x1d] == 0xd) | -(v12[0x1d] == 0);
          v45[0xe] = -(v12[0x1e] == 0xd) | -(v12[0x1e] == 0);
          v45[0xf] = -(v12[0x1f] == 0xd) | -(v12[0x1f] == 0);
          v91[0] = v45[0] | v49;
          v91[1] = v45[1] | v54;
          v91[2] = v45[2] | v57;
          v91[3] = v45[3] | v60;
          v91[4] = v45[4] | v63;
          v91[5] = v45[5] | v66;
          v91[6] = v45[6] | v69;
          v91[7] = v45[7] | v72;
          v91[8] = v45[8] | v53[8];
          v91[9] = v45[9] | v53[9];
          v91[10] = v45[10] | v53[10];
          v91[0xb] = v45[0xb] | v53[0xb];
          v91[0xc] = v45[0xc] | v53[0xc];
          v91[0xd] = v45[0xd] | v53[0xd];
          v91[0xe] = v45[0xe] | v53[0xe];
          v91[0xf] = v45[0xf] | v53[0xf];
          if (SUB168(NEON_umaxp(*(unsigned __int128 *)v91,*(unsigned __int128 *)v91,1),0)) {
            v25 = CONCAT11(v53[9],v53[8]);
            v3 = CONCAT11(v53[0xb],v53[10]);
            v2 = CONCAT11(v53[0xd],v53[0xc]);
            v24 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v53,0xe) >> 4),CONCAT16((char)(v2 >> 4),CONCAT15((char)(v3 >> 4),CONCAT14((char)(v25 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v53 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v52 >> 4)))))))) & 0x8888888888888888;
            if (!v24) goto label_106069388;
            goto label_106068da0;
          }
          v12 = &v12[0x20];
        } while (v12 <= &v1[-0x20]);
      }
      for (; v12 <= &v1[-0x10]; v12 = &v12[0x10]) {
        v25 = CONCAT11(-(v12[1] == 0xd) | -(v12[1] == 0),-(*v12 == 0xd) | -(*v12 == 0));
        v26 = CONCAT13(-(v12[3] == 0xd) | -(v12[3] == 0),CONCAT12(-(v12[2] == 0xd) | -(v12[2] == 0),v25));
        v27 = CONCAT15(-(v12[5] == 0xd) | -(v12[5] == 0),CONCAT14(-(v12[4] == 0xd) | -(v12[4] == 0),v26));
        *(unsigned long *)v46 = CONCAT17(-(v12[7] == 0xd) | -(v12[7] == 0),CONCAT16(-(v12[6] == 0xd) | -(v12[6] == 0),v27));
        v46[8] = -(v12[8] == 0xd) | -(v12[8] == 0);
        v46[9] = -(v12[9] == 0xd) | -(v12[9] == 0);
        v46[10] = -(v12[10] == 0xd) | -(v12[10] == 0);
        v46[0xb] = -(v12[0xb] == 0xd) | -(v12[0xb] == 0);
        v46[0xc] = -(v12[0xc] == 0xd) | -(v12[0xc] == 0);
        v46[0xd] = -(v12[0xd] == 0xd) | -(v12[0xd] == 0);
        v46[0xe] = -(v12[0xe] == 0xd) | -(v12[0xe] == 0);
        v46[0xf] = -(v12[0xf] == 0xd) | -(v12[0xf] == 0);
        v3 = CONCAT11(v46[9],v46[8]);
        v2 = CONCAT11(v46[0xb],v46[10]);
        v52 = CONCAT11(v46[0xd],v46[0xc]);
        *(unsigned long *)v45 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v46,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v46 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4))))))));
        *(unsigned long *)&v45[8] = 0;
        if (*(unsigned long *)v45 & 0x8888888888888888) {
          v24 = (*(unsigned long *)v45 & 0x8888888888888888) >> 3;
          v24 = (v24 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 & 0xf0f0f0f0f0f0f0f) << 4;
          v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
          v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
          v24 = v24 >> 0x20 | v24 << 0x20;
          goto label_106068dac;
        }
      }
      if (v12 < v1) {
        v12 = &a3[(long)&a4[-0x10]];
        v45[0] = -(*v12 == 0);
        v45[1] = -(a3[(long)&a4[-0xf]] == 0);
        v45[2] = -(a3[(long)&a4[-0xe]] == 0);
        v45[3] = -(a3[(long)&a4[-0xd]] == 0);
        v45[4] = -(a3[(long)&a4[-0xc]] == 0);
        v45[5] = -(a3[(long)&a4[-0xb]] == 0);
        v45[6] = -(a3[(long)&a4[-10]] == 0);
        v45[7] = -(a3[(long)&a4[-9]] == 0);
        v45[8] = -(a3[(long)&a4[-8]] == 0);
        v45[9] = -(a3[(long)&a4[-7]] == 0);
        v45[10] = -(a3[(long)&a4[-6]] == 0);
        v45[0xb] = -(a3[(long)&a4[-5]] == 0);
        v45[0xc] = -(a3[(long)&a4[-4]] == 0);
        v45[0xd] = -(a3[(long)&a4[-3]] == 0);
        v45[0xe] = -(a3[(long)&a4[-2]] == 0);
        v45[0xf] = -(a3[(long)&a4[-1]] == 0);
        v25 = CONCAT11(-(a3[(long)&a4[-0xf]] == 0xd) | v45[1],-(*v12 == 0xd) | v45[0]);
        v26 = CONCAT13(-(a3[(long)&a4[-0xd]] == 0xd) | v45[3],CONCAT12(-(a3[(long)&a4[-0xe]] == 0xd) | v45[2],v25));
        v27 = CONCAT15(-(a3[(long)&a4[-0xb]] == 0xd) | v45[5],CONCAT14(-(a3[(long)&a4[-0xc]] == 0xd) | v45[4],v26));
        *(unsigned long *)v29 = CONCAT17(-(a3[(long)&a4[-9]] == 0xd) | v45[7],CONCAT16(-(a3[(long)&a4[-10]] == 0xd) | v45[6],v27));
        v29[8] = -(a3[(long)&a4[-8]] == 0xd) | v45[8];
        v29[9] = -(a3[(long)&a4[-7]] == 0xd) | v45[9];
        v29[10] = -(a3[(long)&a4[-6]] == 0xd) | v45[10];
        v29[0xb] = -(a3[(long)&a4[-5]] == 0xd) | v45[0xb];
        v29[0xc] = -(a3[(long)&a4[-4]] == 0xd) | v45[0xc];
        v29[0xd] = -(a3[(long)&a4[-3]] == 0xd) | v45[0xd];
        v29[0xe] = -(a3[(long)&a4[-2]] == 0xd) | v45[0xe];
        v29[0xf] = -(a3[(long)&a4[-1]] == 0xd) | v45[0xf];
        v3 = CONCAT11(v29[9],v29[8]);
        v2 = CONCAT11(v29[0xb],v29[10]);
        v52 = CONCAT11(v29[0xd],v29[0xc]);
        v24 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v29,0xe) >> 4),CONCAT16((char)(v52 >> 4),CONCAT15((char)(v2 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v29 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v27 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v26 >> 0x14),(char)(v25 >> 4)))))))) & 0x8888888888888888;
        if (v24) {
label_106068da0:
          v24 = (v24 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
          v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
          v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
          v24 = v24 >> 0x20 | v24 << 0x20;
label_106068dac:
          v12 = &v12[(unsigned long)LZCOUNT(v24) >> 2];
label_106068db4:
          v11 = &v12[-(long)a3];
          goto label_106068cb0;
        }
      }
    }
    else {
      v12 = a3;
      v11 = a4;
      do {
        if (!*v12 || *v12 == 0xd) goto label_106068db4;
        v12 = &v12[1];
        v11 = &v11[-1];
      } while (v11);
    }
  }
  v7 = -1;
label_106068d88:
  *a2 = v7;
  return;
}

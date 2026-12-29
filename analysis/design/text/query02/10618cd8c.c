// Generated c pseudocode; not original source.
// Address: 0x10618cd8c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb4text23normalize_inserted_text(unsigned long *a0,undefined16 a1,char a2[16],char a3[16],char *a4,unsigned long a5) // return-dupe
{
  char *v1; // x26
  long v2; // x9
  unsigned short v3; // q1 | q2 | q4
  unsigned short v4; // q2
  unsigned long v5; // d0 | stack - 0x78 | x1 | x20 | x8
  char v6; // tmpzr | zr
  unsigned long v7; // stack - 0x70 | x0 | x25 | x8 | x9
  bool v8; // w8
  char *v9; // x8
  char *v10; // x8 | x9
  unsigned long v11; // stack - 0x68 | x22
  unsigned long v12; // x23
  unsigned long v13; // x24 | x27 | x9
  unsigned long v14; // x24 | x27 | x8 | x9
  char *v15; // x0 | x10 | x21 | x28 | x8
  unsigned short v16; // h0 | h1 | q0 | q1 | q2 | q3 | q4
  unsigned short v17; // h0 | q0 | q1 | q3
  unsigned int v18; // q3 | s0 | s1
  undefined6 v19; // d0 | d1 | q3
  char v20 [16]; // d0 | q0
  char v21 [16]; // d0 | q0
  char v22 [16]; // d0 | q0
  char v23 [16]; // d0 | q0
  char v24 [16]; // d0 | q0
  char v25 [16]; // d0 | q0
  char v26 [16]; // b1 | d1 | h1 | q1 | s1 | x10 | x9
  unsigned short v27; // h1 | h4 | q0 | q1
  unsigned int v28; // s1 | s4
  undefined6 v29; // d1 | d4
  char v30 [16]; // d1 | q1
  char v31 [16]; // b2 | d2 | h2 | q2 | s2 | x9
  unsigned short v32; // h2 | q0 | q1 | q4
  unsigned int v33; // s2
  undefined6 v34; // d2
  unsigned int v35; // q3
  undefined6 v36; // q3
  char v37 [16]; // b4 | d4 | h4 | q4 | s4
  char v38 [16]; // d4 | q4
  char v39 [16]; // b5 | d5 | h5 | q5 | s5
  char v40; // b6
  char v41 [16]; // d6 | q6
  char v42; // h6
  char v43; // s6
  char v44; // s6
  char v45; // d6
  char v46; // d6
  char v47; // d6
  char v48; // d6
  char v49; // q6
  char v50; // q6
  char v51; // q6
  char v52; // q6
  char v53; // q6
  char v54; // q6
  char v55; // q6
  char v56; // q6
  unsigned long *v57; // stack - 0x80 | x19 | x8 | x9
  unsigned long v58; // q0 | stack - 0x70 | x0 | x8 | x9
  unsigned long v59; // stack - 0x68 | x22
  
  v1 = &a4[a5];
  if (a4 < v1) {
    if (0x10 <= a5) { // branch-flip
      v26[8] = 0xd;
      *(unsigned long *)v26 = 0xd0d0d0d0d0d0d0d;
      v26[9] = 0xd;
      v26[10] = 0xd;
      v26[0xb] = 0xd;
      v26[0xc] = 0xd;
      v26[0xd] = 0xd;
      v26[0xe] = 0xd;
      v26[0xf] = 0xd;
      v16 = CONCAT11(-(a4[1] == '\r'),-(*a4 == '\r'));
      v18 = CONCAT13(-(a4[3] == '\r'),CONCAT12(-(a4[2] == '\r'),v16));
      v19 = CONCAT15(-(a4[5] == '\r'),CONCAT14(-(a4[4] == '\r'),v18));
      *(unsigned long *)v20 = CONCAT17(-(a4[7] == '\r'),CONCAT16(-(a4[6] == '\r'),v19));
      v20[8] = -(a4[8] == '\r');
      v20[9] = -(a4[9] == '\r');
      v20[10] = -(a4[10] == '\r');
      v20[0xb] = -(a4[0xb] == '\r');
      v20[0xc] = -(a4[0xc] == '\r');
      v20[0xd] = -(a4[0xd] == '\r');
      v20[0xe] = -(a4[0xe] == '\r');
      v20[0xf] = -(a4[0xf] == '\r');
      v32 = CONCAT11(v20[9],v20[8]);
      v27 = CONCAT11(v20[0xb],v20[10]);
      v17 = CONCAT11(v20[0xd],v20[0xc]);
      v14 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v20,0xe) >> 4),CONCAT16((char)(v17 >> 4),CONCAT15((char)(v27 >> 4),CONCAT14((char)(v32 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v20 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v18 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
      if (v14) {
        v14 >>= 3;
        v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
        v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
        v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
        v14 = (unsigned long)LZCOUNT(v14 >> 0x20 | v14 << 0x20) >> 2;
        v15 = &a4[v14 + 1];
        goto label_10618cfcc;
      }
      v15 = (char *)(((unsigned long)a4 & 0xfffffffffffffff0) + 0x10);
      if ((0x40 <= a5) && (v15 <= &v1[-0x40])) {
        v10 = &a4[0x20 - ((unsigned long)a4 & 0xf)];
        do {
          v15 = v10;
          v27 = CONCAT11(-(v15[-0xf] == '\r'),-(v15[-0x10] == '\r'));
          v28 = CONCAT13(-(v15[-0xd] == '\r'),CONCAT12(-(v15[-0xe] == '\r'),v27));
          v29 = CONCAT15(-(v15[-0xb] == '\r'),CONCAT14(-(v15[-0xc] == '\r'),v28));
          *(unsigned long *)v38 = CONCAT17(-(v15[-9] == '\r'),CONCAT16(-(v15[-10] == '\r'),v29));
          v38[8] = -(v15[-8] == '\r');
          v38[9] = -(v15[-7] == '\r');
          v38[10] = -(v15[-6] == '\r');
          v38[0xb] = -(v15[-5] == '\r');
          v38[0xc] = -(v15[-4] == '\r');
          v38[0xd] = -(v15[-3] == '\r');
          v38[0xe] = -(v15[-2] == '\r');
          v38[0xf] = -(v15[-1] == '\r');
          v17 = CONCAT11(-(v15[9] == '\r'),-(v15[8] == '\r'));
          v18 = CONCAT13(-(v15[0xb] == '\r'),CONCAT12(-(v15[10] == '\r'),v17));
          v19 = CONCAT15(-(v15[0xd] == '\r'),CONCAT14(-(v15[0xc] == '\r'),v18));
          v31[0] = -(v15[0x10] == '\r');
          v31[1] = -(v15[0x11] == '\r');
          v31[2] = -(v15[0x12] == '\r');
          v31[3] = -(v15[0x13] == '\r');
          v31[4] = -(v15[0x14] == '\r');
          v31[5] = -(v15[0x15] == '\r');
          v31[6] = -(v15[0x16] == '\r');
          v31[7] = -(v15[0x17] == '\r');
          v31[8] = -(v15[0x18] == '\r');
          v31[9] = -(v15[0x19] == '\r');
          v31[10] = -(v15[0x1a] == '\r');
          v31[0xb] = -(v15[0x1b] == '\r');
          v31[0xc] = -(v15[0x1c] == '\r');
          v31[0xd] = -(v15[0x1d] == '\r');
          v31[0xe] = -(v15[0x1e] == '\r');
          v31[0xf] = -(v15[0x1f] == '\r');
          v26[0] = -(v15[0x20] == '\r');
          v26[1] = -(v15[0x21] == '\r');
          v26[2] = -(v15[0x22] == '\r');
          v26[3] = -(v15[0x23] == '\r');
          v26[4] = -(v15[0x24] == '\r');
          v26[5] = -(v15[0x25] == '\r');
          v26[6] = -(v15[0x26] == '\r');
          v26[7] = -(v15[0x27] == '\r');
          v26[8] = -(v15[0x28] == '\r');
          v26[9] = -(v15[0x29] == '\r');
          v26[10] = -(v15[0x2a] == '\r');
          v26[0xb] = -(v15[0x2b] == '\r');
          v26[0xc] = -(v15[0x2c] == '\r');
          v26[0xd] = -(v15[0x2d] == '\r');
          v26[0xe] = -(v15[0x2e] == '\r');
          v26[0xf] = -(v15[0x2f] == '\r');
          v39[0] = -(*v15 == '\r') | -(v15[-0x10] == '\r') | v31[0] | v26[0];
          v39[1] = -(v15[1] == '\r') | -(v15[-0xf] == '\r') | v31[1] | v26[1];
          v39[2] = -(v15[2] == '\r') | -(v15[-0xe] == '\r') | v31[2] | v26[2];
          v39[3] = -(v15[3] == '\r') | -(v15[-0xd] == '\r') | v31[3] | v26[3];
          v39[4] = -(v15[4] == '\r') | -(v15[-0xc] == '\r') | v31[4] | v26[4];
          v39[5] = -(v15[5] == '\r') | -(v15[-0xb] == '\r') | v31[5] | v26[5];
          v39[6] = -(v15[6] == '\r') | -(v15[-10] == '\r') | v31[6] | v26[6];
          v39[7] = -(v15[7] == '\r') | -(v15[-9] == '\r') | v31[7] | v26[7];
          v39[8] = -(v15[8] == '\r') | v38[8] | v31[8] | v26[8];
          v39[9] = -(v15[9] == '\r') | v38[9] | v31[9] | v26[9];
          v39[10] = -(v15[10] == '\r') | v38[10] | v31[10] | v26[10];
          v39[0xb] = -(v15[0xb] == '\r') | v38[0xb] | v31[0xb] | v26[0xb];
          v39[0xc] = -(v15[0xc] == '\r') | v38[0xc] | v31[0xc] | v26[0xc];
          v39[0xd] = -(v15[0xd] == '\r') | v38[0xd] | v31[0xd] | v26[0xd];
          v39[0xe] = -(v15[0xe] == '\r') | v38[0xe] | v31[0xe] | v26[0xe];
          v39[0xf] = -(v15[0xf] == '\r') | v38[0xf] | v31[0xf] | v26[0xf];
          if (SUB168(NEON_umaxp(*(unsigned __int128 *)v39,*(unsigned __int128 *)v39,1),0)) {
            v3 = CONCAT11(v38[9],v38[8]);
            v16 = CONCAT11(v38[0xb],v38[10]);
            v32 = CONCAT11(v38[0xd],v38[0xc]);
            v14 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v38,0xe) >> 4),CONCAT16((char)(v32 >> 4),CONCAT15((char)(v16 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v38 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v29 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v28 >> 0x14),(char)(v27 >> 4)))))))) & 0x8888888888888888;
            if (!v14) {
              v14 = CONCAT17((char)(unsigned short)(CONCAT17(-(v15[0xf] == '\r'),CONCAT16(-(v15[0xe] == '\r'),v19)) >> 0x34),CONCAT16((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT15((char)(unsigned short)((unsigned int)v18 >> 0x14),CONCAT14((char)(v17 >> 4),CONCAT13((char)(CONCAT11(-(v15[7] == '\r'),-(v15[6] == '\r')) >> 4),CONCAT12((char)(CONCAT11(-(v15[5] == '\r'),-(v15[4] == '\r')) >> 4),CONCAT11((char)(CONCAT11(-(v15[3] == '\r'),-(v15[2] == '\r')) >> 4),(char)(CONCAT11(-(v15[1] == '\r'),-(*v15 == '\r')) >> 4)))))))) & 0x8888888888888888;
              if (!v14) goto label_10618d41c;
              goto label_10618cfb4;
            }
            v14 >>= 3;
            v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
            v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
            v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
            v15 = &v15[((unsigned long)LZCOUNT(v14 >> 0x20 | v14 << 0x20) >> 2) - 0x10];
            goto label_10618cfc0;
          }
          v10 = &v15[0x40];
        } while (&v15[0x30] <= &v1[-0x40]);
        v15 = &v15[0x30];
      }
      for (; v15 <= &v1[-0x10]; v15 = &v15[0x10]) {
        v16 = CONCAT11(-(v15[1] == '\r'),-(*v15 == '\r'));
        v18 = CONCAT13(-(v15[3] == '\r'),CONCAT12(-(v15[2] == '\r'),v16));
        v19 = CONCAT15(-(v15[5] == '\r'),CONCAT14(-(v15[4] == '\r'),v18));
        *(unsigned long *)v30 = CONCAT17(-(v15[7] == '\r'),CONCAT16(-(v15[6] == '\r'),v19));
        v30[8] = -(v15[8] == '\r');
        v30[9] = -(v15[9] == '\r');
        v30[10] = -(v15[10] == '\r');
        v30[0xb] = -(v15[0xb] == '\r');
        v30[0xc] = -(v15[0xc] == '\r');
        v30[0xd] = -(v15[0xd] == '\r');
        v30[0xe] = -(v15[0xe] == '\r');
        v30[0xf] = -(v15[0xf] == '\r');
        v32 = CONCAT11(v30[9],v30[8]);
        v27 = CONCAT11(v30[0xb],v30[10]);
        v17 = CONCAT11(v30[0xd],v30[0xc]);
        *(unsigned long *)v26 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v30,0xe) >> 4),CONCAT16((char)(v17 >> 4),CONCAT15((char)(v27 >> 4),CONCAT14((char)(v32 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v30 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v18 >> 0x14),(char)(v16 >> 4))))))));
        *(unsigned long *)&v26[8] = 0;
        if (*(unsigned long *)v26 & 0x8888888888888888) {
          v14 = (*(unsigned long *)v26 & 0x8888888888888888) >> 3;
          v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
          v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
          v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
          v14 = v14 >> 0x20 | v14 << 0x20;
          goto label_10618cfb8;
        }
      }
      if (v15 < v1) {
        v15 = &a4[a5 - 0x10];
        v26[8] = 0xd;
        *(unsigned long *)v26 = 0xd0d0d0d0d0d0d0d;
        v26[9] = 0xd;
        v26[10] = 0xd;
        v26[0xb] = 0xd;
        v26[0xc] = 0xd;
        v26[0xd] = 0xd;
        v26[0xe] = 0xd;
        v26[0xf] = 0xd;
        v16 = CONCAT11(-(a4[a5 - 0xf] == '\r'),-(*v15 == '\r'));
        v18 = CONCAT13(-(a4[a5 - 0xd] == '\r'),CONCAT12(-(a4[a5 - 0xe] == '\r'),v16));
        v19 = CONCAT15(-(a4[a5 - 0xb] == '\r'),CONCAT14(-(a4[a5 - 0xc] == '\r'),v18));
        *(unsigned long *)v21 = CONCAT17(-(a4[a5 - 9] == '\r'),CONCAT16(-(a4[a5 - 10] == '\r'),v19));
        v21[8] = -(a4[a5 - 8] == '\r');
        v21[9] = -(a4[a5 - 7] == '\r');
        v21[10] = -(a4[a5 - 6] == '\r');
        v21[0xb] = -(a4[a5 - 5] == '\r');
        v21[0xc] = -(a4[a5 - 4] == '\r');
        v21[0xd] = -(a4[a5 - 3] == '\r');
        v21[0xe] = -(a4[a5 - 2] == '\r');
        v21[0xf] = -(a4[a5 - 1] == '\r');
        v32 = CONCAT11(v21[9],v21[8]);
        v27 = CONCAT11(v21[0xb],v21[10]);
        v17 = CONCAT11(v21[0xd],v21[0xc]);
        v14 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v21,0xe) >> 4),CONCAT16((char)(v17 >> 4),CONCAT15((char)(v27 >> 4),CONCAT14((char)(v32 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v21 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v18 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
        if (v14) {
label_10618cfb4:
          v14 = (v14 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
          v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
          v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
          v14 = v14 >> 0x20 | v14 << 0x20;
label_10618cfb8:
          v15 = &v15[(unsigned long)LZCOUNT(v14) >> 2];
label_10618cfc0:
          v14 = v15 - a4;
          v15 = &v15[1];
          if (a5) { // branch-flip
label_10618cfcc:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a5,1);
            if (!v7)
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            v57 = a0;
          }
          else {
            v7 = 1;
            v57 = a0;
          }
          v11 = 0;
          v12 = 0;
          v59 = 0;
          a0 = (unsigned long *)0xa;
          v41[8] = 0xd;
          *(unsigned long *)v41 = 0xd0d0d0d0d0d0d0d;
          v41[9] = 0xd;
          v41[10] = 0xd;
          v41[0xb] = 0xd;
          v41[0xc] = 0xd;
          v41[0xd] = 0xd;
          v41[0xe] = 0xd;
          v41[0xf] = 0xd;
          v8 = 1;
          v5 = a5;
          v58 = v7;
          while( true ) {
            if (v8) {
              v7 = v14 - v12;
              v13 = v14;
            }
            else {
              if (v1 <= v15) goto label_10618d364;
              v7 = v1 - v15;
              if (0x10 <= v7) { // branch-flip
                v40 = SUB161(*(unsigned __int128 *)v41,0);
                v42 = SUB161(*(unsigned __int128 *)v41,1);
                v16 = CONCAT11(-(v15[1] == v42),-(*v15 == v40));
                v43 = SUB161(*(unsigned __int128 *)v41,2);
                v44 = SUB161(*(unsigned __int128 *)v41,3);
                v18 = CONCAT13(-(v15[3] == v44),CONCAT12(-(v15[2] == v43),v16));
                v45 = SUB161(*(unsigned __int128 *)v41,4);
                v46 = SUB161(*(unsigned __int128 *)v41,5);
                v19 = CONCAT15(-(v15[5] == v46),CONCAT14(-(v15[4] == v45),v18));
                v47 = SUB161(*(unsigned __int128 *)v41,6);
                v48 = SUB161(*(unsigned __int128 *)v41,7);
                *(unsigned long *)v22 = CONCAT17(-(v15[7] == v48),CONCAT16(-(v15[6] == v47),v19));
                v49 = SUB161(*(unsigned __int128 *)v41,8);
                v22[8] = -(v15[8] == v49);
                v50 = SUB161(*(unsigned __int128 *)v41,9);
                v22[9] = -(v15[9] == v50);
                v51 = SUB161(*(unsigned __int128 *)v41,10);
                v22[10] = -(v15[10] == v51);
                v52 = SUB161(*(unsigned __int128 *)v41,0xb);
                v22[0xb] = -(v15[0xb] == v52);
                v53 = SUB161(*(unsigned __int128 *)v41,0xc);
                v22[0xc] = -(v15[0xc] == v53);
                v54 = SUB161(*(unsigned __int128 *)v41,0xd);
                v22[0xd] = -(v15[0xd] == v54);
                v55 = SUB161(*(unsigned __int128 *)v41,0xe);
                v22[0xe] = -(v15[0xe] == v55);
                v56 = SUB161(*(unsigned __int128 *)v41,0xf);
                v22[0xf] = -(v15[0xf] == v56);
                v32 = CONCAT11(v22[9],v22[8]);
                v27 = CONCAT11(v22[0xb],v22[10]);
                v17 = CONCAT11(v22[0xd],v22[0xc]);
                v13 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v22,0xe) >> 4),CONCAT16((char)(v17 >> 4),CONCAT15((char)(v27 >> 4),CONCAT14((char)(v32 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v22 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v18 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
                if (v13) { // branch-flip
                  v13 >>= 3;
                  v7 = (v13 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v13 & 0xf0f0f0f0f0f0f0f) << 4;
                  v7 = (v7 & 0xff00ff00ff00ff00) >> 8 | (v7 & 0xff00ff00ff00ff) << 8;
                  v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
                  v15 = &v15[(unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 2];
                }
                else {
                  v10 = (char *)(((unsigned long)v15 & 0xfffffffffffffff0) + 0x10);
                  if ((0x40 <= v7) && (v10 <= &v1[-0x40])) {
                    v15 = &v15[0x20 - ((unsigned long)v15 & 0xf)];
                    do {
                      v10 = v15;
                      v16 = CONCAT11(-(v10[-7] == v50),-(v10[-8] == v49));
                      v35 = CONCAT13(-(v10[-5] == v52),CONCAT12(-(v10[-6] == v51),v16));
                      v36 = CONCAT15(-(v10[-3] == v54),CONCAT14(-(v10[-4] == v53),v35));
                      v32 = CONCAT11(-(v10[1] == v42),-(*v10 == v40));
                      v33 = CONCAT13(-(v10[3] == v44),CONCAT12(-(v10[2] == v43),v32));
                      v34 = CONCAT15(-(v10[5] == v46),CONCAT14(-(v10[4] == v45),v33));
                      *(unsigned long *)v31 = CONCAT17(-(v10[7] == v48),CONCAT16(-(v10[6] == v47),v34));
                      v31[8] = -(v10[8] == v49);
                      v31[9] = -(v10[9] == v50);
                      v31[10] = -(v10[10] == v51);
                      v31[0xb] = -(v10[0xb] == v52);
                      v31[0xc] = -(v10[0xc] == v53);
                      v31[0xd] = -(v10[0xd] == v54);
                      v31[0xe] = -(v10[0xe] == v55);
                      v31[0xf] = -(v10[0xf] == v56);
                      v27 = CONCAT11(-(v10[0x11] == v42),-(v10[0x10] == v40));
                      v28 = CONCAT13(-(v10[0x13] == v44),CONCAT12(-(v10[0x12] == v43),v27));
                      v29 = CONCAT15(-(v10[0x15] == v46),CONCAT14(-(v10[0x14] == v45),v28));
                      *(unsigned long *)v26 = CONCAT17(-(v10[0x17] == v48),CONCAT16(-(v10[0x16] == v47),v29));
                      v26[8] = -(v10[0x18] == v49);
                      v26[9] = -(v10[0x19] == v50);
                      v26[10] = -(v10[0x1a] == v51);
                      v26[0xb] = -(v10[0x1b] == v52);
                      v26[0xc] = -(v10[0x1c] == v53);
                      v26[0xd] = -(v10[0x1d] == v54);
                      v26[0xe] = -(v10[0x1e] == v55);
                      v26[0xf] = -(v10[0x1f] == v56);
                      v17 = CONCAT11(-(v10[0x21] == v42),-(v10[0x20] == v40));
                      v18 = CONCAT13(-(v10[0x23] == v44),CONCAT12(-(v10[0x22] == v43),v17));
                      v19 = CONCAT15(-(v10[0x25] == v46),CONCAT14(-(v10[0x24] == v45),v18));
                      *(unsigned long *)v23 = CONCAT17(-(v10[0x27] == v48),CONCAT16(-(v10[0x26] == v47),v19));
                      v23[8] = -(v10[0x28] == v49);
                      v23[9] = -(v10[0x29] == v50);
                      v23[10] = -(v10[0x2a] == v51);
                      v23[0xb] = -(v10[0x2b] == v52);
                      v23[0xc] = -(v10[0x2c] == v53);
                      v23[0xd] = -(v10[0x2d] == v54);
                      v23[0xe] = -(v10[0x2e] == v55);
                      v23[0xf] = -(v10[0x2f] == v56);
                      v37[0] = -(*v10 == v40) | -(v10[-0x10] == v40) | -(v10[0x10] == v40) | -(v10[0x20] == v40);
                      v37[1] = -(v10[1] == v42) | -(v10[-0xf] == v42) | -(v10[0x11] == v42) | -(v10[0x21] == v42);
                      v37[2] = -(v10[2] == v43) | -(v10[-0xe] == v43) | -(v10[0x12] == v43) | -(v10[0x22] == v43);
                      v37[3] = -(v10[3] == v44) | -(v10[-0xd] == v44) | -(v10[0x13] == v44) | -(v10[0x23] == v44);
                      v37[4] = -(v10[4] == v45) | -(v10[-0xc] == v45) | -(v10[0x14] == v45) | -(v10[0x24] == v45);
                      v37[5] = -(v10[5] == v46) | -(v10[-0xb] == v46) | -(v10[0x15] == v46) | -(v10[0x25] == v46);
                      v37[6] = -(v10[6] == v47) | -(v10[-10] == v47) | -(v10[0x16] == v47) | -(v10[0x26] == v47);
                      v37[7] = -(v10[7] == v48) | -(v10[-9] == v48) | -(v10[0x17] == v48) | -(v10[0x27] == v48);
                      v37[8] = v31[8] | -(v10[-8] == v49) | v26[8] | v23[8];
                      v37[9] = v31[9] | -(v10[-7] == v50) | v26[9] | v23[9];
                      v37[10] = v31[10] | -(v10[-6] == v51) | v26[10] | v23[10];
                      v37[0xb] = v31[0xb] | -(v10[-5] == v52) | v26[0xb] | v23[0xb];
                      v37[0xc] = v31[0xc] | -(v10[-4] == v53) | v26[0xc] | v23[0xc];
                      v37[0xd] = v31[0xd] | -(v10[-3] == v54) | v26[0xd] | v23[0xd];
                      v37[0xe] = v31[0xe] | -(v10[-2] == v55) | v26[0xe] | v23[0xe];
                      v37[0xf] = v31[0xf] | -(v10[-1] == v56) | v26[0xf] | v23[0xf];
                      if (SUB168(NEON_umaxp(*(unsigned __int128 *)v37,*(unsigned __int128 *)v37,1),0)) {
                        v7 = CONCAT17((char)(unsigned short)(CONCAT17(-(v10[-1] == v56),CONCAT16(-(v10[-2] == v55),v36)) >> 0x34),CONCAT16((char)(unsigned short)((undefined6)v36 >> 0x24),CONCAT15((char)(unsigned short)((unsigned int)v35 >> 0x14),CONCAT14((char)(v16 >> 4),CONCAT13((char)(CONCAT11(-(v10[-9] == v48),-(v10[-10] == v47)) >> 4),CONCAT12((char)(CONCAT11(-(v10[-0xb] == v46),-(v10[-0xc] == v45)) >> 4),CONCAT11((char)(CONCAT11(-(v10[-0xd] == v44),-(v10[-0xe] == v43)) >> 4),(char)(CONCAT11(-(v10[-0xf] == v42),-(v10[-0x10] == v40)) >> 4)))))))) & 0x8888888888888888;
                        if (v7) {
                          v7 >>= 3;
                          v7 = (v7 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v7 & 0xf0f0f0f0f0f0f0f) << 4;
                          v7 = (v7 & 0xff00ff00ff00ff00) >> 8 | (v7 & 0xff00ff00ff00ff) << 8;
                          v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
                          v15 = &v10[((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 2) - 0x10];
                          goto label_10618d1f0;
                        }
                        v4 = CONCAT11(v31[9],v31[8]);
                        v3 = CONCAT11(v31[0xb],v31[10]);
                        v16 = CONCAT11(v31[0xd],v31[0xc]);
                        *(unsigned long *)v31 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v31,0xe) >> 4),CONCAT16((char)(v16 >> 4),CONCAT15((char)(v3 >> 4),CONCAT14((char)(v4 >> 4),CONCAT13((char)(unsigned short)(*(unsigned long *)v31 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v34 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v33 >> 0x14),(char)(v32 >> 4))))))));
                        *(unsigned long *)&v31[8] = 0;
                        v7 = *(unsigned long *)v31 & 0x8888888888888888;
                        if (v7) goto label_10618d198;
                        v3 = CONCAT11(v26[9],v26[8]);
                        v16 = CONCAT11(v26[0xb],v26[10]);
                        v32 = CONCAT11(v26[0xd],v26[0xc]);
                        *(unsigned long *)v26 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v26,0xe) >> 4),CONCAT16((char)(v32 >> 4),CONCAT15((char)(v16 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)(*(unsigned long *)v26 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v29 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v28 >> 0x14),(char)(v27 >> 4))))))));
                        *(unsigned long *)&v26[8] = 0;
                        if (*(unsigned long *)v26 & 0x8888888888888888) { // branch-flip
                          v7 = (*(unsigned long *)v26 & 0x8888888888888888) >> 3;
                          v7 = (v7 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v7 & 0xf0f0f0f0f0f0f0f) << 4;
                          v7 = (v7 & 0xff00ff00ff00ff00) >> 8 | (v7 & 0xff00ff00ff00ff) << 8;
                          v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
                          v15 = &v10[((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 2) + 0x10];
                        }
                        else {
                          v16 = CONCAT11(v23[9],v23[8]);
                          v32 = CONCAT11(v23[0xb],v23[10]);
                          v27 = CONCAT11(v23[0xd],v23[0xc]);
                          v7 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v23,0xe) >> 4),CONCAT16((char)(v27 >> 4),CONCAT15((char)(v32 >> 4),CONCAT14((char)(v16 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v23 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v18 >> 0x14),(char)(v17 >> 4)))))))) & 0x8888888888888888) >> 3;
                          v7 = (v7 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v7 & 0xf0f0f0f0f0f0f0f) << 4;
                          v7 = (v7 & 0xff00ff00ff00ff00) >> 8 | (v7 & 0xff00ff00ff00ff) << 8;
                          v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
                          v15 = &v10[((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 2) + 0x20];
                        }
                        goto label_10618d1f0;
                      }
                      v15 = &v10[0x40];
                    } while (&v10[0x30] <= &v1[-0x40]);
                    v10 = &v10[0x30];
                  }
                  for (; v10 <= &v1[-0x10]; v10 = &v10[0x10]) {
                    v16 = CONCAT11(-(v10[1] == v42),-(*v10 == v40));
                    v18 = CONCAT13(-(v10[3] == v44),CONCAT12(-(v10[2] == v43),v16));
                    v19 = CONCAT15(-(v10[5] == v46),CONCAT14(-(v10[4] == v45),v18));
                    *(unsigned long *)v24 = CONCAT17(-(v10[7] == v48),CONCAT16(-(v10[6] == v47),v19));
                    v24[8] = -(v10[8] == v49);
                    v24[9] = -(v10[9] == v50);
                    v24[10] = -(v10[10] == v51);
                    v24[0xb] = -(v10[0xb] == v52);
                    v24[0xc] = -(v10[0xc] == v53);
                    v24[0xd] = -(v10[0xd] == v54);
                    v24[0xe] = -(v10[0xe] == v55);
                    v24[0xf] = -(v10[0xf] == v56);
                    v32 = CONCAT11(v24[9],v24[8]);
                    v27 = CONCAT11(v24[0xb],v24[10]);
                    v17 = CONCAT11(v24[0xd],v24[0xc]);
                    v7 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v24,0xe) >> 4),CONCAT16((char)(v17 >> 4),CONCAT15((char)(v27 >> 4),CONCAT14((char)(v32 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v24 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v18 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
                    if (v7) {
                      v7 >>= 3;
                      v7 = (v7 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v7 & 0xf0f0f0f0f0f0f0f) << 4;
                      v7 = (v7 & 0xff00ff00ff00ff00) >> 8 | (v7 & 0xff00ff00ff00ff) << 8;
                      v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
                      v15 = &v10[(unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 2];
                      goto label_10618d1f0;
                    }
                  }
                  if (v1 <= v10) {
label_10618d364:
                    if (v12) {
                      v6 = a5 == v12;
                      if (a5 <= v12) goto label_10618d398;
                      v6 = a4[v12] == '\xc0';
                      if (a4[v12] <= '\xbf') {
                        do {
                          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a4,a5,v12,a5,0x109947b88);
label_10618d398:
                          ;
                        } while (!(bool)v6);
                      }
                    }
                    v14 = a5 - v12;
                    if (v5 - v11 < v14) {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v5,v11,a5 - v12,1,1);
                      v11 = v59;
                    }
                    if (a5 != v12)
                      memcpy((void *)(v58 + v11),&a4[v12],v14);
                    *v57 = v5;
                    v57[1] = v58;
                    v57[2] = v11 + v14;
                    return;
                  }
                  v10 = &a4[a5 - 0x10];
                  v16 = CONCAT11(-(a4[a5 - 0xf] == v42),-(*v10 == v40));
                  v18 = CONCAT13(-(a4[a5 - 0xd] == v44),CONCAT12(-(a4[a5 - 0xe] == v43),v16));
                  v19 = CONCAT15(-(a4[a5 - 0xb] == v46),CONCAT14(-(a4[a5 - 0xc] == v45),v18));
                  *(unsigned long *)v25 = CONCAT17(-(a4[a5 - 9] == v48),CONCAT16(-(a4[a5 - 10] == v47),v19));
                  v25[8] = -(a4[a5 - 8] == v49);
                  v25[9] = -(a4[a5 - 7] == v50);
                  v25[10] = -(a4[a5 - 6] == v51);
                  v25[0xb] = -(a4[a5 - 5] == v52);
                  v25[0xc] = -(a4[a5 - 4] == v53);
                  v25[0xd] = -(a4[a5 - 3] == v54);
                  v25[0xe] = -(a4[a5 - 2] == v55);
                  v25[0xf] = -(a4[a5 - 1] == v56);
                  v32 = CONCAT11(v25[9],v25[8]);
                  v27 = CONCAT11(v25[0xb],v25[10]);
                  v17 = CONCAT11(v25[0xd],v25[0xc]);
                  v7 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v25,0xe) >> 4),CONCAT16((char)(v17 >> 4),CONCAT15((char)(v27 >> 4),CONCAT14((char)(v32 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v25 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v19 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v18 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
                  if (!v7) goto label_10618d364;
label_10618d198:
                  v7 = (v7 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v7 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
                  v7 = (v7 & 0xff00ff00ff00ff00) >> 8 | (v7 & 0xff00ff00ff00ff) << 8;
                  v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
                  v15 = &v10[(unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 2];
                }
              }
              else {
                for (v13 = v7 & 3; v13; v13 = v13 - 1) {
                  if (*v15 == '\r') goto label_10618d1f0;
                  v15 = &v15[1];
                }
                if (v7 - 1 <= 2) goto label_10618d364;
                v15 = &v15[3];
                while (v15[-3] != '\r') {
                  if (v15[-2] == '\r') {
                    v15 = &v15[-2];
                    goto label_10618d1f0;
                  }
                  if (v15[-1] == '\r') {
                    v15 = &v15[-1];
                    goto label_10618d1f0;
                  }
                  if (*v15 == '\r') goto label_10618d1f0;
                  v10 = &v15[1];
                  v15 = &v15[4];
                  if (v10 == v1) goto label_10618d364;
                }
                v15 = &v15[-3];
              }
label_10618d1f0:
              v13 = v15 - a4;
              v15 = &v15[1];
              v7 = v13 - v12;
            }
            if (((v13 < v12) || (a5 < v13)) || ((a5 != v12 && (((v12 && (a4[v12] <= '\xbf')) || ((v13 != a5 && (a4[v13] <= '\xbf')))))))) goto label_10618d400;
            if (v7 <= v5 - v11) { // branch-flip
              if (v13 != v12) goto label_10618d318;
label_10618d24c:
              v11 += v7;
              if (v5 == v11) goto label_10618d344;
            }
            else {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v5,v11,v7,1,1);
              v41[8] = 0xd;
              *(unsigned long *)v41 = 0xd0d0d0d0d0d0d0d;
              v41[9] = 0xd;
              v41[10] = 0xd;
              v41[0xb] = 0xd;
              v41[0xc] = 0xd;
              v41[0xd] = 0xd;
              v41[0xe] = 0xd;
              v41[0xf] = 0xd;
              v11 = v59;
              if (v13 == v12) goto label_10618d24c;
label_10618d318:
              memcpy((void *)(v58 + v11),&a4[v12],v7);
              v41[8] = 0xd;
              *(unsigned long *)v41 = 0xd0d0d0d0d0d0d0d;
              v41[9] = 0xd;
              v41[10] = 0xd;
              v41[0xb] = 0xd;
              v41[0xc] = 0xd;
              v41[0xd] = 0xd;
              v41[0xe] = 0xd;
              v41[0xf] = 0xd;
              v11 += v7;
              if (v5 == v11) {
label_10618d344:
                v59 = v11;
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v5,v11,1,1,1);
                v41[8] = 0xd;
                *(unsigned long *)v41 = 0xd0d0d0d0d0d0d0d;
                v41[9] = 0xd;
                v41[10] = 0xd;
                v41[0xb] = 0xd;
                v41[0xc] = 0xd;
                v41[0xd] = 0xd;
                v41[0xe] = 0xd;
                v41[0xf] = 0xd;
              }
            }
            v8 = 0;
            *(char *)(v58 + v11) = 10;
            v11 += 1;
            v12 = v13 + 1;
            v59 = v11;
            if (v12 < a5) {
              v8 = 0;
              v2 = 1;
              if (a4[v12] == '\n')
                v2 = 2;
              v12 = v2 + v13;
            }
          }
        }
      }
    }
    else {
      v14 = a5 & 3;
      v15 = a4;
      if (v14) {
        do {
          if (*v15 == '\r') goto label_10618cfc0;
          v15 = &v15[1];
          v14 -= 1;
        } while (v14);
      }
      if (3 <= a5 - 1) {
        v15 = &v15[3];
        do {
          if (v15[-3] == '\r') {
            v15 = &v15[-3];
            goto label_10618cfc0;
          }
          if (v15[-2] == '\r') {
            v15 = &v15[-2];
            goto label_10618cfc0;
          }
          if (v15[-1] == '\r') {
            v15 = &v15[-1];
            goto label_10618cfc0;
          }
          if (*v15 == '\r') goto label_10618cfc0;
          v10 = &v15[1];
          v15 = &v15[4];
        } while (v10 != v1);
      }
    }
  }
  a0[1] = (unsigned long)a4;
  a0[2] = a5;
  *a0 = 0xffffffffffffffff;
  return;
label_10618d400:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a4,a5,v12,v13,0x109947ba0);
  v15 = v9;
label_10618d41c:
  v14 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v31,0xe) >> 4),CONCAT16((char)(SUB162(*(unsigned __int128 *)v31,0xc) >> 4),CONCAT15((char)(SUB162(*(unsigned __int128 *)v31,10) >> 4),CONCAT14((char)(SUB162(*(unsigned __int128 *)v31,8) >> 4),CONCAT13((char)(SUB162(*(unsigned __int128 *)v31,6) >> 4),CONCAT12((char)(SUB162(*(unsigned __int128 *)v31,4) >> 4),CONCAT11((char)(SUB162(*(unsigned __int128 *)v31,2) >> 4),(char)(SUB162(*(unsigned __int128 *)v31,0) >> 4)))))))) & 0x8888888888888888;
  if (v14) { // branch-flip
    v14 >>= 3;
    v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
    v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
    v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
    v15 = &v15[((unsigned long)LZCOUNT(v14 >> 0x20 | v14 << 0x20) >> 2) + 0x10];
  }
  else {
    v14 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v26,0xe) >> 4),CONCAT16((char)(SUB162(*(unsigned __int128 *)v26,0xc) >> 4),CONCAT15((char)(SUB162(*(unsigned __int128 *)v26,10) >> 4),CONCAT14((char)(SUB162(*(unsigned __int128 *)v26,8) >> 4),CONCAT13((char)(SUB162(*(unsigned __int128 *)v26,6) >> 4),CONCAT12((char)(SUB162(*(unsigned __int128 *)v26,4) >> 4),CONCAT11((char)(SUB162(*(unsigned __int128 *)v26,2) >> 4),(char)(SUB162(*(unsigned __int128 *)v26,0) >> 4)))))))) & 0x8888888888888888) >> 3;
    v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
    v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
    v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
    v15 = &v15[((unsigned long)LZCOUNT(v14 >> 0x20 | v14 << 0x20) >> 2) + 0x20];
  }
  goto label_10618cfc0;
}

// Generated c pseudocode; not original source.
// Address: 0x10618cb04; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvNtCs3D23YHuNlAj_7deltadb4text17normalized_offset(char *a0,char *a1,char *a2)
{
  char *v1; // x10
  unsigned long v2; // x15
  unsigned short v3; // q2
  long v4; // x8
  char *v5; // x0 | x13 | x14
  unsigned long v6; // x13 | x14
  char *v7; // x13 | x14 | x15
  unsigned short v8; // h1 | q1 | q2 | q4
  unsigned short v9; // h1 | q1
  unsigned int v10; // s1
  undefined6 v11; // d1
  char v12 [16]; // d1 | q1
  char v13 [16]; // d1 | q1
  char v14 [16]; // d1 | q1
  char v15 [16]; // d1 | q1
  unsigned short v16; // h2 | q1
  unsigned int v17; // s2
  undefined6 v18; // d2
  char v19 [16]; // d2 | q2
  unsigned short v20; // q1 | q2 | q3
  unsigned int v21; // q3
  undefined6 v22; // q3
  unsigned int v23; // q4
  undefined6 v24; // q4
  char v25 [16]; // b5 | d5 | h5 | q5 | s5
  
  if (a2 <= a1)
    a1 = a2;
  v1 = &a0[(long)a1];
  if (v1 <= a0) // branch-flip
    v4 = 0;
  else {
    v4 = 0;
    v5 = a0;
label_10618cb4c:
    do {
      v6 = v1 - v5;
      if (0x10 <= v6) { // branch-flip
        v8 = CONCAT11(-(v5[1] == '\r'),-(*v5 == '\r'));
        v10 = CONCAT13(-(v5[3] == '\r'),CONCAT12(-(v5[2] == '\r'),v8));
        v11 = CONCAT15(-(v5[5] == '\r'),CONCAT14(-(v5[4] == '\r'),v10));
        *(unsigned long *)v12 = CONCAT17(-(v5[7] == '\r'),CONCAT16(-(v5[6] == '\r'),v11));
        v12[8] = -(v5[8] == '\r');
        v12[9] = -(v5[9] == '\r');
        v12[10] = -(v5[10] == '\r');
        v12[0xb] = -(v5[0xb] == '\r');
        v12[0xc] = -(v5[0xc] == '\r');
        v12[0xd] = -(v5[0xd] == '\r');
        v12[0xe] = -(v5[0xe] == '\r');
        v12[0xf] = -(v5[0xf] == '\r');
        v20 = CONCAT11(v12[9],v12[8]);
        v16 = CONCAT11(v12[0xb],v12[10]);
        v9 = CONCAT11(v12[0xd],v12[0xc]);
        v2 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v12,0xe) >> 4),CONCAT16((char)(v9 >> 4),CONCAT15((char)(v16 >> 4),CONCAT14((char)(v20 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v12 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v11 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v10 >> 0x14),(char)(v8 >> 4)))))))) & 0x8888888888888888;
        if (v2) { // branch-flip
          v2 >>= 3;
          v6 = (v2 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v2 & 0xf0f0f0f0f0f0f0f) << 4;
          v6 = (v6 & 0xff00ff00ff00ff00) >> 8 | (v6 & 0xff00ff00ff00ff) << 8;
          v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
          v6 = v6 >> 0x20 | v6 << 0x20;
        }
        else {
          v7 = (char *)(((unsigned long)v5 & 0xfffffffffffffff0) + 0x10);
          if ((0x40 <= v6) && (v7 <= &v1[-0x40])) {
            v7 = &v5[0x20 - ((unsigned long)v5 & 0xf)];
            do {
              v5 = v7;
              v8 = CONCAT11(-(v5[-7] == '\r'),-(v5[-8] == '\r'));
              v23 = CONCAT13(-(v5[-5] == '\r'),CONCAT12(-(v5[-6] == '\r'),v8));
              v24 = CONCAT15(-(v5[-3] == '\r'),CONCAT14(-(v5[-4] == '\r'),v23));
              v20 = CONCAT11(-(v5[9] == '\r'),-(v5[8] == '\r'));
              v21 = CONCAT13(-(v5[0xb] == '\r'),CONCAT12(-(v5[10] == '\r'),v20));
              v22 = CONCAT15(-(v5[0xd] == '\r'),CONCAT14(-(v5[0xc] == '\r'),v21));
              v16 = CONCAT11(-(v5[0x11] == '\r'),-(v5[0x10] == '\r'));
              v17 = CONCAT13(-(v5[0x13] == '\r'),CONCAT12(-(v5[0x12] == '\r'),v16));
              v18 = CONCAT15(-(v5[0x15] == '\r'),CONCAT14(-(v5[0x14] == '\r'),v17));
              *(unsigned long *)v19 = CONCAT17(-(v5[0x17] == '\r'),CONCAT16(-(v5[0x16] == '\r'),v18));
              v19[8] = -(v5[0x18] == '\r');
              v19[9] = -(v5[0x19] == '\r');
              v19[10] = -(v5[0x1a] == '\r');
              v19[0xb] = -(v5[0x1b] == '\r');
              v19[0xc] = -(v5[0x1c] == '\r');
              v19[0xd] = -(v5[0x1d] == '\r');
              v19[0xe] = -(v5[0x1e] == '\r');
              v19[0xf] = -(v5[0x1f] == '\r');
              v9 = CONCAT11(-(v5[0x21] == '\r'),-(v5[0x20] == '\r'));
              v10 = CONCAT13(-(v5[0x23] == '\r'),CONCAT12(-(v5[0x22] == '\r'),v9));
              v11 = CONCAT15(-(v5[0x25] == '\r'),CONCAT14(-(v5[0x24] == '\r'),v10));
              *(unsigned long *)v13 = CONCAT17(-(v5[0x27] == '\r'),CONCAT16(-(v5[0x26] == '\r'),v11));
              v13[8] = -(v5[0x28] == '\r');
              v13[9] = -(v5[0x29] == '\r');
              v13[10] = -(v5[0x2a] == '\r');
              v13[0xb] = -(v5[0x2b] == '\r');
              v13[0xc] = -(v5[0x2c] == '\r');
              v13[0xd] = -(v5[0x2d] == '\r');
              v13[0xe] = -(v5[0x2e] == '\r');
              v13[0xf] = -(v5[0x2f] == '\r');
              v25[0] = -(*v5 == '\r') | -(v5[-0x10] == '\r') | -(v5[0x10] == '\r') | -(v5[0x20] == '\r');
              v25[1] = -(v5[1] == '\r') | -(v5[-0xf] == '\r') | -(v5[0x11] == '\r') | -(v5[0x21] == '\r');
              v25[2] = -(v5[2] == '\r') | -(v5[-0xe] == '\r') | -(v5[0x12] == '\r') | -(v5[0x22] == '\r');
              v25[3] = -(v5[3] == '\r') | -(v5[-0xd] == '\r') | -(v5[0x13] == '\r') | -(v5[0x23] == '\r');
              v25[4] = -(v5[4] == '\r') | -(v5[-0xc] == '\r') | -(v5[0x14] == '\r') | -(v5[0x24] == '\r');
              v25[5] = -(v5[5] == '\r') | -(v5[-0xb] == '\r') | -(v5[0x15] == '\r') | -(v5[0x25] == '\r');
              v25[6] = -(v5[6] == '\r') | -(v5[-10] == '\r') | -(v5[0x16] == '\r') | -(v5[0x26] == '\r');
              v25[7] = -(v5[7] == '\r') | -(v5[-9] == '\r') | -(v5[0x17] == '\r') | -(v5[0x27] == '\r');
              v25[8] = -(v5[8] == '\r') | -(v5[-8] == '\r') | v19[8] | v13[8];
              v25[9] = -(v5[9] == '\r') | -(v5[-7] == '\r') | v19[9] | v13[9];
              v25[10] = -(v5[10] == '\r') | -(v5[-6] == '\r') | v19[10] | v13[10];
              v25[0xb] = -(v5[0xb] == '\r') | -(v5[-5] == '\r') | v19[0xb] | v13[0xb];
              v25[0xc] = -(v5[0xc] == '\r') | -(v5[-4] == '\r') | v19[0xc] | v13[0xc];
              v25[0xd] = -(v5[0xd] == '\r') | -(v5[-3] == '\r') | v19[0xd] | v13[0xd];
              v25[0xe] = -(v5[0xe] == '\r') | -(v5[-2] == '\r') | v19[0xe] | v13[0xe];
              v25[0xf] = -(v5[0xf] == '\r') | -(v5[-1] == '\r') | v19[0xf] | v13[0xf];
              if (SUB168(NEON_umaxp(*(unsigned __int128 *)v25,*(unsigned __int128 *)v25,1),0)) {
                v6 = CONCAT17((char)(unsigned short)(CONCAT17(-(v5[-1] == '\r'),CONCAT16(-(v5[-2] == '\r'),v24)) >> 0x34),CONCAT16((char)(unsigned short)((undefined6)v24 >> 0x24),CONCAT15((char)(unsigned short)((unsigned int)v23 >> 0x14),CONCAT14((char)(v8 >> 4),CONCAT13((char)(CONCAT11(-(v5[-9] == '\r'),-(v5[-10] == '\r')) >> 4),CONCAT12((char)(CONCAT11(-(v5[-0xb] == '\r'),-(v5[-0xc] == '\r')) >> 4),CONCAT11((char)(CONCAT11(-(v5[-0xd] == '\r'),-(v5[-0xe] == '\r')) >> 4),(char)(CONCAT11(-(v5[-0xf] == '\r'),-(v5[-0x10] == '\r')) >> 4)))))))) & 0x8888888888888888;
                if (v6) { // branch-flip
                  v6 >>= 3;
                  v6 = (v6 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v6 & 0xf0f0f0f0f0f0f0f) << 4;
                  v6 = (v6 & 0xff00ff00ff00ff00) >> 8 | (v6 & 0xff00ff00ff00ff) << 8;
                  v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
                  v5 = &v5[((unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 2) - 0x10];
                }
                else {
                  v6 = CONCAT17((char)(unsigned short)(CONCAT17(-(v5[0xf] == '\r'),CONCAT16(-(v5[0xe] == '\r'),v22)) >> 0x34),CONCAT16((char)(unsigned short)((undefined6)v22 >> 0x24),CONCAT15((char)(unsigned short)((unsigned int)v21 >> 0x14),CONCAT14((char)(v20 >> 4),CONCAT13((char)(CONCAT11(-(v5[7] == '\r'),-(v5[6] == '\r')) >> 4),CONCAT12((char)(CONCAT11(-(v5[5] == '\r'),-(v5[4] == '\r')) >> 4),CONCAT11((char)(CONCAT11(-(v5[3] == '\r'),-(v5[2] == '\r')) >> 4),(char)(CONCAT11(-(v5[1] == '\r'),-(*v5 == '\r')) >> 4)))))))) & 0x8888888888888888;
                  if (v6) goto label_10618ccac;
                  v3 = CONCAT11(v19[9],v19[8]);
                  v8 = CONCAT11(v19[0xb],v19[10]);
                  v20 = CONCAT11(v19[0xd],v19[0xc]);
                  v6 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v19,0xe) >> 4),CONCAT16((char)(v20 >> 4),CONCAT15((char)(v8 >> 4),CONCAT14((char)(v3 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v19 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v18 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v17 >> 0x14),(char)(v16 >> 4)))))))) & 0x8888888888888888;
                  if (v6) { // branch-flip
                    v6 >>= 3;
                    v6 = (v6 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v6 & 0xf0f0f0f0f0f0f0f) << 4;
                    v6 = (v6 & 0xff00ff00ff00ff00) >> 8 | (v6 & 0xff00ff00ff00ff) << 8;
                    v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
                    v5 = &v5[((unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 2) + 0x10];
                  }
                  else {
                    v8 = CONCAT11(v13[9],v13[8]);
                    v20 = CONCAT11(v13[0xb],v13[10]);
                    v16 = CONCAT11(v13[0xd],v13[0xc]);
                    v6 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v13,0xe) >> 4),CONCAT16((char)(v16 >> 4),CONCAT15((char)(v20 >> 4),CONCAT14((char)(v8 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v13 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v11 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v10 >> 0x14),(char)(v9 >> 4)))))))) & 0x8888888888888888) >> 3;
                    v6 = (v6 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v6 & 0xf0f0f0f0f0f0f0f) << 4;
                    v6 = (v6 & 0xff00ff00ff00ff00) >> 8 | (v6 & 0xff00ff00ff00ff) << 8;
                    v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
                    v5 = &v5[((unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 2) + 0x20];
                  }
                }
                goto label_10618ccb8;
              }
              v7 = &v5[0x40];
            } while (&v5[0x30] <= &v1[-0x40]);
            v7 = &v5[0x30];
          }
          for (; v7 <= &v1[-0x10]; v7 = &v7[0x10]) {
            v8 = CONCAT11(-(v7[1] == '\r'),-(*v7 == '\r'));
            v10 = CONCAT13(-(v7[3] == '\r'),CONCAT12(-(v7[2] == '\r'),v8));
            v11 = CONCAT15(-(v7[5] == '\r'),CONCAT14(-(v7[4] == '\r'),v10));
            *(unsigned long *)v14 = CONCAT17(-(v7[7] == '\r'),CONCAT16(-(v7[6] == '\r'),v11));
            v14[8] = -(v7[8] == '\r');
            v14[9] = -(v7[9] == '\r');
            v14[10] = -(v7[10] == '\r');
            v14[0xb] = -(v7[0xb] == '\r');
            v14[0xc] = -(v7[0xc] == '\r');
            v14[0xd] = -(v7[0xd] == '\r');
            v14[0xe] = -(v7[0xe] == '\r');
            v14[0xf] = -(v7[0xf] == '\r');
            v20 = CONCAT11(v14[9],v14[8]);
            v16 = CONCAT11(v14[0xb],v14[10]);
            v9 = CONCAT11(v14[0xd],v14[0xc]);
            v6 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v14,0xe) >> 4),CONCAT16((char)(v9 >> 4),CONCAT15((char)(v16 >> 4),CONCAT14((char)(v20 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v14 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v11 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v10 >> 0x14),(char)(v8 >> 4)))))))) & 0x8888888888888888;
            if (v6) {
              v6 >>= 3;
              v6 = (v6 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v6 & 0xf0f0f0f0f0f0f0f) << 4;
              v6 = (v6 & 0xff00ff00ff00ff00) >> 8 | (v6 & 0xff00ff00ff00ff) << 8;
              v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
              v5 = &v7[(unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 2];
              goto label_10618ccb8;
            }
          }
          if (v1 <= v7) break;
          v5 = &a0[(long)&a1[-0x10]];
          v8 = CONCAT11(-(a0[(long)&a1[-0xf]] == '\r'),-(*v5 == '\r'));
          v10 = CONCAT13(-(a0[(long)&a1[-0xd]] == '\r'),CONCAT12(-(a0[(long)&a1[-0xe]] == '\r'),v8));
          v11 = CONCAT15(-(a0[(long)&a1[-0xb]] == '\r'),CONCAT14(-(a0[(long)&a1[-0xc]] == '\r'),v10));
          *(unsigned long *)v15 = CONCAT17(-(a0[(long)&a1[-9]] == '\r'),CONCAT16(-(a0[(long)&a1[-10]] == '\r'),v11));
          v15[8] = -(a0[(long)&a1[-8]] == '\r');
          v15[9] = -(a0[(long)&a1[-7]] == '\r');
          v15[10] = -(a0[(long)&a1[-6]] == '\r');
          v15[0xb] = -(a0[(long)&a1[-5]] == '\r');
          v15[0xc] = -(a0[(long)&a1[-4]] == '\r');
          v15[0xd] = -(a0[(long)&a1[-3]] == '\r');
          v15[0xe] = -(a0[(long)&a1[-2]] == '\r');
          v15[0xf] = -(a0[(long)&a1[-1]] == '\r');
          v20 = CONCAT11(v15[9],v15[8]);
          v16 = CONCAT11(v15[0xb],v15[10]);
          v9 = CONCAT11(v15[0xd],v15[0xc]);
          v6 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v15,0xe) >> 4),CONCAT16((char)(v9 >> 4),CONCAT15((char)(v16 >> 4),CONCAT14((char)(v20 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v15 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v11 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v10 >> 0x14),(char)(v8 >> 4)))))))) & 0x8888888888888888;
          if (!v6) break;
label_10618ccac:
          v6 = (v6 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v6 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
          v6 = (v6 & 0xff00ff00ff00ff00) >> 8 | (v6 & 0xff00ff00ff00ff) << 8;
          v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
          v6 = v6 >> 0x20 | v6 << 0x20;
        }
        v5 = &v5[(unsigned long)LZCOUNT(v6) >> 2];
      }
      else {
        for (v2 = v6 & 3; v2; v2 = v2 - 1) {
          if (*v5 == '\r') goto label_10618ccb8;
          v5 = &v5[1];
        }
        if (v6 - 1 <= 2) break;
        v5 = &v5[3];
        while (v5[-3] != '\r') {
          if (v5[-2] == '\r') {
            v5 = &v5[-2];
            goto label_10618ccb8;
          }
          if (v5[-1] == '\r') {
            v5 = &v5[-1];
            goto label_10618ccb8;
          }
          if (*v5 == '\r') goto label_10618ccb8;
          v7 = &v5[1];
          v5 = &v5[4];
          if (v7 == v1) {
            return (long)a2 - v4;
          }
        }
        v5 = &v5[-3];
      }
label_10618ccb8:
      v7 = &v5[1 - (long)a0];
      if (a1 <= v7) {
        v5 = &v5[1];
        if (v1 <= v5) break;
        goto label_10618cb4c;
      }
      v5 = &v5[1];
      v4 = (unsigned long)(a0[(long)v7] == '\n') + v4;
    } while (v5 < v1);
  }
label_10618cd84:
  return (long)a2 - v4;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::DiffColorScheme>::palette_override
// Address: 0x104a6013c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMse_Cse8sEpx4w0MC_14delta_settingsNtB5_15DiffColorScheme16palette_override(unsigned int *a0,int a1,void *a2,unsigned long a3,void *a4)
{
  long *v1; // x21
  unsigned long v2; // tmp
  long v3; // stack - 0x80 | x8
  unsigned long v4; // x0 | x13 | x26
  void *v5; // x1
  unsigned char v6; // b8 | d8 | h8 | s8 | w8
  unsigned int v7; // w9
  long v8; // x23 | x9
  unsigned long v9; // x10 | x27
  long v10; // x11 | x21
  unsigned long v11; // x12 | x24
  long v12; // x14 | x28
  unsigned __int128 v13; // q0
  unsigned long v14; // d1
  unsigned long v15; // q1
  unsigned long v16; // d2 | d9 | q0
  unsigned char v17; // h9
  unsigned char v18; // s9
  unsigned char v19; // s9
  unsigned char v20; // d9
  unsigned char v21; // d9
  unsigned char v22; // d9
  unsigned char v23; // d9
  long v24; // stack - 0x78 | x9
  
  if (a1) { // branch-flip
    v7 = 0;
    if (((long *)a4)[0x81]) {
      v8 = 0;
      v9 = ((unsigned long *)a4)[0x7f];
      v10 = ((long *)a4)[0x7e];
      v13 = ZEXT816(0x4b4b4b4b4b4b4b4b);
      v11 = v9 & 0x96d6934e0a865f8e;
      v16 = *(unsigned long *)(v10 + v11);
      v4 = CONCAT17(-((char)((unsigned long)v16 >> 0x38) == SUB161(v13,7)),CONCAT16(-((char)((unsigned long)v16 >> 0x30) == SUB161(v13,6)),CONCAT15(-((char)((unsigned long)v16 >> 0x28) == SUB161(v13,5)),CONCAT14(-((char)((unsigned long)v16 >> 0x20) == SUB161(v13,4)),CONCAT13(-((char)((unsigned long)v16 >> 0x18) == SUB161(v13,3)),CONCAT12(-((char)((unsigned long)v16 >> 0x10) == SUB161(v13,2)),CONCAT11(-((char)((unsigned long)v16 >> 8) == SUB161(v13,1)),-((char)v16 == SUB161(v13,0))))))))) & 0x8080808080808080;
label_104a601b4:
      while( true ) {
        if (!v4) goto label_104a601e8;
        v2 = (v4 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v4 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v12 = v10 + (v11 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v9) * -0x20;
        if (*(long *)(v12 + -0x18) == -0x69296cb1f579a072 && *(long *)(v12 + -0x20) == -0x40a64ff8c024039) {
          v1 = *(long **)(v12 + -0x10);
          (**(void **)(*(long *)(v12 + -8) + 0x18))(&v3,v1);
          if (v24 != -0x69296cb1f579a072 || v3 != -0x40a64ff8c024039)
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          if (v1[3]) {
            v4 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECse8sEpx4w0MC_14delta_settings(&v1[4],a2,a3);
            v8 = 0;
            v10 = *v1;
            v11 = v1[1];
            v6 = v4 >> 0x39;
            while( true ) {
              v4 &= v11;
              v16 = *(unsigned long *)(v10 + v4);
              v17 = (unsigned long)v16 >> 8;
              v18 = (unsigned long)v16 >> 0x10;
              v19 = (unsigned long)v16 >> 0x18;
              v20 = (unsigned long)v16 >> 0x20;
              v21 = (unsigned long)v16 >> 0x28;
              v22 = (unsigned long)v16 >> 0x30;
              v23 = (unsigned long)v16 >> 0x38;
              for (v9 = CONCAT17(-(v23 == v6),CONCAT16(-(v22 == v6),CONCAT15(-(v21 == v6),CONCAT14(-(v20 == v6),CONCAT13(-(v19 == v6),CONCAT12(-(v18 == v6),CONCAT11(-(v17 == v6),-((unsigned char)v16 == v6)))))))) & 0x8080808080808080; v9; v9 = v9 - 1 & v9) {
                v2 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
                v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                v12 = v10 + (v4 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v11) * -0x98;
                if ((a3 == *(unsigned long *)(v12 + -0x88)) && (v5 = *(void **)(v12 + -0x90), !memcmp(a2,v5,a3))) {
                  v16 = *(unsigned long *)(v12 + -0x38);
                  v14 = *(unsigned long *)(v12 + -0x30);
                  v15 = *(unsigned long *)(v12 + -0x28);
                  *(unsigned long *)&a0[0x11] = *(unsigned long *)(v12 + -0x40);
                  *(unsigned long *)&a0[0x13] = v16;
                  *(unsigned long *)&a0[0x15] = v14;
                  *(unsigned long *)&a0[0x17] = v15;
                  v16 = *(unsigned long *)(v12 + -0x18);
                  v14 = *(unsigned long *)(v12 + -0x10);
                  v15 = *(unsigned long *)(v12 + -8);
                  *(unsigned long *)&a0[0x19] = *(unsigned long *)(v12 + -0x20);
                  *(unsigned long *)&a0[0x1b] = v16;
                  *(unsigned long *)&a0[0x1d] = v14;
                  *(unsigned long *)&a0[0x1f] = v15;
                  v16 = *(unsigned long *)(v12 + -0x78);
                  v14 = *(unsigned long *)(v12 + -0x70);
                  v15 = *(unsigned long *)(v12 + -0x68);
                  *(unsigned long *)&a0[1] = *(unsigned long *)(v12 + -0x80);
                  *(unsigned long *)&a0[3] = v16;
                  *(unsigned long *)&a0[5] = v14;
                  *(unsigned long *)&a0[7] = v15;
                  v16 = *(unsigned long *)(v12 + -0x58);
                  v14 = *(unsigned long *)(v12 + -0x50);
                  v15 = *(unsigned long *)(v12 + -0x48);
                  *(unsigned long *)&a0[9] = *(unsigned long *)(v12 + -0x60);
                  *(unsigned long *)&a0[0xb] = v16;
                  v7 = 1;
                  *(unsigned long *)&a0[0xd] = v14;
                  *(unsigned long *)&a0[0xf] = v15;
                  goto label_104a60304;
                }
              }
              if (NEON_umaxv(CONCAT17(-(v23 == 0xff),CONCAT16(-(v22 == 0xff),CONCAT15(-(v21 == 0xff),CONCAT14(-(v20 == 0xff),CONCAT13(-(v19 == 0xff),CONCAT12(-(v18 == 0xff),CONCAT11(-(v17 == 0xff),-((unsigned char)v16 == 0xff)))))))),1) & 1) break;
              v8 += 8;
              v4 += v8;
            }
            goto label_104a60300;
          }
          v7 = 0;
          break;
        }
        v4 = v4 - 1 & v4;
      }
    }
  }
  else {
label_104a60300:
    v7 = 0;
  }
label_104a60304:
  *a0 = v7;
  return;
label_104a601e8:
  if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v16 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v16 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v16 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v16 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v16 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v16 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v16 >> 8) == '\xff'),-((char)v16 == '\xff')))))))),1) & 1)) {
    v8 += 8;
    v11 = v11 + v8 & v9;
    v16 = *(unsigned long *)(v10 + v11);
    v4 = CONCAT17(-((char)((unsigned long)v16 >> 0x38) == SUB161(v13,7)),CONCAT16(-((char)((unsigned long)v16 >> 0x30) == SUB161(v13,6)),CONCAT15(-((char)((unsigned long)v16 >> 0x28) == SUB161(v13,5)),CONCAT14(-((char)((unsigned long)v16 >> 0x20) == SUB161(v13,4)),CONCAT13(-((char)((unsigned long)v16 >> 0x18) == SUB161(v13,3)),CONCAT12(-((char)((unsigned long)v16 >> 0x10) == SUB161(v13,2)),CONCAT11(-((char)((unsigned long)v16 >> 8) == SUB161(v13,1)),-((char)v16 == SUB161(v13,0))))))))) & 0x8080808080808080;
    goto label_104a601b4;
  }
  goto label_104a60300;
}

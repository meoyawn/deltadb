// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::diff_stat_colors
// Address: 0x104a5be08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings16diff_stat_colors(unsigned long *a0,void *a1)
{
  long *v1; // x23
  unsigned long v2; // tmp
  long v3; // stack - 0x80 | x8
  long *v4; // x0 | x20
  void *v5; // x1
  unsigned char v6; // b8 | d8 | h8 | s8 | w8
  long v7; // x21 | x24 | x8
  unsigned long *v8; // x8
  unsigned long v9; // x11 | x25 | x9
  unsigned long v10; // x0 | x27 | x9
  long v11; // x10 | x23
  unsigned long v12; // x11 | x12 | x28
  long v13; // x13 | x26 | x9
  unsigned long v14; // x12 | x21
  void *v15; // x22
  unsigned __int128 v16; // q0
  unsigned long v17; // d2 | d9 | q0
  long v18; // stack - 0x78 | x9
  
  v4 = (long *)__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme();
  if (((long *)a1)[0x81]) {
    v7 = 0;
    v9 = ((unsigned long *)a1)[0x7f];
    v11 = ((long *)a1)[0x7e];
    v16 = ZEXT816(0x6363636363636363);
    v12 = v9 & 0xc71ac4e68ddd59f2;
    v17 = *(unsigned long *)(v11 + v12);
    v14 = CONCAT17(-((char)((unsigned long)v17 >> 0x38) == SUB161(v16,7)),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == SUB161(v16,6)),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == SUB161(v16,5)),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == SUB161(v16,4)),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == SUB161(v16,3)),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == SUB161(v16,2)),CONCAT11(-((char)((unsigned long)v17 >> 8) == SUB161(v16,1)),-((char)v17 == SUB161(v16,0))))))))) & 0x8080808080808080;
    while( true ) {
      if (!v14) {
        if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v17 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v17 >> 8) == '\xff'),-((char)v17 == '\xff')))))))),1) & 1)) {
          v7 += 8;
          v12 = v12 + v7 & v9;
          v17 = *(unsigned long *)(v11 + v12);
          v14 = CONCAT17(-((char)((unsigned long)v17 >> 0x38) == SUB161(v16,7)),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == SUB161(v16,6)),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == SUB161(v16,5)),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == SUB161(v16,4)),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == SUB161(v16,3)),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == SUB161(v16,2)),CONCAT11(-((char)((unsigned long)v17 >> 8) == SUB161(v16,1)),-((char)v17 == SUB161(v16,0))))))))) & 0x8080808080808080;
          continue;
        }
        goto label_104a5c10c;
      }
      v10 = (v14 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v14 >> 7 & 0xff00ff00ff00ff) << 8;
      v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((unsigned long)LZCOUNT(v10 >> 0x20 | v10 << 0x20) >> 3) & v9) * -0x20;
      if (*(long *)(v13 + -0x18) == -0x38e53b197222a60e && *(long *)(v13 + -0x20) == -0x2d620ed814110a65) {
        v7 = *(long *)(v13 + -0x10);
        (**(void **)(*(long *)(v13 + -8) + 0x18))(&v3,v7);
        if (v18 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
        }
        v13 = *v4;
        v14 = *(unsigned char *)(v13 + 0xc40);
        v11 = v14 - 0x17;
        if (*(unsigned char *)(v13 + 0xc40) <= 0x17)
          v11 = 0;
        if (v11) { // branch-flip
          if (v11 != 1) { // branch-flip
            v14 = *(unsigned long *)(v13 + 0xc50);
            v15 = (void *)(*(long *)(v13 + 0xc48) + 0x10);
          }
          else {
            v15 = *(void **)(v13 + 0xc48);
            v14 = *(unsigned long *)(v13 + 0xc50);
          }
        }
        else {
          v15 = (void *)(v13 + 0xc41);
        }
        if ((*(char *)(v7 + 0x1d3)) && (((long *)a1)[0x81])) {
          v7 = 0;
          v10 = ((unsigned long *)a1)[0x7f];
          v11 = ((long *)a1)[0x7e];
          v16 = ZEXT816(0x4b4b4b4b4b4b4b4b);
          v9 = v10 & 0x96d6934e0a865f8e;
          v17 = *(unsigned long *)(v11 + v9);
          v12 = CONCAT17(-((char)((unsigned long)v17 >> 0x38) == SUB161(v16,7)),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == SUB161(v16,6)),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == SUB161(v16,5)),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == SUB161(v16,4)),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == SUB161(v16,3)),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == SUB161(v16,2)),CONCAT11(-((char)((unsigned long)v17 >> 8) == SUB161(v16,1)),-((char)v17 == SUB161(v16,0))))))))) & 0x8080808080808080;
          goto label_104a5bfb8;
        }
        goto label_104a5c10c;
      }
      v14 = v14 - 1 & v14;
    }
  }
  goto label_104a5c10c;
label_104a5bfb8:
  if (!v12) {
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v17 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v17 >> 8) == '\xff'),-((char)v17 == '\xff')))))))),1) & 1)) {
      v7 += 8;
      v9 = v9 + v7 & v10;
      v17 = *(unsigned long *)(v11 + v9);
      v12 = CONCAT17(-((char)((unsigned long)v17 >> 0x38) == SUB161(v16,7)),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == SUB161(v16,6)),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == SUB161(v16,5)),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == SUB161(v16,4)),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == SUB161(v16,3)),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == SUB161(v16,2)),CONCAT11(-((char)((unsigned long)v17 >> 8) == SUB161(v16,1)),-((char)v17 == SUB161(v16,0))))))))) & 0x8080808080808080;
      goto label_104a5bfb8;
    }
    goto label_104a5c10c;
  }
  v2 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
  v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
  v13 = v11 + (v9 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v10) * -0x20;
  if (*(long *)(v13 + -0x18) != -0x69296cb1f579a072 || *(long *)(v13 + -0x20) != -0x40a64ff8c024039) {
    v12 = v12 - 1 & v12;
    goto label_104a5bfb8;
  }
  v1 = *(long **)(v13 + -0x10);
  (**(void **)(*(long *)(v13 + -8) + 0x18))(&v3,v1);
  if (v18 != -0x69296cb1f579a072 || v3 != -0x40a64ff8c024039)
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  if (v1[3]) {
    v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECse8sEpx4w0MC_14delta_settings(&v1[4],v15,v14);
    v7 = 0;
    v11 = *v1;
    v9 = v1[1];
    v6 = v10 >> 0x39;
    v10 &= v9;
    v17 = *(unsigned long *)(v11 + v10);
    v12 = CONCAT17(-((unsigned char)((unsigned long)v17 >> 0x38) == v6),CONCAT16(-((unsigned char)((unsigned long)v17 >> 0x30) == v6),CONCAT15(-((unsigned char)((unsigned long)v17 >> 0x28) == v6),CONCAT14(-((unsigned char)((unsigned long)v17 >> 0x20) == v6),CONCAT13(-((unsigned char)((unsigned long)v17 >> 0x18) == v6),CONCAT12(-((unsigned char)((unsigned long)v17 >> 0x10) == v6),CONCAT11(-((unsigned char)((unsigned long)v17 >> 8) == v6),-((unsigned char)v17 == v6)))))))) & 0x8080808080808080;
    goto label_104a5c088;
  }
  goto label_104a5c10c;
label_104a5c088:
  if (v12) {
    v2 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v13 = v11 + (v10 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v9) * -0x98;
    if ((v14 == *(unsigned long *)(v13 + -0x88)) && (v5 = *(void **)(v13 + -0x90), !memcmp(v15,v5,v14))) {
      v17 = *(unsigned long *)(v13 + -0x18);
      *a0 = *(unsigned long *)(v13 + -0x20);
      a0[1] = v17;
      v8 = (unsigned long *)(v13 + -0x10);
      goto label_104a5c120;
    }
    v12 = v12 - 1 & v12;
    goto label_104a5c088;
  }
  if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v17 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v17 >> 8) == '\xff'),-((char)v17 == '\xff')))))))),1) & 1)) {
    v7 += 8;
    v10 = v10 + v7 & v9;
    v17 = *(unsigned long *)(v11 + v10);
    v12 = CONCAT17(-((unsigned char)((unsigned long)v17 >> 0x38) == v6),CONCAT16(-((unsigned char)((unsigned long)v17 >> 0x30) == v6),CONCAT15(-((unsigned char)((unsigned long)v17 >> 0x28) == v6),CONCAT14(-((unsigned char)((unsigned long)v17 >> 0x20) == v6),CONCAT13(-((unsigned char)((unsigned long)v17 >> 0x18) == v6),CONCAT12(-((unsigned char)((unsigned long)v17 >> 0x10) == v6),CONCAT11(-((unsigned char)((unsigned long)v17 >> 8) == v6),-((unsigned char)v17 == v6)))))))) & 0x8080808080808080;
    goto label_104a5c088;
  }
label_104a5c10c:
  v7 = *v4;
  v17 = *(unsigned long *)(v7 + 0x2b0);
  *a0 = *(unsigned long *)(v7 + 0x2a8);
  a0[1] = v17;
  v8 = (unsigned long *)(v7 + 0x128);
label_104a5c120:
  v17 = v8[1];
  a0[2] = *v8;
  a0[3] = v17;
  return;
}

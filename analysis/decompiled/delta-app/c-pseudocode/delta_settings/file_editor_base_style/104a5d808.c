// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::file_editor_base_style
// Address: 0x104a5d808; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings22file_editor_base_style(char (*a0)[16],unsigned char a1,void *a2) // return-dupe
{
  unsigned long v1; // x12
  unsigned long v2; // tmp
  char v3 [16]; // q1 | stack - 0x158 | stack - 0x160
  long v4; // stack - 0x160 | x8
  long *v5 [2]; // stack - 0x100 | x8
  long *v6 [3]; // stack - 0xf0 | x8
  char v7 [16]; // d0 | q0 | stack - 0x90
  char (*v8)[16]; // x0 | x22
  long v9; // tmp_ldxn | x22 | x23 | x8
  unsigned long v10; // x9
  long v11; // x10
  unsigned long v12; // x11
  long v13; // x13
  unsigned long v14; // x24
  unsigned long v15; // d0 | q0
  char v16 [16]; // d0 | q0
  char v17 [16]; // d2 | q0 | q2
  char v18 [16]; // d2 | q0 | q2
  char v19 [16]; // d2 | q0 | q2 | x1:x0
  char v20 [16]; // d2 | q2
  float v21; // s0 | s1 | stack - 0x170
  long v22; // stack - 0x158 | x9
  char v23 [16]; // q0 | stack - 0x150
  char v24 [16]; // q2 | stack - 0x140
  unsigned long v25; // d0 | stack - 0x120
  unsigned long v26; // q0 | stack - 0x118
  unsigned long v27; // stack - 0x110 | x8
  unsigned char v28; // stack - 0x108 | w8
  unsigned long v29; // stack - 0xd8 | x8
  unsigned long v30; // d0 | stack - 0xd0
  unsigned long v31; // q0 | stack - 0xc8
  unsigned int v32; // stack - 0xc0 | w8
  unsigned long v33; // d0 | stack - 0xbc
  unsigned int v34; // stack - 0xb4
  unsigned int v35; // stack - 0xb0
  unsigned int v36; // stack - 0xac
  unsigned long v37; // q0 | stack - 0xa8
  unsigned int v38; // s0 | stack - 0xa0
  char v39; // stack - 0x9b | w8
  char v40; // stack - 0x9a | w8
  unsigned long v41; // stack - 0x80 | x8
  
  v14 = 0xc71ac4e68ddd59f2;
  *(unsigned __int128 *)v19 = __RNvNtCsl6pDUPZQ0oq_5theme23theme_settings_provider14theme_settings(a2);
  if (((long *)a2)[0x81]) {
    v9 = 0;
    v10 = ((unsigned long *)a2)[0x7f];
    v11 = ((long *)a2)[0x7e];
    *(unsigned __int128 *)v17 = ZEXT816(0x6363636363636363);
    v12 = v10 & 0xc71ac4e68ddd59f2;
    *(unsigned long *)v18 = *(unsigned long *)(v11 + v12);
    *(unsigned long *)&v18[8] = 0;
    v1 = CONCAT17(-((char)(*(unsigned long *)v18 >> 0x38) == SUB161(*(unsigned __int128 *)v17,7)),CONCAT16(-((char)(*(unsigned long *)v18 >> 0x30) == SUB161(*(unsigned __int128 *)v17,6)),CONCAT15(-((char)(*(unsigned long *)v18 >> 0x28) == SUB161(*(unsigned __int128 *)v17,5)),CONCAT14(-((char)(*(unsigned long *)v18 >> 0x20) == SUB161(*(unsigned __int128 *)v17,4)),CONCAT13(-((char)(*(unsigned long *)v18 >> 0x18) == SUB161(*(unsigned __int128 *)v17,3)),CONCAT12(-((char)(*(unsigned long *)v18 >> 0x10) == SUB161(*(unsigned __int128 *)v17,2)),CONCAT11(-((char)(*(unsigned long *)v18 >> 8) == SUB161(*(unsigned __int128 *)v17,1)),-((char)*(unsigned long *)v18 == SUB161(*(unsigned __int128 *)v17,0))))))))) & 0x8080808080808080;
    while( true ) {
      if (!v1) {
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v18,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v18,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v18,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v18,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v18,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v18,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v18,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v18,0) == '\xff')))))))),1) & 1)) {
          v9 += 8;
          v12 = v12 + v9 & v10;
          *(unsigned long *)v18 = *(unsigned long *)(v11 + v12);
          *(unsigned long *)&v18[8] = 0;
          v1 = CONCAT17(-((char)(*(unsigned long *)v18 >> 0x38) == SUB161(*(unsigned __int128 *)v17,7)),CONCAT16(-((char)(*(unsigned long *)v18 >> 0x30) == SUB161(*(unsigned __int128 *)v17,6)),CONCAT15(-((char)(*(unsigned long *)v18 >> 0x28) == SUB161(*(unsigned __int128 *)v17,5)),CONCAT14(-((char)(*(unsigned long *)v18 >> 0x20) == SUB161(*(unsigned __int128 *)v17,4)),CONCAT13(-((char)(*(unsigned long *)v18 >> 0x18) == SUB161(*(unsigned __int128 *)v17,3)),CONCAT12(-((char)(*(unsigned long *)v18 >> 0x10) == SUB161(*(unsigned __int128 *)v17,2)),CONCAT11(-((char)(*(unsigned long *)v18 >> 8) == SUB161(*(unsigned __int128 *)v17,1)),-((char)*(unsigned long *)v18 == SUB161(*(unsigned __int128 *)v17,0))))))))) & 0x8080808080808080;
          continue;
        }
        v9 = 0;
        goto label_104a5d980;
      }
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v10) * -0x20;
      if (*(long *)(v13 + -0x18) == -0x38e53b197222a60e && *(long *)(v13 + -0x20) == -0x2d620ed814110a65) {
        v9 = *(long *)(v13 + -0x10);
        (**(void **)(*(long *)(v13 + -8) + 0x18))(&v4,v9);
        if (v22 != -0x38e53b197222a60e || v4 != -0x2d620ed814110a65) goto label_104a5de08;
        goto label_104a5d980;
      }
      v1 = v1 - 1 & v1;
    }
  }
  v9 = 0;
label_104a5d980:
  if (!(a1 & 1)) {
    if (v9) { // branch-flip
      v15 = NEON_ucvtf(NEON_umin(NEON_umax(CONCAT44(*(unsigned int *)(v9 + 0x1bc),*(unsigned int *)(v9 + 0x1c4)),0x600000006,4),0x6400000064,4),4);
      v21 = (float)v15 / (float)((unsigned long)v15 >> 0x20);
    }
    else {
      v21 = 0.9375;
    }
    v8 = (char (*)[16])(**(void **)(SUB168(*(unsigned __int128 *)v19,8) + 0x20))(SUB168(*(unsigned __int128 *)v19,0),a2);
    if ((*v8)[0] == '\x19') goto label_104a5de20;
    *(unsigned __int128 *)v7 = *v8;
    v41 = *(unsigned long *)v8[1];
    if (!((long *)a2)[0x81]) goto label_104a5dc94;
    goto label_104a5dbb8;
  }
  if (v9) { // branch-flip
    v15 = NEON_ucvtf(NEON_umin(NEON_umax(*(unsigned long *)(v9 + 0x1bc),0x600000006,4),0x6400000064,4),4);
    v21 = (float)((unsigned long)v15 >> 0x20) / (float)v15;
    v9 = ((long *)a2)[0x81];
  }
  else {
    v21 = 0.9375;
    v9 = ((long *)a2)[0x81];
  }
  if (v9) {
    v9 = 0;
    v10 = ((unsigned long *)a2)[0x7f];
    v11 = ((long *)a2)[0x7e];
    *(unsigned __int128 *)v18 = ZEXT816(0x7e7e7e7e7e7e7e7e);
    v12 = v10 & 0xfd395474feef476b;
    *(unsigned long *)v17 = *(unsigned long *)(v11 + v12);
    *(unsigned long *)&v17[8] = 0;
    v1 = CONCAT17(-((char)(*(unsigned long *)v17 >> 0x38) == SUB161(*(unsigned __int128 *)v18,7)),CONCAT16(-((char)(*(unsigned long *)v17 >> 0x30) == SUB161(*(unsigned __int128 *)v18,6)),CONCAT15(-((char)(*(unsigned long *)v17 >> 0x28) == SUB161(*(unsigned __int128 *)v18,5)),CONCAT14(-((char)(*(unsigned long *)v17 >> 0x20) == SUB161(*(unsigned __int128 *)v18,4)),CONCAT13(-((char)(*(unsigned long *)v17 >> 0x18) == SUB161(*(unsigned __int128 *)v18,3)),CONCAT12(-((char)(*(unsigned long *)v17 >> 0x10) == SUB161(*(unsigned __int128 *)v18,2)),CONCAT11(-((char)(*(unsigned long *)v17 >> 8) == SUB161(*(unsigned __int128 *)v18,1)),-((char)*(unsigned long *)v17 == SUB161(*(unsigned __int128 *)v18,0))))))))) & 0x8080808080808080;
label_104a5da0c:
    if (v1) {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v10) * -0x20;
      if (*(long *)(v13 + -0x18) == -0x2c6ab8b0110b895 && *(long *)(v13 + -0x20) == -0x4a972f88a701e5d8) {
        v8 = *(char (**)[16])(v13 + -0x10);
        (**(void **)(*(long *)(v13 + -8) + 0x18))(&v4,v8);
        if (v22 != -0x2c6ab8b0110b895 || v4 != -0x4a972f88a701e5d8) goto label_104a5de08;
        goto label_104a5daac;
      }
      v1 = v1 - 1 & v1;
      goto label_104a5da0c;
    }
    if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v17,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v17,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v17,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v17,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v17,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v17,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v17,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v17,0) == '\xff')))))))),1) & 1)) {
      v9 += 8;
      v12 = v12 + v9 & v10;
      *(unsigned long *)v17 = *(unsigned long *)(v11 + v12);
      *(unsigned long *)&v17[8] = 0;
      v1 = CONCAT17(-((char)(*(unsigned long *)v17 >> 0x38) == SUB161(*(unsigned __int128 *)v18,7)),CONCAT16(-((char)(*(unsigned long *)v17 >> 0x30) == SUB161(*(unsigned __int128 *)v18,6)),CONCAT15(-((char)(*(unsigned long *)v17 >> 0x28) == SUB161(*(unsigned __int128 *)v18,5)),CONCAT14(-((char)(*(unsigned long *)v17 >> 0x20) == SUB161(*(unsigned __int128 *)v18,4)),CONCAT13(-((char)(*(unsigned long *)v17 >> 0x18) == SUB161(*(unsigned __int128 *)v18,3)),CONCAT12(-((char)(*(unsigned long *)v17 >> 0x10) == SUB161(*(unsigned __int128 *)v18,2)),CONCAT11(-((char)(*(unsigned long *)v17 >> 8) == SUB161(*(unsigned __int128 *)v18,1)),-((char)*(unsigned long *)v17 == SUB161(*(unsigned __int128 *)v18,0))))))))) & 0x8080808080808080;
      goto label_104a5da0c;
    }
  }
  v8 = (char (*)[16])(**(void **)(SUB168(*(unsigned __int128 *)v19,8) + 0x18))(SUB168(*(unsigned __int128 *)v19,0),a2);
label_104a5daac:
  if ((*v8)[0] != '\x19') { // branch-flip
    *(unsigned __int128 *)v7 = *v8;
    v41 = *(unsigned long *)v8[1];
    v9 = ((long *)a2)[0x81];
  }
  else {
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v7,v8);
    v9 = ((long *)a2)[0x81];
  }
  if (!v9) goto label_104a5dc94;
  v9 = 0;
  v10 = ((unsigned long *)a2)[0x7f];
  v11 = ((long *)a2)[0x7e];
  *(unsigned __int128 *)v18 = ZEXT816(0x6363636363636363);
  v12 = v10 & 0xc71ac4e68ddd59f2;
  *(unsigned long *)v19 = *(unsigned long *)(v11 + v12);
  *(unsigned long *)&v19[8] = 0;
  v1 = CONCAT17(-((char)(*(unsigned long *)v19 >> 0x38) == SUB161(*(unsigned __int128 *)v18,7)),CONCAT16(-((char)(*(unsigned long *)v19 >> 0x30) == SUB161(*(unsigned __int128 *)v18,6)),CONCAT15(-((char)(*(unsigned long *)v19 >> 0x28) == SUB161(*(unsigned __int128 *)v18,5)),CONCAT14(-((char)(*(unsigned long *)v19 >> 0x20) == SUB161(*(unsigned __int128 *)v18,4)),CONCAT13(-((char)(*(unsigned long *)v19 >> 0x18) == SUB161(*(unsigned __int128 *)v18,3)),CONCAT12(-((char)(*(unsigned long *)v19 >> 0x10) == SUB161(*(unsigned __int128 *)v18,2)),CONCAT11(-((char)(*(unsigned long *)v19 >> 8) == SUB161(*(unsigned __int128 *)v18,1)),-((char)*(unsigned long *)v19 == SUB161(*(unsigned __int128 *)v18,0))))))))) & 0x8080808080808080;
  while( true ) {
    while (!v1) {
      if (NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v19,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v19,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v19,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v19,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v19,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v19,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v19,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v19,0) == '\xff')))))))),1) & 1) goto label_104a5dc94;
      v9 += 8;
      v14 = v12 + v9;
      v12 = v14 & v10;
      *(unsigned long *)v19 = *(unsigned long *)(v11 + v12);
      *(unsigned long *)&v19[8] = 0;
      v1 = CONCAT17(-((char)(*(unsigned long *)v19 >> 0x38) == SUB161(*(unsigned __int128 *)v18,7)),CONCAT16(-((char)(*(unsigned long *)v19 >> 0x30) == SUB161(*(unsigned __int128 *)v18,6)),CONCAT15(-((char)(*(unsigned long *)v19 >> 0x28) == SUB161(*(unsigned __int128 *)v18,5)),CONCAT14(-((char)(*(unsigned long *)v19 >> 0x20) == SUB161(*(unsigned __int128 *)v18,4)),CONCAT13(-((char)(*(unsigned long *)v19 >> 0x18) == SUB161(*(unsigned __int128 *)v18,3)),CONCAT12(-((char)(*(unsigned long *)v19 >> 0x10) == SUB161(*(unsigned __int128 *)v18,2)),CONCAT11(-((char)(*(unsigned long *)v19 >> 8) == SUB161(*(unsigned __int128 *)v18,1)),-((char)*(unsigned long *)v19 == SUB161(*(unsigned __int128 *)v18,0))))))))) & 0x8080808080808080;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v13 = v11 + (v12 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v10) * -0x20;
    if (*(long *)(v13 + -0x18) == -0x38e53b197222a60e && *(long *)(v13 + -0x20) == -0x2d620ed814110a65) break;
    v1 = v1 - 1 & v1;
  }
label_104a5dc68:
  v9 = *(long *)(v13 + -0x10);
  (**(void **)(*(long *)(v13 + -8) + 0x18))(&v4,v9);
  if (v22 != -0x38e53b197222a60e || v4 != -0x2d620ed814110a65) { // branch-flip
label_104a5de08:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
    do {
      v8 = (char (*)[16])__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
label_104a5de20:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v7,v8);
      if (((long *)a2)[0x81]) {
label_104a5dbb8:
        v9 = 0;
        v10 = ((unsigned long *)a2)[0x7f];
        v11 = ((long *)a2)[0x7e];
        *(unsigned __int128 *)v19 = ZEXT816(0x6363636363636363);
        v12 = v14 & v10;
        *(unsigned long *)v20 = *(unsigned long *)(v11 + v12);
        *(unsigned long *)&v20[8] = 0;
        v1 = CONCAT17(-((char)(*(unsigned long *)v20 >> 0x38) == SUB161(*(unsigned __int128 *)v19,7)),CONCAT16(-((char)(*(unsigned long *)v20 >> 0x30) == SUB161(*(unsigned __int128 *)v19,6)),CONCAT15(-((char)(*(unsigned long *)v20 >> 0x28) == SUB161(*(unsigned __int128 *)v19,5)),CONCAT14(-((char)(*(unsigned long *)v20 >> 0x20) == SUB161(*(unsigned __int128 *)v19,4)),CONCAT13(-((char)(*(unsigned long *)v20 >> 0x18) == SUB161(*(unsigned __int128 *)v19,3)),CONCAT12(-((char)(*(unsigned long *)v20 >> 0x10) == SUB161(*(unsigned __int128 *)v19,2)),CONCAT11(-((char)(*(unsigned long *)v20 >> 8) == SUB161(*(unsigned __int128 *)v19,1)),-((char)*(unsigned long *)v20 == SUB161(*(unsigned __int128 *)v19,0))))))))) & 0x8080808080808080;
label_104a5dc00:
        if (v1) {
          v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
          v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
          v13 = v11 + (v12 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v10) * -0x20;
          if (*(long *)(v13 + -0x18) == -0x38e53b197222a60e && *(long *)(v13 + -0x20) == -0x2d620ed814110a65) goto label_104a5dc68;
          v1 = v1 - 1 & v1;
          goto label_104a5dc00;
        }
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v20,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v20,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v20,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v20,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v20,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v20,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v20,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v20,0) == '\xff')))))))),1) & 1)) {
          v9 += 8;
          v14 = v12 + v9;
          v12 = v14 & v10;
          *(unsigned long *)v20 = *(unsigned long *)(v11 + v12);
          *(unsigned long *)&v20[8] = 0;
          v1 = CONCAT17(-((char)(*(unsigned long *)v20 >> 0x38) == SUB161(*(unsigned __int128 *)v19,7)),CONCAT16(-((char)(*(unsigned long *)v20 >> 0x30) == SUB161(*(unsigned __int128 *)v19,6)),CONCAT15(-((char)(*(unsigned long *)v20 >> 0x28) == SUB161(*(unsigned __int128 *)v19,5)),CONCAT14(-((char)(*(unsigned long *)v20 >> 0x20) == SUB161(*(unsigned __int128 *)v19,4)),CONCAT13(-((char)(*(unsigned long *)v20 >> 0x18) == SUB161(*(unsigned __int128 *)v19,3)),CONCAT12(-((char)(*(unsigned long *)v20 >> 0x10) == SUB161(*(unsigned __int128 *)v19,2)),CONCAT11(-((char)(*(unsigned long *)v20 >> 8) == SUB161(*(unsigned __int128 *)v19,1)),-((char)*(unsigned long *)v20 == SUB161(*(unsigned __int128 *)v19,0))))))))) & 0x8080808080808080;
          goto label_104a5dc00;
        }
      }
label_104a5dc94:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
    } while (!v8);
    *(unsigned long *)&v16[8] = 1;
    *(unsigned long *)v16 = 1;
    *v8 = *(unsigned __int128 *)v16;
    *(unsigned long *)v8[1] = 0;
    *(unsigned long *)&v8[1][8] = 8;
    *(unsigned long *)v8[2] = 0;
  }
  else {
    if (*(unsigned char *)(v9 + 0x1ca) & 1) goto label_104a5dc94;
    v8 = (char (*)[16])__RNvMNtNtCsknDSj2gI8Pz_4gpui11text_system13font_featuresNtB2_12FontFeatures17disable_ligatures();
  }
  v9 = *(long *)__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a2);
  v15 = *(unsigned long *)(v9 + 0x4b4);
  *(unsigned long *)&a0[7][8] = *(unsigned long *)(v9 + 0x4ac);
  *(unsigned long *)a0[8] = v15;
  __RNvXs2_NtCsknDSj2gI8Pz_4gpui5styleNtB5_9TextStyleNtNtCs8Mbv00yxnRz_4core7default7Default7default(&v4);
  *(unsigned long *)&a0[5][8] = *(unsigned long *)v7;
  *(unsigned long *)a0[6] = *(unsigned long *)&v7[8];
  *(unsigned long *)&a0[6][8] = v41;
  *(char (**)[16])a0[7] = v8;
  *(unsigned long *)&a0[8][8] = v29;
  *(unsigned int *)a0[3] = 1;
  *(float *)&a0[3][4] = v21;
  *(unsigned int *)&a0[3][8] = 1;
  *(float *)&a0[3][0xc] = v21 * 1.4;
  *(unsigned int *)a0[0xc] = v38;
  a0[0xc][5] = v39;
  *(unsigned long *)a0[9] = v30;
  *(unsigned long *)&a0[9][8] = v31;
  *(unsigned int *)a0[10] = v32;
  *(unsigned long *)&a0[10][4] = v33;
  *(unsigned long *)&a0[10][0xc] = CONCAT44(v35,v34);
  *(unsigned long *)a0[0xb] = CONCAT44(v36,v35);
  *(unsigned long *)&a0[0xb][8] = v37;
  *(unsigned long *)a0[4] = v25;
  *(unsigned long *)&a0[4][8] = v26;
  *(unsigned long *)a0[5] = v27;
  a0[0xc][4] = a1 ^ 1;
  a0[0xc][6] = v40;
  *(unsigned long *)&v3[8] = v22;
  *(unsigned long *)v3 = v4;
  a0[1] = *(unsigned __int128 *)v23;
  a0[2] = *(unsigned __int128 *)v24;
  *a0 = *(unsigned __int128 *)v3;
  if (0x19 <= v28) {
    v9 = *v5[0];
    *v5[0] = v9 + -1;
    LORelease();
    if (v9 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v5);
    }
  }
  v9 = *v6[0];
  *v6[0] = v9 + -1;
  LORelease();
  if (v9 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtB7_3vec3VecTNtNtB7_6string6StringmEEE9drop_slowCsknDSj2gI8Pz_4gpui(v6);
    return;
  }
  return;
}

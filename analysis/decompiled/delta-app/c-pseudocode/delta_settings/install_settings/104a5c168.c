// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::install_settings
// Address: 0x104a5c168; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings16install_settings(void *a0,void *a1)
{
  unsigned long v1; // x12
  char *v2; // stack - 0x4b0 | x0 | x8 | x9
  unsigned long v3; // tmp
  unsigned long v4 [25]; // stack - 0x580
  unsigned char v5; // stack - 0x2d0 | w20
  long *v6; // stack - 0x300 | x8
  unsigned long *v7; // x0
  long v8; // tmp_ldxn | x20 | x8
  unsigned long v9; // x9
  long v10; // x10
  unsigned long v11; // x11
  long v12; // x13
  unsigned char v13; // stack - 0x2d0 | stack - 0x308 | w20
  char v14 [16]; // d0 | q0
  unsigned long v15; // d2 | stack - 0x4a8 | x1 | x10
  long v16; // stack - 0x4b8 | x8
  char *v17; // stack - 0x4b0 | x9
  unsigned long v18; // stack - 0x4a8 | x10
  unsigned char v19; // stack - 0x2d0 | stack - 0x308 | w20 | w8
  undefined7 v20; // stack - 0x307
  char v21; // stack - 0x2c0 | stack - 0x2e1 | stack - 0x2f8
  undefined7 v22; // stack - 0x2bf | stack - 0x2e0 | stack - 0x2f7
  unsigned long v23; // d0 | stack - 0x2f0
  undefined7 v24; // stack - 0x2c7 | stack - 0x2e8
  char v25; // stack - 0x2c0 | stack - 0x2e1
  undefined7 v26; // stack - 0x2bf | stack - 0x2e0
  undefined7 v27; // stack - 0x2cf
  char v28; // stack - 0x2c8
  undefined7 v29; // stack - 0x2c7
  char v30; // stack - 0x2c0
  undefined7 v31; // stack - 0x2bf
  char (*v32)[16]; // stack - 0x2b8 | x0
  unsigned long v33; // stack - 0x2b0
  unsigned int v34; // stack - 0x2a8
  char v35; // stack - 0x2a4
  
  v4[0] = 0;
  memcpy(v4,a0,0x290);
  if (((long *)a1)[0x81]) {
    v8 = 0;
    v9 = ((unsigned long *)a1)[0x7f];
    v10 = ((long *)a1)[0x7e];
    *(unsigned __int128 *)v14 = ZEXT816(0x6363636363636363);
    v11 = v9 & 0xc71ac4e68ddd59f2;
    v15 = *(unsigned long *)(v10 + v11);
    v1 = CONCAT17(-((char)((unsigned long)v15 >> 0x38) == SUB161(*(unsigned __int128 *)v14,7)),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == SUB161(*(unsigned __int128 *)v14,6)),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == SUB161(*(unsigned __int128 *)v14,5)),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == SUB161(*(unsigned __int128 *)v14,4)),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == SUB161(*(unsigned __int128 *)v14,3)),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == SUB161(*(unsigned __int128 *)v14,2)),CONCAT11(-((char)((unsigned long)v15 >> 8) == SUB161(*(unsigned __int128 *)v14,1)),-((char)v15 == SUB161(*(unsigned __int128 *)v14,0))))))))) & 0x8080808080808080;
label_104a5c1ec:
    if (!v1) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
        v8 += 8;
        v11 = v11 + v8 & v9;
        v15 = *(unsigned long *)(v10 + v11);
        v1 = CONCAT17(-((char)((unsigned long)v15 >> 0x38) == SUB161(*(unsigned __int128 *)v14,7)),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == SUB161(*(unsigned __int128 *)v14,6)),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == SUB161(*(unsigned __int128 *)v14,5)),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == SUB161(*(unsigned __int128 *)v14,4)),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == SUB161(*(unsigned __int128 *)v14,3)),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == SUB161(*(unsigned __int128 *)v14,2)),CONCAT11(-((char)((unsigned long)v15 >> 8) == SUB161(*(unsigned __int128 *)v14,1)),-((char)v15 == SUB161(*(unsigned __int128 *)v14,0))))))))) & 0x8080808080808080;
        goto label_104a5c1ec;
      }
      goto label_104a5c288;
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v12 = v10 + (v11 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v9) * -0x20;
    if (*(long *)(v12 + -0x18) != -0x38e53b197222a60e || *(long *)(v12 + -0x20) != -0x2d620ed814110a65) {
      v1 = v1 - 1 & v1;
      goto label_104a5c1ec;
    }
    v8 = *(long *)(v12 + -0x10);
    (**(void **)(*(long *)(v12 + -8) + 0x18))(&v5,v8);
    if (CONCAT71(v29,v28) != -0x38e53b197222a60e || CONCAT71(v27,v5) != -0x2d620ed814110a65) goto label_104a5c3d4;
    if (*(char *)(v8 + 0x278) != '\xff') {
      v7 = (unsigned long *)(v8 + 0x278);
      if (*(char *)(v8 + 0x278) == '\x19') goto label_104a5c3e0;
      v27 = (undefined7)((unsigned long)*v7 >> 8);
      v5 = (unsigned char)*v7;
      v29 = (undefined7)((unsigned long)*(unsigned long *)(v8 + 0x280) >> 8);
      v28 = (char)*(unsigned long *)(v8 + 0x280);
      v31 = (undefined7)((unsigned long)*(unsigned long *)(v8 + 0x288) >> 8);
      v30 = (char)*(unsigned long *)(v8 + 0x288);
      goto label_104a5c37c;
    }
  }
label_104a5c288:
  v13 = 0xff;
  if (v19 != 0xff && 0x18 < v19) goto label_104a5c3a0;
  while( true ) {
    v6 = (long *)CONCAT71(v24,(char)((unsigned long)v23 >> 0x38));
    v20 = (undefined7)v23;
    v22 = v26;
    v21 = v25;
    v15 = 0xd;
    if (v16 != -1)
      v15 = v18;
    v2 = "IBM Plex Sanssettings persistence is unavailable";
    if (v16 != -1)
      v2 = v17;
    v19 = v13;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v5,v2,v15);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
    if (v32) break;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
label_104a5c3d4:
    v7 = (unsigned long *)__RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
label_104a5c3e0:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&v5,v7);
label_104a5c37c:
    v23 = CONCAT17(v28,v27);
    v24 = v29;
    v26 = v31;
    v25 = v30;
    v13 = v5;
    if (v19 != 0xff && 0x19 <= v19) {
label_104a5c3a0:
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
      if (v8 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v6);
      }
    }
  }
  *(unsigned long *)&v14[8] = 1;
  *(unsigned long *)v14 = 1;
  *v32 = *(unsigned __int128 *)v14;
  *(unsigned long *)v32[1] = 0;
  *(unsigned long *)&v32[1][8] = 8;
  *(unsigned long *)v32[2] = 0;
  v33 = 0;
  v34 = 0x43c80000;
  v35 = 0;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings16AppliedProseFontEBS_(a1,&v5);
  memcpy(&v5,v4,0x290);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings8SettingsEBS_(a1,&v5);
  return;
}

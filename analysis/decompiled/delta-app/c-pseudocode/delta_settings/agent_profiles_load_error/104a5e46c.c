// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::agent_profiles_load_error
// Address: 0x104a5e46c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings25agent_profiles_load_error(long *a0,void *a1)
{
  unsigned long v1; // x12
  long *v2; // stack - 0xf0 | x20 | x21
  unsigned long v3; // tmp
  long *v4; // stack - 0xf0 | x21 | x8
  long v5; // stack - 0xa0 | x8
  long v6; // stack - 0x60 | x22
  char v7; // stack - 0x41
  int v8; // w0
  long v9; // d0 | stack - 0x100 | stack - 0x58 | x1 | x21 | x8
  unsigned long v10; // x9
  long v11; // q0 | stack - 0x50 | stack - 0xf8 | x10 | x8
  unsigned long v12; // x11
  long v13; // stack - 0x60 | x13 | x22
  unsigned __int128 v14; // q0
  unsigned long v15; // d2
  long v16; // d0 | stack - 0xa0 | stack - 0xe8 | x9
  unsigned long v17; // q0 | stack - 0x98 | stack - 0xe0
  long v18; // stack - 0xd8 | x9
  long v19; // stack - 0xd0 | x9
  long v20; // stack - 0x98 | x9
  long v21; // d0 | stack - 0x100 | stack - 0x58
  long v22; // q0 | stack - 0x50 | stack - 0xf8
  
  if (((long *)a1)[0x81]) {
    v9 = 0;
    v10 = ((unsigned long *)a1)[0x7f];
    v11 = ((long *)a1)[0x7e];
    v14 = ZEXT816(0x6363636363636363);
    v12 = v10 & 0xc71ac4e68ddd59f2;
    v15 = *(unsigned long *)(v11 + v12);
    v1 = CONCAT17(-((char)((unsigned long)v15 >> 0x38) == SUB161(v14,7)),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == SUB161(v14,6)),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == SUB161(v14,5)),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == SUB161(v14,4)),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == SUB161(v14,3)),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == SUB161(v14,2)),CONCAT11(-((char)((unsigned long)v15 >> 8) == SUB161(v14,1)),-((char)v15 == SUB161(v14,0))))))))) & 0x8080808080808080;
label_104a5e4dc:
    if (v1) {
      v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v10) * -0x20;
      if (*(long *)(v13 + -0x18) == -0x38e53b197222a60e && *(long *)(v13 + -0x20) == -0x2d620ed814110a65) {
        v9 = *(long *)(v13 + -0x10);
        (**(void **)(*(long *)(v13 + -8) + 0x18))(&v5,v9);
        if (v20 != -0x38e53b197222a60e || v5 != -0x2d620ed814110a65) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&v7,0x109875458,0x109875508); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&v4,v9 + 0x198);
        v2 = v4;
        goto label_104a5e554;
      }
      v1 = v1 - 1 & v1;
      goto label_104a5e4dc;
    }
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v15 = *(unsigned long *)(v11 + v12);
      v1 = CONCAT17(-((char)((unsigned long)v15 >> 0x38) == SUB161(v14,7)),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == SUB161(v14,6)),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == SUB161(v14,5)),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == SUB161(v14,4)),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == SUB161(v14,3)),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == SUB161(v14,2)),CONCAT11(-((char)((unsigned long)v15 >> 8) == SUB161(v14,1)),-((char)v15 == SUB161(v14,0))))))))) & 0x8080808080808080;
      goto label_104a5e4dc;
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&v4);
  v2 = v4;
label_104a5e554:
  if (v2 != (long *)0xffffffffffffffff) { // branch-flip
    v4 = v2;
    if (v19) {
      v11 = v19 * 8 + 8;
      v9 = v19 + v11 + 9;
      if (v9)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18 - v11,v9,8);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&v4);
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,(long)v2 * 0xf0,8);
  }
  else {
    v4 = &v6;
    v6 = 0;
    v21 = 1;
    v22 = 0;
    v17 = 0x60000020;
    v16 = 0x1098754d8;
    v8 = __RNvXs1q_CshTRkAf01xzq_14agent_profilesNtB6_20ProfileSettingsErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v5,&v4);
    v11 = v22;
    v9 = v21;
    if (v8) {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&v7,0x109875458,0x109875508);
    }
    v13 = v6;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&v5);
    if (v13 != -1) {
      *a0 = v13;
      a0[1] = v9;
      a0[2] = v11;
      return;
    }
  }
  if (((long *)a1)[0x81]) {
    v9 = 0;
    v10 = ((unsigned long *)a1)[0x7f];
    v11 = ((long *)a1)[0x7e];
    v14 = ZEXT816(0x6e6e6e6e6e6e6e6e);
    v12 = v10 & 0xdc302396a8f106eb;
    v15 = *(unsigned long *)(v11 + v12);
    v1 = CONCAT17(-((char)((unsigned long)v15 >> 0x38) == SUB161(v14,7)),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == SUB161(v14,6)),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == SUB161(v14,5)),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == SUB161(v14,4)),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == SUB161(v14,3)),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == SUB161(v14,2)),CONCAT11(-((char)((unsigned long)v15 >> 8) == SUB161(v14,1)),-((char)v15 == SUB161(v14,0))))))))) & 0x8080808080808080;
label_104a5e6cc:
    if (v1) {
      v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v10) * -0x20;
      if (*(long *)(v13 + -0x18) == -0x23cfdc69570ef915 && *(long *)(v13 + -0x20) == 0xf31ebd8273f576b) {
        v2 = *(long **)(v13 + -0x10);
        (**(void **)(*(long *)(v13 + -8) + 0x18))(&v4,v2);
        if (v16 != -0x23cfdc69570ef915 || v4 != (long *)0xf31ebd8273f576b) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&v7,0x109875458,0x109875508);
        }
        v9 = *v2;
        if (v9 != -1) {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v2);
          return;
        }
        goto label_104a5e738;
      }
      v1 = v1 - 1 & v1;
      goto label_104a5e6cc;
    }
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v15 = *(unsigned long *)(v11 + v12);
      v1 = CONCAT17(-((char)((unsigned long)v15 >> 0x38) == SUB161(v14,7)),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == SUB161(v14,6)),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == SUB161(v14,5)),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == SUB161(v14,4)),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == SUB161(v14,3)),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == SUB161(v14,2)),CONCAT11(-((char)((unsigned long)v15 >> 8) == SUB161(v14,1)),-((char)v15 == SUB161(v14,0))))))))) & 0x8080808080808080;
      goto label_104a5e6cc;
    }
  }
  v9 = -1;
label_104a5e738:
  *a0 = v9;
  return;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&v7,0x109875458,0x109875508);
}

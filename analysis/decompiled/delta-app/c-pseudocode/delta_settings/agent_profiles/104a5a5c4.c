// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::agent_profiles
// Address: 0x104a5a5c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings14agent_profiles(long *a0,void *a1)
{
  unsigned long v1; // x12
  unsigned long v2; // tmp
  long v3; // d1 | stack - 0x80 | x8
  long v4; // q1 | stack - 0x78 | x9
  long v5; // x20 | x8
  unsigned long v6; // x9
  long v7; // x10
  unsigned long v8; // x11
  long v9; // x13
  unsigned __int128 v10; // q0
  unsigned long v11; // d2
  long v12; // d0 | stack - 0x70
  long v13; // q0 | stack - 0x68
  long v14; // d0 | stack - 0x60
  long v15; // q0 | stack - 0x58
  long v16; // d1 | stack - 0x50
  long v17; // q1 | stack - 0x48
  long v18; // stack - 0x40 | x8
  
  if (((long *)a1)[0x81]) {
    v5 = 0;
    v6 = ((unsigned long *)a1)[0x7f];
    v7 = ((long *)a1)[0x7e];
    v10 = ZEXT816(0x6363636363636363);
    v8 = v6 & 0xc71ac4e68ddd59f2;
    v11 = *(unsigned long *)(v7 + v8);
    v1 = CONCAT17(-((char)((unsigned long)v11 >> 0x38) == SUB161(v10,7)),CONCAT16(-((char)((unsigned long)v11 >> 0x30) == SUB161(v10,6)),CONCAT15(-((char)((unsigned long)v11 >> 0x28) == SUB161(v10,5)),CONCAT14(-((char)((unsigned long)v11 >> 0x20) == SUB161(v10,4)),CONCAT13(-((char)((unsigned long)v11 >> 0x18) == SUB161(v10,3)),CONCAT12(-((char)((unsigned long)v11 >> 0x10) == SUB161(v10,2)),CONCAT11(-((char)((unsigned long)v11 >> 8) == SUB161(v10,1)),-((char)v11 == SUB161(v10,0))))))))) & 0x8080808080808080;
label_104a5a62c:
    if (v1) {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v9 = v7 + (v8 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v6) * -0x20;
      if (*(long *)(v9 + -0x18) == -0x38e53b197222a60e && *(long *)(v9 + -0x20) == -0x2d620ed814110a65) {
        v5 = *(long *)(v9 + -0x10);
        (**(void **)(*(long *)(v9 + -8) + 0x18))(&v3,v5);
        if (v4 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65)
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&v3,v5 + 0x198);
        goto label_104a5a6a4;
      }
      v1 = v1 - 1 & v1;
      goto label_104a5a62c;
    }
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v11 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v11 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v11 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v11 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v11 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v11 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v11 >> 8) == '\xff'),-((char)v11 == '\xff')))))))),1) & 1)) {
      v5 += 8;
      v8 = v8 + v5 & v6;
      v11 = *(unsigned long *)(v7 + v8);
      v1 = CONCAT17(-((char)((unsigned long)v11 >> 0x38) == SUB161(v10,7)),CONCAT16(-((char)((unsigned long)v11 >> 0x30) == SUB161(v10,6)),CONCAT15(-((char)((unsigned long)v11 >> 0x28) == SUB161(v10,5)),CONCAT14(-((char)((unsigned long)v11 >> 0x20) == SUB161(v10,4)),CONCAT13(-((char)((unsigned long)v11 >> 0x18) == SUB161(v10,3)),CONCAT12(-((char)((unsigned long)v11 >> 0x10) == SUB161(v10,2)),CONCAT11(-((char)((unsigned long)v11 >> 8) == SUB161(v10,1)),-((char)v11 == SUB161(v10,0))))))))) & 0x8080808080808080;
      goto label_104a5a62c;
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&v3);
label_104a5a6a4:
  if (v3 != -1) {
    a0[4] = v14;
    a0[5] = v15;
    a0[6] = v16;
    a0[7] = v17;
    a0[8] = v18;
    *a0 = v3;
    a0[1] = v4;
    a0[2] = v12;
    a0[3] = v13;
    return;
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(a0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&v4);
  return;
}

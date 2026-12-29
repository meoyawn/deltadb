// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::save_settings_update
// Address: 0x104a5ceb8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCse8sEpx4w0MC_14delta_settings20save_settings_update(unsigned long a0,unsigned long a1,void *a2)
{
  unsigned long v1; // tmp
  unsigned long v2; // x12
  long v3; // stack - 0xb0 | x8
  unsigned long v4; // stack - 0x88 | x0 | x21
  unsigned long v5; // stack - 0x78
  unsigned long *v6; // stack - 0x68 | x8
  long v7; // tmp_ldxn | x22 | x8
  unsigned long v8; // x9
  long v9; // x10
  unsigned long v10; // x11
  long v11; // x13
  unsigned long v12; // d2
  long v13; // stack - 0xa8 | x0 | x9
  unsigned long v14; // stack - 0x80 | x1 | x20
  unsigned long v15; // stack - 0x70 | x19
  char *v16; // sp | stack - 0x60
  unsigned long *v17; // stack - 0x58 | x8
  
  if (((long *)a2)[0x81]) {
    v7 = 0;
    v8 = ((unsigned long *)a2)[0x7f];
    v9 = ((long *)a2)[0x7e];
    v10 = v8 & 0xdc302396a8f106eb;
    v12 = *(unsigned long *)(v9 + v10);
    v2 = CONCAT17(-((char)((unsigned long)v12 >> 0x38) == 'n'),CONCAT16(-((char)((unsigned long)v12 >> 0x30) == 'n'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) == 'n'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) == 'n'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) == 'n'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) == 'n'),CONCAT11(-((char)((unsigned long)v12 >> 8) == 'n'),-((char)v12 == 'n'))))))));
    while( true ) {
      for (v2 = v2 & 0x8080808080808080; v2; v2 = v2 - 1 & v2) {
        v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v11 = v9 + (v10 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v8) * -0x20;
        if (*(long *)(v11 + -0x18) == -0x23cfdc69570ef915 && *(long *)(v11 + -0x20) == 0xf31ebd8273f576b) {
          v7 = *(long *)(v11 + -0x10);
          (**(void **)(*(long *)(v11 + -8) + 0x18))(&v3,v7);
          if (v13 != -0x23cfdc69570ef915 || v3 != 0xf31ebd8273f576b) // branch-flip
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
          else {
            __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v3,v7 + 0x18);
            v5 = 0;
            v6 = &v4;
            v17 = &v5;
            v4 = a0;
            v14 = a1;
            v16 = &v3;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&v3,"delta_settings::settings_document::SettingsStore\n}",0x30,&v6,0x109875318);
            if (v5 & 1) {
              __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3);
              if (v13 != -1) {
                v7 = *(long *)(v13 + 8);
                *(long *)(v13 + 8) = v7 + -1;
                LORelease();
                if (v7 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
                }
              }
              return v15;
            }
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109875340); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v12 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v12 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v12 >> 8) == '\xff'),-((char)v12 == '\xff')))))))),1) & 1) break;
      v7 += 8;
      v10 = v10 + v7 & v8;
      v12 = *(unsigned long *)(v9 + v10);
      v2 = CONCAT17(-((char)((unsigned long)v12 >> 0x38) == 'n'),CONCAT16(-((char)((unsigned long)v12 >> 0x30) == 'n'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) == 'n'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) == 'n'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) == 'n'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) == 'n'),CONCAT11(-((char)((unsigned long)v12 >> 8) == 'n'),-((char)v12 == 'n'))))))));
    }
  }
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings("settings persistence is unavailable",0x23); // tail-call
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::dispatch_sign_in
// Address: 0x101e93d94; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsf6Ugp14WWaS_9delta_app16dispatch_sign_in(void *a0) // return-dupe x2
{
  unsigned long v1; // x12
  long *v2; // x20
  long *v3; // stack - 0xb0 | x21
  unsigned long v4; // tmp
  unsigned long v5 [2]; // stack - 0xc0
  char v6; // stack - 0x31
  long *v7; // stack - 0xb0 | x21 | x8
  long v8; // x8 | x9
  unsigned long v9; // x9
  long v10; // x10
  unsigned long v11; // x11
  long v12; // x13
  unsigned __int128 v13; // q0
  unsigned long v14; // d2
  long v15; // stack - 0xa8 | x8 | x9
  unsigned long v16; // d0 | ram 0x106fe7010 | stack - 0xa0
  unsigned long v17; // q0 | ram 0x106fe7018 | stack - 0x98
  char *v18; // stack - 0x90
  unsigned long v19; // d0 | ram 0x107397610 | stack - 0x88
  unsigned long v20; // q0 | ram 0x107397618 | stack - 0x80
  unsigned long v21; // stack - 0x78
  unsigned long v22; // stack - 0x70
  unsigned long v23; // d0 | ram 0x107de0780 | stack - 0x68
  unsigned long v24; // stack - 0x60
  unsigned long v25; // stack - 0x58
  char *v26; // sp | stack - 0x50 | x8
  unsigned long v27; // stack - 0x48
  
  v26 = v5;
  if (((long *)a0)[0x81]) {
    v8 = 0;
    v9 = ((unsigned long *)a0)[0x7f];
    v10 = ((long *)a0)[0x7e];
    v13 = ZEXT816(0x1212121212121212);
    v11 = v9 & 0x24afa0957871b925;
    v14 = *(unsigned long *)(v10 + v11);
    v1 = CONCAT17(-((char)((unsigned long)v14 >> 0x38) == SUB161(v13,7)),CONCAT16(-((char)((unsigned long)v14 >> 0x30) == SUB161(v13,6)),CONCAT15(-((char)((unsigned long)v14 >> 0x28) == SUB161(v13,5)),CONCAT14(-((char)((unsigned long)v14 >> 0x20) == SUB161(v13,4)),CONCAT13(-((char)((unsigned long)v14 >> 0x18) == SUB161(v13,3)),CONCAT12(-((char)((unsigned long)v14 >> 0x10) == SUB161(v13,2)),CONCAT11(-((char)((unsigned long)v14 >> 8) == SUB161(v13,1)),-((char)v14 == SUB161(v13,0))))))))) & 0x8080808080808080;
label_101e93dfc:
    if (v1) {
      v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v12 = v10 + (v11 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v9) * -0x20;
      if (*(long *)(v12 + -0x18) == 0x24afa0957871b925 && *(long *)(v12 + -0x20) == -0x7ee4e70dafdb804d) {
        v2 = *(long **)(v12 + -0x10);
        (**(void **)(*(long *)(v12 + -8) + 0x18))(&v7,v2);
        if (v15 != 0x24afa0957871b925 || v7 != (long *)0x811b18f250247fb3) // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095f6c60);
        else {
          v8 = *(long *)*v2;
          *(long *)*v2 = v8 + 1;
          if (v8 != -1) {
            v3 = (long *)*v2;
            v15 = v2[1];
            v7 = v3;
            (**(void **)(v15 + 0x28))((long)v3 + (*(long *)(v15 + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10,a0);
            v8 = *v3;
            *v3 = v8 + -1;
            if (!(v8 + -1)) {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&v7);
              return;
            }
            return;
          }
        }
        (*(void *)SoftwareBreakpoint(1,0x101e93f98))(); // jump-as-call
        return;
      }
      v1 = v1 - 1 & v1;
      goto label_101e93dfc;
    }
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v14 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v14 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v14 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v14 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v14 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v14 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v14 >> 8) == '\xff'),-((char)v14 == '\xff')))))))),1) & 1)) {
      v8 += 8;
      v11 = v11 + v8 & v9;
      v14 = *(unsigned long *)(v10 + v11);
      v1 = CONCAT17(-((char)((unsigned long)v14 >> 0x38) == SUB161(v13,7)),CONCAT16(-((char)((unsigned long)v14 >> 0x30) == SUB161(v13,6)),CONCAT15(-((char)((unsigned long)v14 >> 0x28) == SUB161(v13,5)),CONCAT14(-((char)((unsigned long)v14 >> 0x20) == SUB161(v13,4)),CONCAT13(-((char)((unsigned long)v14 >> 0x18) == SUB161(v13,3)),CONCAT12(-((char)((unsigned long)v14 >> 0x10) == SUB161(v13,2)),CONCAT11(-((char)((unsigned long)v14 >> 8) == SUB161(v13,1)),-((char)v14 == SUB161(v13,0))))))))) & 0x8080808080808080;
      goto label_101e93dfc;
    }
  }
  if (dat_109a3e0f8) {
    v5[0] = 0;
    v21 = 0x107de0cd0;
    v22 = 9;
    v24 = 0x107de0cae;
    v25 = 0x45;
    v7 = NULL;
    v15 = 0x107de0cd0;
    v16 = dat_106fe7010;
    v17 = dat_106fe7018;
    v18 = "crates/delta_app/src/delta_app.rs";
    v19 = dat_107397610;
    v20 = dat_107397618;
    v23 = dat_107de0780;
    v27 = 0x1095f6280;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v6,&v7);
    return;
  }
  return;
}

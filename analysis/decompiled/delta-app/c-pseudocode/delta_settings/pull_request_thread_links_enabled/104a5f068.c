// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::pull_request_thread_links_enabled
// Address: 0x104a5f068; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned char __RNvCse8sEpx4w0MC_14delta_settings33pull_request_thread_links_enabled(void *a0) // return-dupe
{
  unsigned long v1; // tmp
  unsigned long v2; // x12
  long v3; // stack - 0x40 | x8
  long v4; // x19 | x8
  unsigned long v5; // x9
  long v6; // x10
  unsigned long v7; // x11
  long v8; // x13
  unsigned long v9; // d2
  long v10; // stack - 0x38 | x9
  
  if (!((long *)a0)[0x81])
    return 1;
  v4 = 0;
  v5 = ((unsigned long *)a0)[0x7f];
  v6 = ((long *)a0)[0x7e];
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v9 = *(unsigned long *)(v6 + v7);
  v2 = CONCAT17(-((char)((unsigned long)v9 >> 0x38) == 'c'),CONCAT16(-((char)((unsigned long)v9 >> 0x30) == 'c'),CONCAT15(-((char)((unsigned long)v9 >> 0x28) == 'c'),CONCAT14(-((char)((unsigned long)v9 >> 0x20) == 'c'),CONCAT13(-((char)((unsigned long)v9 >> 0x18) == 'c'),CONCAT12(-((char)((unsigned long)v9 >> 0x10) == 'c'),CONCAT11(-((char)((unsigned long)v9 >> 8) == 'c'),-((char)v9 == 'c'))))))));
  while( true ) {
    for (v2 = v2 & 0x8080808080808080; v2; v2 = v2 - 1 & v2) {
      v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v8 = v6 + (v7 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v5) * -0x20;
      if (*(long *)(v8 + -0x18) == -0x38e53b197222a60e && *(long *)(v8 + -0x20) == -0x2d620ed814110a65) {
        v4 = *(long *)(v8 + -0x10);
        (**(void **)(*(long *)(v8 + -8) + 0x18))(&v3,v4);
        if (v10 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65)
          return *(unsigned char *)(v4 + 0x1d5) & 1;
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
    }
    if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v9 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v9 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v9 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v9 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v9 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v9 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v9 >> 8) == '\xff'),-((char)v9 == '\xff')))))))),1) & 1) break;
    v4 += 8;
    v7 = v7 + v4 & v5;
    v9 = *(unsigned long *)(v6 + v7);
    v2 = CONCAT17(-((char)((unsigned long)v9 >> 0x38) == 'c'),CONCAT16(-((char)((unsigned long)v9 >> 0x30) == 'c'),CONCAT15(-((char)((unsigned long)v9 >> 0x28) == 'c'),CONCAT14(-((char)((unsigned long)v9 >> 0x20) == 'c'),CONCAT13(-((char)((unsigned long)v9 >> 0x18) == 'c'),CONCAT12(-((char)((unsigned long)v9 >> 0x10) == 'c'),CONCAT11(-((char)((unsigned long)v9 >> 8) == 'c'),-((char)v9 == 'c'))))))));
  }
  return 1;
}

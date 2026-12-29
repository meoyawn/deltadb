// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::prose_font_size
// Address: 0x104a5bcd4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

float __RNvCse8sEpx4w0MC_14delta_settings15prose_font_size(void *a0)
{
  unsigned long v1; // x12
  unsigned int v2; // w8
  unsigned long v3; // tmp
  long v4; // stack - 0x40 | x8
  long v5; // x19 | x8
  unsigned long v6; // x9
  long v7; // x10
  unsigned long v8; // x11
  long v9; // x13
  unsigned long v10; // d3
  long v11; // stack - 0x38 | x9
  
  if (!((long *)a0)[0x81])
    return 15.0;
  v5 = 0;
  v6 = ((unsigned long *)a0)[0x7f];
  v7 = ((long *)a0)[0x7e];
  v8 = v6 & 0xc71ac4e68ddd59f2;
  v10 = *(unsigned long *)(v7 + v8);
  v1 = CONCAT17(-((char)((unsigned long)v10 >> 0x38) == 'c'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == 'c'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == 'c'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == 'c'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == 'c'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == 'c'),CONCAT11(-((char)((unsigned long)v10 >> 8) == 'c'),-((char)v10 == 'c')))))))) & 0x8080808080808080;
  while( true ) {
    if (!v1) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v10 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v10 >> 8) == '\xff'),-((char)v10 == '\xff')))))))),1) & 1)) {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *(unsigned long *)(v7 + v8);
        v1 = CONCAT17(-((char)((unsigned long)v10 >> 0x38) == 'c'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == 'c'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == 'c'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == 'c'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == 'c'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == 'c'),CONCAT11(-((char)((unsigned long)v10 >> 8) == 'c'),-((char)v10 == 'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 15.0;
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v6) * -0x20;
    if (*(long *)(v9 + -0x18) == -0x38e53b197222a60e && *(long *)(v9 + -0x20) == -0x2d620ed814110a65) {
      v5 = *(long *)(v9 + -0x10);
      (**(void **)(*(long *)(v9 + -8) + 0x18))(&v4,0x41700000,v5);
      if (v11 == -0x38e53b197222a60e && v4 == -0x2d620ed814110a65) {
        v2 = *(unsigned int *)(v5 + 0x1c0);
        if (v2 <= 6)
          v2 = 6;
        if (100 <= v2)
          v2 = 100;
        return (float)v2;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

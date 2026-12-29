// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::code_font_size_rems
// Address: 0x104a5c9e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCse8sEpx4w0MC_14delta_settings19code_font_size_rems(void *a0) // early-return x2
{
  unsigned long v1; // x12
  unsigned long v2; // tmp
  long v3; // stack - 0x40 | x8
  long v4; // x19 | x8
  unsigned long v5; // x9
  long v6; // x10
  unsigned long v7; // x11
  long v8; // x13
  float v9; // d0 | d1 | s1
  unsigned long v10; // d0 | d3
  long v11; // stack - 0x38 | x9
  
  if (!((long *)a0)[0x81])
    return 0x3f700000;
  v4 = 0;
  v5 = ((unsigned long *)a0)[0x7f];
  v6 = ((long *)a0)[0x7e];
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v10 = *(unsigned long *)(v6 + v7);
  v1 = CONCAT17(-((char)((unsigned long)v10 >> 0x38) == 'c'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == 'c'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == 'c'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == 'c'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == 'c'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == 'c'),CONCAT11(-((char)((unsigned long)v10 >> 8) == 'c'),-((char)v10 == 'c')))))))) & 0x8080808080808080;
  while( true ) {
    if (!v1) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v10 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v10 >> 8) == '\xff'),-((char)v10 == '\xff')))))))),1) & 1)) {
        v4 += 8;
        v7 = v7 + v4 & v5;
        v10 = *(unsigned long *)(v6 + v7);
        v1 = CONCAT17(-((char)((unsigned long)v10 >> 0x38) == 'c'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == 'c'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == 'c'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == 'c'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == 'c'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == 'c'),CONCAT11(-((char)((unsigned long)v10 >> 8) == 'c'),-((char)v10 == 'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 0x3f700000;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v8 = v6 + (v7 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v5) * -0x20;
    if (*(long *)(v8 + -0x18) == -0x38e53b197222a60e && *(long *)(v8 + -0x20) == -0x2d620ed814110a65) {
      v4 = *(long *)(v8 + -0x10);
      (**(void **)(*(long *)(v8 + -8) + 0x18))(&v3,0x3f700000,v4);
      if (v11 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65) {
        v10 = NEON_ucvtf(NEON_umin(NEON_umax(CONCAT44(*(unsigned int *)(v4 + 0x1bc),*(unsigned int *)(v4 + 0x1c4)),0x600000006,4),0x6400000064,4),4);
        v9 = (float)((unsigned long)v10 >> 0x20);
        return CONCAT44(v9 / v9,(float)v10 / v9);
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

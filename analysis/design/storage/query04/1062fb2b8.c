// Generated c pseudocode; not original source.
// Address: 0x1062fb2b8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState17root_handle_by_id(void *a0,long *a1) // return-dupe x3
{
  long v1; // x16
  unsigned long v2; // x15
  bool v3; // tmp
  unsigned long v4; // x9
  long v5; // x12
  unsigned long v6; // x11
  unsigned long v7; // tmp
  char *v8; // stack - 0x20
  long *v9; // x0
  long v10; // x10 | x8
  unsigned char v11; // b0 | d0 | h0 | s0 | w13
  unsigned long v12; // x14
  unsigned long v13; // d2
  void *v14; // stack - 0x18
  
  if (!((long *)a0)[5])
    return NULL;
  v10 = 0;
  v4 = *a1;
  v12 = (a1[1] ^ ((unsigned long)(v4 * 0x517cc1b727220a95) >> 0x3b | v4 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v5 = ((long *)a0)[2];
  v6 = ((unsigned long *)a0)[3];
  v11 = v12 >> 0x39;
  v12 &= v6;
  v13 = *(unsigned long *)(v5 + v12);
  v2 = CONCAT17(-((unsigned char)((unsigned long)v13 >> 0x38) == v11),CONCAT16(-((unsigned char)((unsigned long)v13 >> 0x30) == v11),CONCAT15(-((unsigned char)((unsigned long)v13 >> 0x28) == v11),CONCAT14(-((unsigned char)((unsigned long)v13 >> 0x20) == v11),CONCAT13(-((unsigned char)((unsigned long)v13 >> 0x18) == v11),CONCAT12(-((unsigned char)((unsigned long)v13 >> 0x10) == v11),CONCAT11(-((unsigned char)((unsigned long)v13 >> 8) == v11),-((unsigned char)v13 == v11)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v2) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v13 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v13 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v13 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v13 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v13 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v13 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v13 >> 8) == '\xff'),-((char)v13 == '\xff')))))))),1) & 1)) {
        v10 += 8;
        v12 = v12 + v10 & v6;
        v13 = *(unsigned long *)(v5 + v12);
        v2 = CONCAT17(-((unsigned char)((unsigned long)v13 >> 0x38) == v11),CONCAT16(-((unsigned char)((unsigned long)v13 >> 0x30) == v11),CONCAT15(-((unsigned char)((unsigned long)v13 >> 0x28) == v11),CONCAT14(-((unsigned char)((unsigned long)v13 >> 0x20) == v11),CONCAT13(-((unsigned char)((unsigned long)v13 >> 0x18) == v11),CONCAT12(-((unsigned char)((unsigned long)v13 >> 0x10) == v11),CONCAT11(-((unsigned char)((unsigned long)v13 >> 8) == v11),-((unsigned char)v13 == v11)))))))) & 0x8080808080808080;
        continue;
      }
      return NULL;
    }
    v7 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
    v1 = v5 + (v12 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v6) * -0x18;
    if (a1[1] == *(unsigned long *)(v1 + -0x10) && v4 == *(long *)(v1 + -0x18)) {
      v9 = *(long **)(v1 + -8);
      if (v9 == (long *)0xffffffffffffffff)
        return NULL;
      v10 = *v9;
      while( true ) {
        if (!v10)
          return NULL;
        if (v10 < 0) break;
        v4 = v10 + 1;
        v3 = *v9 == v10;
        v10 = *v9;
        if (v3) {
          *v9 = v4;
          return v9;
        }
      }
      v8 = s_1099426f0;
      v14 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&v8,0x109942768); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v2 = v2 - 1 & v2;
  }
}

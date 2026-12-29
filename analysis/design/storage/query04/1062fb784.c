// Generated c pseudocode; not original source.
// Address: 0x1062fb784; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState28create_node_handle_with_type(void *a0,long a1,unsigned long a2,unsigned long a3,unsigned long a4)
{
  unsigned long v1; // x12
  bool v2; // tmp
  long v3; // x10
  unsigned long v4; // x9
  unsigned long v5; // tmp
  char *v6; // stack - 0x20
  long v7; // x11 | x8 | x9
  long *v8; // x8
  unsigned long v9; // x11
  unsigned char v10; // b0 | d0 | h0 | s0 | w12
  long v11; // x13
  unsigned long v12; // d2
  void *v13; // stack - 0x18
  
  if (((long *)a0)[9]) {
    v7 = 0;
    v3 = ((long *)a0)[6];
    v4 = ((unsigned long *)a0)[7];
    v10 = (unsigned long)(a1 * 0x517cc1b727220a95) >> 0x39;
    v9 = a1 * 0x517cc1b727220a95 & v4;
    v12 = *(unsigned long *)(v3 + v9);
    v1 = CONCAT17(-((unsigned char)((unsigned long)v12 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v12 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v12 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v12 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v12 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v12 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v12 >> 8) == v10),-((unsigned char)v12 == v10)))))))) & 0x8080808080808080;
label_1062fb7d8:
    if (!v1) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v12 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v12 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v12 >> 8) == '\xff'),-((char)v12 == '\xff')))))))),1) & 1)) {
        v7 += 8;
        v9 = v9 + v7 & v4;
        v12 = *(unsigned long *)(v3 + v9);
        v1 = CONCAT17(-((unsigned char)((unsigned long)v12 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v12 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v12 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v12 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v12 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v12 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v12 >> 8) == v10),-((unsigned char)v12 == v10)))))))) & 0x8080808080808080;
        goto label_1062fb7d8;
      }
      return (long *)__RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState18insert_node_handle(a0,a1,0,0); // tail-call, return-dupe
    }
    v5 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
    v11 = v3 + (v9 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v4) * -0x10;
    if (a1 != *(long *)(v11 + -0x10)) {
      v1 = v1 - 1 & v1;
      goto label_1062fb7d8;
    }
    v8 = *(long **)(v11 + -8);
    if (v8 != (long *)0xffffffffffffffff) {
      v7 = *v8;
      while (v7) {
        if (v7 < 0) {
          v6 = s_1099426f0;
          v13 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&v6,0x109942768,a3,a4,a2); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v3 = v7 + 1;
        v2 = *v8 == v7;
        v7 = *v8;
        if (v2) {
          *v8 = v3;
          return v8;
        }
      }
    }
  }
  return (long *)__RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState18insert_node_handle(a0,a1,0,0);
}

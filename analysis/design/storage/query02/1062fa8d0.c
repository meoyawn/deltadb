// Generated c pseudocode; not original source.
// Address: 0x1062fa8d0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState11remove_node(void *a0,int *a1) // return-dupe x2
{
  unsigned long *v1; // x9
  unsigned long v2; // x11
  long v3; // tmp_ldxn | x8
  long v4; // x0 | x9
  char v5; // w10
  unsigned long v6; // x12 | x14
  long v7; // x12
  unsigned char v8; // b0 | d0 | h0 | s0 | w13
  unsigned long v9; // x13
  unsigned long v10; // d0
  unsigned long v11; // d0 | x11 | x15
  unsigned long v12; // d0 | d2
  
  if (*a1 != 1 || a1[1])
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("assertion failed: handle.db_rc == Some(0)assertion failed: matches!(handle.db_rc, Some(0) | None)",0x29,0x10994e5e8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  if (*(long *)&a1[4])
    __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState12clock_unlink(a0,a1);
  v4 = 0;
  v6 = *(long *)&a1[2] * 0x517cc1b727220a95;
  v3 = ((long *)a0)[6];
  v2 = ((unsigned long *)a0)[7];
  v8 = v6 >> 0x39;
  v6 &= v2;
  v12 = *(unsigned long *)(v3 + v6);
  v11 = CONCAT17(-((unsigned char)((unsigned long)v12 >> 0x38) == v8),CONCAT16(-((unsigned char)((unsigned long)v12 >> 0x30) == v8),CONCAT15(-((unsigned char)((unsigned long)v12 >> 0x28) == v8),CONCAT14(-((unsigned char)((unsigned long)v12 >> 0x20) == v8),CONCAT13(-((unsigned char)((unsigned long)v12 >> 0x18) == v8),CONCAT12(-((unsigned char)((unsigned long)v12 >> 0x10) == v8),CONCAT11(-((unsigned char)((unsigned long)v12 >> 8) == v8),-((unsigned char)v12 == v8)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v11) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v12 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v12 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v12 >> 8) == '\xff'),-((char)v12 == '\xff')))))))),1) & 1)) {
        v4 += 8;
        v6 = v6 + v4 & v2;
        v12 = *(unsigned long *)(v3 + v6);
        v11 = CONCAT17(-((unsigned char)((unsigned long)v12 >> 0x38) == v8),CONCAT16(-((unsigned char)((unsigned long)v12 >> 0x30) == v8),CONCAT15(-((unsigned char)((unsigned long)v12 >> 0x28) == v8),CONCAT14(-((unsigned char)((unsigned long)v12 >> 0x20) == v8),CONCAT13(-((unsigned char)((unsigned long)v12 >> 0x18) == v8),CONCAT12(-((unsigned char)((unsigned long)v12 >> 0x10) == v8),CONCAT11(-((unsigned char)((unsigned long)v12 >> 8) == v8),-((unsigned char)v12 == v8)))))))) & 0x8080808080808080;
        continue;
      }
      return;
    }
    v9 = (v11 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v11 >> 7 & 0xff00ff00ff00ff) << 8;
    v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
    v9 = v6 + ((unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3) & v2;
    v7 = v3 + v9 * -0x10;
    if (*(long *)&a1[2] == *(long *)(v7 + -0x10)) {
      v1 = (unsigned long *)(v3 + (v9 - 8 & v2));
      v12 = *v1;
      v10 = *(unsigned long *)(v3 + v9);
      v11 = CONCAT17(-((char)((unsigned long)v10 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v10 >> 8) == '\xff'),-((char)v10 == '\xff'))))))));
      v11 = (v11 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v11 & 0x5555555555555555) << 1;
      v11 = (v11 & 0xcccccccccccccccc) >> 2 | (v11 & 0x3333333333333333) << 2;
      v11 = (v11 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v11 & 0xf0f0f0f0f0f0f0f) << 4;
      v11 = (v11 & 0xff00ff00ff00ff00) >> 8 | (v11 & 0xff00ff00ff00ff) << 8;
      v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
      if (8 <= ((unsigned long)LZCOUNT(v11 >> 0x20 | v11 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v12 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v12 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v12 >> 8) == '\xff'),-((char)v12 == '\xff'))))))))) >> 3)) // branch-flip
        v5 = 0x80;
      else {
        ((long *)a0)[8] = ((long *)a0)[8] + 1;
        v5 = 0xff;
      }
      *(char *)(v3 + v9) = v5;
      *(char *)&v1[1] = v5;
      ((long *)a0)[9] = ((long *)a0)[9] + -1;
      v4 = *(long *)(v7 + -8);
      if (v4 != -1) {
        v3 = *(long *)(v4 + 8);
        *(long *)(v4 + 8) = v3 + -1;
        LORelease();
        if (v3 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,0x50,8); // tail-call
          return;
        }
        return;
      }
      return;
    }
    v11 = v11 - 1 & v11;
  }
}

// Generated c pseudocode; not original source.
// Address: 0x105d65874; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory23local_checkpoint_is_due(void *a0,long *a1,unsigned long a2) // return-dupe x2
{
  long v1; // x0 | x16
  unsigned long v2; // x14 | x16
  unsigned char v3; // w11
  unsigned long v4; // x8
  long v5; // x9
  unsigned long v6; // x10 | x13 | x15
  long v7; // x11
  unsigned char v8; // b0 | d0 | h0 | s0 | w12
  unsigned long v9; // x10 | x12
  unsigned long v10; // x15 | x17
  unsigned long v11; // d2
  
  if (!((long *)a0)[0x4d])
    return 0;
  v4 = *a1;
  v3 = *(unsigned char *)&a1[1];
  v6 = (unsigned long)v3 ^ ((unsigned long)(v4 * 0x517cc1b727220a95) >> 0x3b | v4 * 0x2f9836e4e44152a0);
  if (v3 != 1) { // branch-flip
    v6 = (v6 * 0x517cc1b727220a95 >> 0x3b | v6 * 0x2f9836e4e44152a0) ^ 0x14;
    v6 = *(unsigned long *)((long)a1 + 9) ^ (v6 * 0x517cc1b727220a95 >> 0x3b | v6 * 0x2f9836e4e44152a0);
    v6 = *(unsigned long *)((long)a1 + 0x11) ^ (v6 * 0x517cc1b727220a95 >> 0x3b | v6 * 0x2f9836e4e44152a0);
    v9 = *(unsigned int *)((long)a1 + 0x19);
  }
  else {
    v6 = *(unsigned long *)((long)a1 + 9) ^ (v6 * 0x517cc1b727220a95 >> 0x3b | v6 * 0x2f9836e4e44152a0);
    v9 = *(unsigned long *)((long)a1 + 0x11);
  }
  v6 = (v9 ^ (v6 * 0x517cc1b727220a95 >> 0x3b | v6 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v9 = ((unsigned long *)a0)[0x4b];
  v5 = ((long *)a0)[0x4a];
  v8 = v6 >> 0x39;
  if (v3 & 1) {
    v7 = 0;
    v6 &= v9;
    v11 = *(unsigned long *)(v5 + v6);
    v2 = CONCAT17(-((unsigned char)((unsigned long)v11 >> 0x38) == v8),CONCAT16(-((unsigned char)((unsigned long)v11 >> 0x30) == v8),CONCAT15(-((unsigned char)((unsigned long)v11 >> 0x28) == v8),CONCAT14(-((unsigned char)((unsigned long)v11 >> 0x20) == v8),CONCAT13(-((unsigned char)((unsigned long)v11 >> 0x18) == v8),CONCAT12(-((unsigned char)((unsigned long)v11 >> 0x10) == v8),CONCAT11(-((unsigned char)((unsigned long)v11 >> 8) == v8),-((unsigned char)v11 == v8)))))))) & 0x8080808080808080;
    while( true ) {
      if (!v2) {
        if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v11 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v11 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v11 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v11 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v11 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v11 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v11 >> 8) == '\xff'),-((char)v11 == '\xff')))))))),1) & 1)) {
          v7 += 8;
          v6 = v6 + v7 & v9;
          v11 = *(unsigned long *)(v5 + v6);
          v2 = CONCAT17(-((unsigned char)((unsigned long)v11 >> 0x38) == v8),CONCAT16(-((unsigned char)((unsigned long)v11 >> 0x30) == v8),CONCAT15(-((unsigned char)((unsigned long)v11 >> 0x28) == v8),CONCAT14(-((unsigned char)((unsigned long)v11 >> 0x20) == v8),CONCAT13(-((unsigned char)((unsigned long)v11 >> 0x18) == v8),CONCAT12(-((unsigned char)((unsigned long)v11 >> 0x10) == v8),CONCAT11(-((unsigned char)((unsigned long)v11 >> 8) == v8),-((unsigned char)v11 == v8)))))))) & 0x8080808080808080;
          continue;
        }
        return 0;
      }
      v10 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
      v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
      v10 = v6 + ((unsigned long)LZCOUNT(v10 >> 0x20 | v10 << 0x20) >> 3) & v9;
      v1 = v5 + v10 * -0x88;
      if (((v4 == *(long *)(v1 + -0x88)) && (*(char *)(v1 + -0x80))) && (*(long *)((long)a1 + 0x11) == *(long *)(v1 + -0x77) && *(long *)((long)a1 + 9) == *(long *)(v1 + -0x7f))) goto label_105d65a78;
      v2 = v2 - 1 & v2;
    }
  }
  v7 = 0;
  v6 &= v9;
  v11 = *(unsigned long *)(v5 + v6);
  v2 = CONCAT17(-((unsigned char)((unsigned long)v11 >> 0x38) == v8),CONCAT16(-((unsigned char)((unsigned long)v11 >> 0x30) == v8),CONCAT15(-((unsigned char)((unsigned long)v11 >> 0x28) == v8),CONCAT14(-((unsigned char)((unsigned long)v11 >> 0x20) == v8),CONCAT13(-((unsigned char)((unsigned long)v11 >> 0x18) == v8),CONCAT12(-((unsigned char)((unsigned long)v11 >> 0x10) == v8),CONCAT11(-((unsigned char)((unsigned long)v11 >> 8) == v8),-((unsigned char)v11 == v8)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v2) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v11 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v11 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v11 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v11 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v11 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v11 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v11 >> 8) == '\xff'),-((char)v11 == '\xff')))))))),1) & 1)) {
        v7 += 8;
        v6 = v6 + v7 & v9;
        v11 = *(unsigned long *)(v5 + v6);
        v2 = CONCAT17(-((unsigned char)((unsigned long)v11 >> 0x38) == v8),CONCAT16(-((unsigned char)((unsigned long)v11 >> 0x30) == v8),CONCAT15(-((unsigned char)((unsigned long)v11 >> 0x28) == v8),CONCAT14(-((unsigned char)((unsigned long)v11 >> 0x20) == v8),CONCAT13(-((unsigned char)((unsigned long)v11 >> 0x18) == v8),CONCAT12(-((unsigned char)((unsigned long)v11 >> 0x10) == v8),CONCAT11(-((unsigned char)((unsigned long)v11 >> 8) == v8),-((unsigned char)v11 == v8)))))))) & 0x8080808080808080;
        continue;
      }
      return 0;
    }
    v10 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
    v10 = v6 + ((unsigned long)LZCOUNT(v10 >> 0x20 | v10 << 0x20) >> 3) & v9;
    v1 = v5 + v10 * -0x88;
    if (((v4 == *(long *)(v1 + -0x88)) && (!(*(unsigned char *)(v1 + -0x80) & 1))) && ((*(long *)((long)a1 + 9) == *(long *)(v1 + -0x7f) && *(long *)((long)a1 + 0x11) == *(long *)(v1 + -0x77)) && *(int *)((long)a1 + 0x19) == *(int *)(v1 + -0x6f))) {
label_105d65a78:
      if (a2 <= 1)
        a2 = 1;
      return a2 <= *(unsigned long *)(v5 + v10 * -0x88 + -8);
    }
    v2 = v2 - 1 & v2;
  }
}

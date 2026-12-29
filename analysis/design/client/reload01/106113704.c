// Generated c pseudocode; not original source.
// Address: 0x106113704; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client34claim_first_requires_reload_report(void *a0,long *a1)
{
  char *v1; // x0
  unsigned long *v2; // x9
  unsigned long v3; // x10
  long v4; // x8
  long v5; // x9
  char v6; // w10
  unsigned long v7; // x12
  unsigned long v8; // x13 | x14
  unsigned long v9; // x13
  unsigned char v10; // b0 | d0 | h0 | s0 | w14
  long v11; // x16
  char v12; // wzr
  unsigned long v13; // d0
  unsigned long v14; // d0 | x11 | x15
  unsigned long v15; // d0 | d2 | x19
  
  if (*(char *)((long)a0 + 0x4a0)) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x4a0,a1,0xffffffff);
  else {
    *(char *)((long)a0 + 0x4a0) = '\x01';
  }
  v5 = 0;
  v3 = *a1;
  v8 = (a1[1] ^ ((unsigned long)(v3 * 0x517cc1b727220a95) >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v7 = ((unsigned long *)a0)[0x96];
  v4 = ((long *)a0)[0x95];
  v10 = v8 >> 0x39;
  v8 &= v7;
  v15 = *(unsigned long *)(v4 + v8);
  v14 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v10),-((unsigned char)v15 == v10)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v14) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
        v5 += 8;
        v8 = v8 + v5 & v7;
        v15 = *(unsigned long *)(v4 + v8);
        v14 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v10),-((unsigned char)v15 == v10)))))))) & 0x8080808080808080;
        continue;
      }
      v15 = 0;
label_106113858:
      v1 = &((char *)a0)[0x4a0];
      if (*v1 != '\x01') {
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
        return v15;
      }
      *v1 = v12;
      return v15;
    }
    v9 = (v14 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v14 >> 7 & 0xff00ff00ff00ff) << 8;
    v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
    v9 = v8 + ((unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3) & v7;
    v11 = v4 + v9 * -0x10;
    if (a1[1] == *(unsigned long *)(v11 + -8) && v3 == *(long *)(v11 + -0x10)) {
      v2 = (unsigned long *)(v4 + (v9 - 8 & v7));
      v15 = *v2;
      v13 = *(unsigned long *)(v4 + v9);
      v14 = CONCAT17(-((char)((unsigned long)v13 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v13 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v13 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v13 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v13 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v13 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v13 >> 8) == '\xff'),-((char)v13 == '\xff'))))))));
      v14 = (v14 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v14 & 0x5555555555555555) << 1;
      v14 = (v14 & 0xcccccccccccccccc) >> 2 | (v14 & 0x3333333333333333) << 2;
      v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
      v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
      v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
      if (8 <= ((unsigned long)LZCOUNT(v14 >> 0x20 | v14 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff'))))))))) >> 3)) // branch-flip
        v6 = 0x80;
      else {
        ((long *)a0)[0x97] = ((long *)a0)[0x97] + 1;
        v6 = 0xff;
      }
      *(char *)(v4 + v9) = v6;
      *(char *)&v2[1] = v6;
      ((long *)a0)[0x98] = ((long *)a0)[0x98] + -1;
      v15 = 1;
      goto label_106113858;
    }
    v14 = v14 - 1 & v14;
  }
}

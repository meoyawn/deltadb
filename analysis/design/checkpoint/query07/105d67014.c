// Generated c pseudocode; not original source.
// Address: 0x105d67014; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory26checkpoint_packing_matches(void *a0,long *a1,unsigned long *a2) // return-dupe, return-dupe x2
{
  unsigned long *v1; // x10 | x2
  unsigned long v2; // x15 | x17
  unsigned char v3; // w12
  char v4; // w12 | w14
  unsigned long v5; // tmp
  unsigned long *v6; // x10 | x12
  long *v7; // x1
  long v8; // x10 | x11 | x13 | x8
  long *v9; // x8 | x9
  long v10; // x9
  unsigned long v11; // x10 | x11 | x13 | x14 | x16 | x9
  unsigned long v12; // x10 | x11 | x12 | x13 | x14
  long v13; // x11
  long v14; // x12
  unsigned char v15; // b0 | d0 | h0 | s0 | w13
  unsigned long v16; // d2
  
  if (!((long *)a0)[0x4d])
    return 0;
  v8 = *a1;
  v3 = *(unsigned char *)&a1[1];
  v11 = (unsigned long)v3 ^ ((unsigned long)(v8 * 0x517cc1b727220a95) >> 0x3b | v8 * 0x2f9836e4e44152a0);
  if (v3 != 1) { // branch-flip
    v11 = (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0) ^ 0x14;
    v11 = *(unsigned long *)((long)a1 + 9) ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
    v11 = *(unsigned long *)((long)a1 + 0x11) ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
    v12 = *(unsigned int *)((long)a1 + 0x19);
  }
  else {
    v11 = *(unsigned long *)((long)a1 + 9) ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
    v12 = *(unsigned long *)((long)a1 + 0x11);
  }
  v11 = (v12 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v12 = ((unsigned long *)a0)[0x4b];
  v13 = ((long *)a0)[0x4a];
  v15 = v11 >> 0x39;
  if (v3 & 1) { // branch-flip
    v14 = 0;
    v11 &= v12;
    v16 = *(unsigned long *)(v13 + v11);
    v2 = CONCAT17(-((unsigned char)((unsigned long)v16 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v16 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v16 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v16 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v16 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v16 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v16 >> 8) == v15),-((unsigned char)v16 == v15)))))))) & 0x8080808080808080;
label_105d670c8:
    if (!v2) {
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v16 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v16 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v16 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v16 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v16 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v16 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v16 >> 8) == '\xff'),-((char)v16 == '\xff')))))))),1) & 1)
        return 0;
      v14 += 8;
      v11 = v11 + v14 & v12;
      v16 = *(unsigned long *)(v13 + v11);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v16 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v16 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v16 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v16 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v16 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v16 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v16 >> 8) == v15),-((unsigned char)v16 == v15)))))))) & 0x8080808080808080;
      goto label_105d670c8;
    }
    v5 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
    v10 = v13 + (v11 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v12) * -0x88;
    if (((v8 != *(long *)(v10 + -0x88)) || (!*(char *)(v10 + -0x80))) || (*(long *)((long)a1 + 0x11) != *(long *)(v10 + -0x77) || *(long *)((long)a1 + 9) != *(long *)(v10 + -0x7f))) {
      v2 = v2 - 1 & v2;
      goto label_105d670c8;
    }
  }
  else {
    v14 = 0;
    v11 &= v12;
    v16 = *(unsigned long *)(v13 + v11);
    v2 = CONCAT17(-((unsigned char)((unsigned long)v16 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v16 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v16 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v16 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v16 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v16 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v16 >> 8) == v15),-((unsigned char)v16 == v15)))))))) & 0x8080808080808080;
label_105d6716c:
    if (!v2) {
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v16 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v16 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v16 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v16 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v16 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v16 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v16 >> 8) == '\xff'),-((char)v16 == '\xff')))))))),1) & 1)
        return 0;
      v14 += 8;
      v11 = v11 + v14 & v12;
      v16 = *(unsigned long *)(v13 + v11);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v16 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v16 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v16 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v16 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v16 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v16 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v16 >> 8) == v15),-((unsigned char)v16 == v15)))))))) & 0x8080808080808080;
      goto label_105d6716c;
    }
    v5 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
    v10 = v13 + (v11 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v12) * -0x88;
    if (((v8 != *(long *)(v10 + -0x88)) || (*(unsigned char *)(v10 + -0x80) & 1)) || ((*(long *)((long)a1 + 9) != *(long *)(v10 + -0x7f) || *(long *)((long)a1 + 0x11) != *(long *)(v10 + -0x77)) || *(int *)((long)a1 + 0x19) != *(int *)(v10 + -0x6f))) {
      v2 = v2 - 1 & v2;
      goto label_105d6716c;
    }
  }
  v9 = (long *)(v10 + -0x68);
  if (*(unsigned int *)(v10 + -0x38) & 1) // branch-flip
    v8 = 0x38;
  else {
    if (*v9 != 1)
      return 0;
    v8 = 8;
  }
  v1 = (unsigned long *)((long)v9 + v8);
  v11 = v1[1];
  v6 = (unsigned long *)*v1;
  if ((unsigned long)v1[4] <= 1) {
    v11 = v1[4];
    v6 = v1;
  }
  v12 = a1[5];
  v7 = (long *)a1[4];
  if ((unsigned long)a1[8] <= 1) {
    v12 = a1[8];
    v7 = &a1[4];
  }
  if (v11 != v12)
    return 0;
  if (v11) {
    v8 = 0;
    do {
      if (*(long *)((long)v6 + v8) != *(long *)((long)v7 + v8))
        return 0;
      v4 = ((char *)v6)[v8 + 8];
      if (v4 != ((char *)v7)[v8 + 8])
        return 0;
      if (v4) { // branch-flip
        if (*(long *)((long)v6 + v8 + 0x11) != *(long *)((long)v7 + v8 + 0x11) || *(long *)((long)v6 + v8 + 9) != *(long *)((long)v7 + v8 + 9))
          return 0;
      }
      else if ((*(long *)((long)v6 + v8 + 9) != *(long *)((long)v7 + v8 + 9) || *(long *)((long)v6 + v8 + 0x11) != *(long *)((long)v7 + v8 + 0x11)) || *(int *)((long)v6 + v8 + 0x19) != *(int *)((long)v7 + v8 + 0x19))
        return 0;
      v8 += 0x20;
      v11 -= 1;
    } while (v11);
  }
  if (*v9 != 1)
    return 0;
  v11 = *(unsigned long *)(v10 + -0x58);
  v9 = (long *)*(long *)(v10 + -0x60);
  if (*(unsigned long *)(v10 + -0x40) <= 1) {
    v11 = *(unsigned long *)(v10 + -0x40);
    v9 = (long *)(v10 + -0x60);
  }
  v12 = a2[1];
  v1 = (unsigned long *)*a2;
  if ((unsigned long)a2[4] <= 1) {
    v12 = a2[4];
    v1 = a2;
  }
  if (v11 != v12)
    return 0;
  if (!v11)
    return 1;
  v8 = 0;
  do {
    if (*(long *)((long)v9 + v8) != *(long *)((long)v1 + v8))
      return 0;
    v4 = ((char *)v9)[v8 + 8];
    if (v4 != ((char *)v1)[v8 + 8])
      return 0;
    if (v4) { // branch-flip
      if (*(long *)((long)v9 + v8 + 0x11) != *(long *)((long)v1 + v8 + 0x11) || *(long *)((long)v9 + v8 + 9) != *(long *)((long)v1 + v8 + 9))
        return 0;
    }
    else if ((*(long *)((long)v9 + v8 + 9) != *(long *)((long)v1 + v8 + 9) || *(long *)((long)v9 + v8 + 0x11) != *(long *)((long)v1 + v8 + 0x11)) || *(int *)((long)v9 + v8 + 0x19) != *(int *)((long)v1 + v8 + 0x19))
      return 0;
    v8 += 0x20;
    v11 -= 1;
  } while (v11);
  return 1;
}

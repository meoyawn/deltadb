// Generated c pseudocode; not original source.
// Address: 0x105d68bd0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory27validate_checkpoint_packing(unsigned long *a0,void *a1,long *a2)
{
  unsigned long v1; // x15 | x17
  void *v2; // x10 | x20 | x9
  unsigned char v3; // w12
  char v4; // w13
  unsigned long v5; // tmp
  long *v6; // x11
  void *v7; // x0 | x10 | x20 | x21 | x9
  long v8; // x12 | x9
  unsigned long v9; // x10 | x11 | x12 | x14 | x16 | x23 | x8
  long v10; // x11
  long v11; // x12
  unsigned char v12; // b0 | d0 | h0 | s0 | w13
  unsigned long v13; // x10 | x12 | x13 | x14 | x19
  long v14; // x19
  unsigned long v15; // d2
  
  if (((long *)a1)[0x4d]) {
    v8 = *a2;
    v3 = *(unsigned char *)&a2[1];
    v9 = (unsigned long)v3 ^ ((unsigned long)(v8 * 0x517cc1b727220a95) >> 0x3b | v8 * 0x2f9836e4e44152a0);
    if (v3 != 1) { // branch-flip
      v9 = (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0) ^ 0x14;
      v9 = *(unsigned long *)((long)a2 + 9) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v9 = *(unsigned long *)((long)a2 + 0x11) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v13 = *(unsigned int *)((long)a2 + 0x19);
    }
    else {
      v9 = *(unsigned long *)((long)a2 + 9) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v13 = *(unsigned long *)((long)a2 + 0x11);
    }
    v9 = (v13 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v13 = ((unsigned long *)a1)[0x4b];
    v10 = ((long *)a1)[0x4a];
    v12 = v9 >> 0x39;
    if (v3 & 1) { // branch-flip
      v11 = 0;
      v9 &= v13;
      v15 = *(unsigned long *)(v10 + v9);
      v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
label_105d68c98:
      if (v1) {
        v5 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
        v14 = v10 + (v9 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v13) * -0x88;
        if (((v8 == *(long *)(v14 + -0x88)) && (*(char *)(v14 + -0x80))) && (*(long *)((long)a2 + 0x11) == *(long *)(v14 + -0x77) && *(long *)((long)a2 + 9) == *(long *)(v14 + -0x7f))) goto label_105d68dd4;
        v1 = v1 - 1 & v1;
        goto label_105d68c98;
      }
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
        v11 += 8;
        v9 = v9 + v11 & v13;
        v15 = *(unsigned long *)(v10 + v9);
        v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
        goto label_105d68c98;
      }
    }
    else {
      v11 = 0;
      v9 &= v13;
      v15 = *(unsigned long *)(v10 + v9);
      v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
label_105d68d3c:
      if (v1) {
        v5 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
        v14 = v10 + (v9 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v13) * -0x88;
        if (((v8 == *(long *)(v14 + -0x88)) && (!(*(unsigned char *)(v14 + -0x80) & 1))) && ((*(long *)((long)a2 + 9) == *(long *)(v14 + -0x7f) && *(long *)((long)a2 + 0x11) == *(long *)(v14 + -0x77)) && *(int *)((long)a2 + 0x19) == *(int *)(v14 + -0x6f))) goto label_105d68dd4;
        v1 = v1 - 1 & v1;
        goto label_105d68d3c;
      }
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
        v11 += 8;
        v9 = v9 + v11 & v13;
        v15 = *(unsigned long *)(v10 + v9);
        v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
        goto label_105d68d3c;
      }
    }
  }
  goto label_105d68ed4;
label_105d68dd4:
  if (*(unsigned int *)(v14 + -0x68) & 1) {
    v8 = -0x30;
    v2 = (void *)(v14 + -0x30);
    if (!*(int *)(v14 + -0x38)) {
      v8 = -0x60;
      v2 = (void *)(v14 + -0x60);
    }
    v9 = ((unsigned long *)v2)[1];
    v7 = *(void **)(v14 + v8);
    if (((unsigned long *)v2)[4] <= 1) {
      v9 = ((unsigned long *)v2)[4];
      v7 = v2;
    }
    v13 = a2[5];
    v6 = (long *)a2[4];
    if ((unsigned long)a2[8] <= 1) {
      v13 = a2[8];
      v6 = &a2[4];
    }
    if (v9 == v13) {
      if (v9) {
        v8 = 0;
        do {
          if ((*(long *)((long)v7 + v8) != *(long *)((long)v6 + v8)) || (v4 = ((char *)v7)[v8 + 8], v4 != ((char *)v6)[v8 + 8])) goto label_105d68ed4;
          if (v4) { // branch-flip
            if (*(long *)((long)v7 + v8 + 0x11) != *(long *)((long)v6 + v8 + 0x11) || *(long *)((long)v7 + v8 + 9) != *(long *)((long)v6 + v8 + 9)) goto label_105d68ed4;
          }
          else if ((*(long *)((long)v7 + v8 + 9) != *(long *)((long)v6 + v8 + 9) || *(long *)((long)v7 + v8 + 0x11) != *(long *)((long)v6 + v8 + 0x11)) || *(int *)((long)v7 + v8 + 0x19) != *(int *)((long)v6 + v8 + 0x19)) goto label_105d68ed4;
          v8 += 0x20;
          v9 -= 1;
        } while (v9);
      }
      if (!__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag15version_reaches((long)a1 + 0x158,v14 + -0x60,&a2[9])) {
        *a0 = 0;
        return;
      }
      v9 = *(unsigned long *)(v14 + -0x58);
      v2 = *(void **)(v14 + -0x60);
      if (*(unsigned long *)(v14 + -0x40) <= 1) {
        v9 = *(unsigned long *)(v14 + -0x40);
        v2 = (void *)(v14 + -0x60);
      }
      v13 = v9 << 5;
      if (2 <= v9) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,8);
        if (!v7)
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v13); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        memcpy(v7,v2,v13);
        a0[5] = v9;
        a0[1] = (unsigned long)v7;
        v8 = 8;
      }
      else {
        memcpy(&a0[1],v2,v13);
        v8 = 0x20;
      }
      *(unsigned long *)((long)a0 + v8 + 8) = v9;
      *a0 = 1;
      return;
    }
  }
label_105d68ed4:
  *a0 = 0;
  return;
}

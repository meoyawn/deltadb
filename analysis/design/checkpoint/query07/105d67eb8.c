// Generated c pseudocode; not original source.
// Address: 0x105d67eb8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory27checkpoint_packing_interval(long *a0,void *a1,long *a2) // return-dupe
{
  unsigned char v1; // w12
  char v2; // w12
  unsigned long *v3; // x11 | x9
  long *v4; // x22 | x24
  void *v5; // d3 | stack - 0xb0 | x0 | x22
  void *v6; // q0 | stack - 0x88 | x0 | x22
  void *v7; // x0 | x22
  long v8; // d0 | x10 | x8 | x9
  unsigned long *v9; // x9
  unsigned long v10; // stack - 0x90 | x10 | x11 | x12 | x14 | x16 | x25
  long v11; // q0 | x11
  long v12; // d1 | x12
  unsigned char v13; // b0 | d0 | h0 | s0 | w13
  unsigned long v14; // stack - 0x90 | x10 | x11 | x12 | x13 | x21 | x25 | x26 | x27
  void **v15; // x20
  long *v16; // x22 | x24
  long v17; // q1 | x23 | x24
  long *v18; // x24
  unsigned long v19; // stack - 0x68 | x15 | x17 | x23 | x26 | x27
  unsigned long v20; // x27
  char v21 [16]; // d2 | q2
  char v22 [16]; // d2 | q2
  long v23; // q3 | stack - 0xa8
  long v24; // d2 | stack - 0xa0
  long v25; // q2 | stack - 0x98
  unsigned long v26; // d0 | stack - 0x90 | x10 | x11 | x12 | x25
  long v27; // d1 | stack - 0x80
  long v28; // q1 | stack - 0x78
  long v29; // d0 | stack - 0x70
  unsigned long v30; // q0 | stack - 0x68 | x23 | x26 | x27
  
  if (((long *)a1)[0x4d]) {
    v8 = *a2;
    v1 = *(unsigned char *)&a2[1];
    v10 = (unsigned long)v1 ^ ((unsigned long)(v8 * 0x517cc1b727220a95) >> 0x3b | v8 * 0x2f9836e4e44152a0);
    if (v1 != 1) { // branch-flip
      v10 = (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0) ^ 0x14;
      v10 = *(unsigned long *)((long)a2 + 9) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v10 = *(unsigned long *)((long)a2 + 0x11) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v14 = *(unsigned int *)((long)a2 + 0x19);
    }
    else {
      v10 = *(unsigned long *)((long)a2 + 9) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v14 = *(unsigned long *)((long)a2 + 0x11);
    }
    v10 = (v14 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v14 = ((unsigned long *)a1)[0x4b];
    v11 = ((long *)a1)[0x4a];
    v13 = v10 >> 0x39;
    if (v1 & 1) { // branch-flip
      v12 = 0;
      v10 &= v14;
      *(unsigned long *)v21 = *(unsigned long *)(v11 + v10);
      *(unsigned long *)&v21[8] = 0;
      v19 = CONCAT17(-((unsigned char)(*(unsigned long *)v21 >> 0x38) == v13),CONCAT16(-((unsigned char)(*(unsigned long *)v21 >> 0x30) == v13),CONCAT15(-((unsigned char)(*(unsigned long *)v21 >> 0x28) == v13),CONCAT14(-((unsigned char)(*(unsigned long *)v21 >> 0x20) == v13),CONCAT13(-((unsigned char)(*(unsigned long *)v21 >> 0x18) == v13),CONCAT12(-((unsigned char)(*(unsigned long *)v21 >> 0x10) == v13),CONCAT11(-((unsigned char)(*(unsigned long *)v21 >> 8) == v13),-((unsigned char)*(unsigned long *)v21 == v13)))))))) & 0x8080808080808080;
label_105d67f8c:
      if (v19) {
        v20 = (v19 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v19 >> 7 & 0xff00ff00ff00ff) << 8;
        v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
        v17 = v11 + (v10 + ((unsigned long)LZCOUNT(v20 >> 0x20 | v20 << 0x20) >> 3) & v14) * -0x88;
        if (((v8 == *(long *)(v17 + -0x88)) && (*(char *)(v17 + -0x80))) && (*(long *)((long)a2 + 0x11) == *(long *)(v17 + -0x77) && *(long *)((long)a2 + 9) == *(long *)(v17 + -0x7f))) goto label_105d680c8;
        v19 = v19 - 1 & v19;
        goto label_105d67f8c;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v21,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v21,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v21,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v21,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v21,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v21,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v21,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v21,0) == '\xff')))))))),1) & 1)) {
        v12 += 8;
        v10 = v10 + v12 & v14;
        *(unsigned long *)v21 = *(unsigned long *)(v11 + v10);
        *(unsigned long *)&v21[8] = 0;
        v19 = CONCAT17(-((unsigned char)(*(unsigned long *)v21 >> 0x38) == v13),CONCAT16(-((unsigned char)(*(unsigned long *)v21 >> 0x30) == v13),CONCAT15(-((unsigned char)(*(unsigned long *)v21 >> 0x28) == v13),CONCAT14(-((unsigned char)(*(unsigned long *)v21 >> 0x20) == v13),CONCAT13(-((unsigned char)(*(unsigned long *)v21 >> 0x18) == v13),CONCAT12(-((unsigned char)(*(unsigned long *)v21 >> 0x10) == v13),CONCAT11(-((unsigned char)(*(unsigned long *)v21 >> 8) == v13),-((unsigned char)*(unsigned long *)v21 == v13)))))))) & 0x8080808080808080;
        goto label_105d67f8c;
      }
    }
    else {
      v12 = 0;
      v10 &= v14;
      *(unsigned long *)v22 = *(unsigned long *)(v11 + v10);
      *(unsigned long *)&v22[8] = 0;
      v19 = CONCAT17(-((unsigned char)(*(unsigned long *)v22 >> 0x38) == v13),CONCAT16(-((unsigned char)(*(unsigned long *)v22 >> 0x30) == v13),CONCAT15(-((unsigned char)(*(unsigned long *)v22 >> 0x28) == v13),CONCAT14(-((unsigned char)(*(unsigned long *)v22 >> 0x20) == v13),CONCAT13(-((unsigned char)(*(unsigned long *)v22 >> 0x18) == v13),CONCAT12(-((unsigned char)(*(unsigned long *)v22 >> 0x10) == v13),CONCAT11(-((unsigned char)(*(unsigned long *)v22 >> 8) == v13),-((unsigned char)*(unsigned long *)v22 == v13)))))))) & 0x8080808080808080;
label_105d68030:
      if (v19) {
        v20 = (v19 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v19 >> 7 & 0xff00ff00ff00ff) << 8;
        v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
        v17 = v11 + (v10 + ((unsigned long)LZCOUNT(v20 >> 0x20 | v20 << 0x20) >> 3) & v14) * -0x88;
        if (((v8 == *(long *)(v17 + -0x88)) && (!(*(unsigned char *)(v17 + -0x80) & 1))) && ((*(long *)((long)a2 + 9) == *(long *)(v17 + -0x7f) && *(long *)((long)a2 + 0x11) == *(long *)(v17 + -0x77)) && *(int *)((long)a2 + 0x19) == *(int *)(v17 + -0x6f))) goto label_105d680c8;
        v19 = v19 - 1 & v19;
        goto label_105d68030;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v22,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v22,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v22,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v22,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v22,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v22,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v22,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v22,0) == '\xff')))))))),1) & 1)) {
        v12 += 8;
        v10 = v10 + v12 & v14;
        *(unsigned long *)v22 = *(unsigned long *)(v11 + v10);
        *(unsigned long *)&v22[8] = 0;
        v19 = CONCAT17(-((unsigned char)(*(unsigned long *)v22 >> 0x38) == v13),CONCAT16(-((unsigned char)(*(unsigned long *)v22 >> 0x30) == v13),CONCAT15(-((unsigned char)(*(unsigned long *)v22 >> 0x28) == v13),CONCAT14(-((unsigned char)(*(unsigned long *)v22 >> 0x20) == v13),CONCAT13(-((unsigned char)(*(unsigned long *)v22 >> 0x18) == v13),CONCAT12(-((unsigned char)(*(unsigned long *)v22 >> 0x10) == v13),CONCAT11(-((unsigned char)(*(unsigned long *)v22 >> 8) == v13),-((unsigned char)*(unsigned long *)v22 == v13)))))))) & 0x8080808080808080;
        goto label_105d68030;
      }
    }
  }
label_105d681fc:
  *(char *)&a0[1] = 2;
  return;
label_105d680c8:
  if (*(unsigned int *)(v17 + -0x38) & 1) { // branch-flip
    if (*(long *)(v17 + -0x68) != 1) goto label_105d681fc;
    v8 = -0x30;
  }
  else {
    if (*(long *)(v17 + -0x68) != 1) goto label_105d681fc;
    v8 = -0x60;
  }
  v9 = (unsigned long *)(v17 + v8);
  v18 = (long *)(v17 + -0x60);
  v16 = (long *)*v18;
  v10 = v9[1];
  v3 = (unsigned long *)*v9;
  if ((unsigned long)v9[4] <= 1) {
    v10 = v9[4];
    v3 = v9;
  }
  v20 = *(unsigned long *)(v17 + -0x40);
  v19 = *(unsigned long *)(v17 + -0x58);
  v14 = v19;
  v4 = v16;
  if (v20 <= 1) {
    v14 = v20;
    v4 = v18;
  }
  if (v10 == v14) {
    if (v10) {
      v8 = 0;
      v14 = v10;
      do {
        if ((*(long *)((long)v3 + v8) != *(long *)((long)v4 + v8)) || (v2 = ((char *)v3)[v8 + 8], v2 != ((char *)v4)[v8 + 8])) goto label_105d681c8;
        if (v2) { // branch-flip
          if (*(long *)((long)v3 + v8 + 0x11) != *(long *)((long)v4 + v8 + 0x11) || *(long *)((long)v3 + v8 + 9) != *(long *)((long)v4 + v8 + 9)) goto label_105d681c8;
        }
        else if ((*(long *)((long)v3 + v8 + 9) != *(long *)((long)v4 + v8 + 9) || *(long *)((long)v3 + v8 + 0x11) != *(long *)((long)v4 + v8 + 0x11)) || *(int *)((long)v3 + v8 + 0x19) != *(int *)((long)v4 + v8 + 0x19)) goto label_105d681c8;
        v8 += 0x20;
        v14 -= 1;
      } while (v14);
    }
    goto label_105d681fc;
  }
label_105d681c8:
  v15 = &v5;
  v14 = v10 << 5;
  if (2 <= v10) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,8);
    if (!v7) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v14);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v15); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    memcpy(v7,v3,v14);
    v5 = v7;
    v20 = *(unsigned long *)(v17 + -0x40);
    v8 = 8;
    v16 = *(long **)(v17 + -0x60);
    v19 = *(unsigned long *)(v17 + -0x58);
    v26 = v10;
  }
  else {
    memcpy(v15,v3,v14);
    v8 = 0x20;
  }
  *(unsigned long *)((long)v15 + v8) = v10;
  if (v20 <= 1) {
    v19 = v20;
    v16 = v18;
  }
  v15 = (void **)(v19 << 5);
  if (2 <= v19) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v15,8);
    if (!v7)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v15);
    memcpy(v7,v16,(unsigned long)v15);
    v6 = v7;
    v8 = 8;
    v30 = v19;
  }
  else {
    memcpy(&v6,v16,(unsigned long)v15);
    v8 = 0x20;
  }
  *(unsigned long *)((long)&v6 + v8) = v19;
  v12 = *a2;
  v17 = a2[1];
  v8 = a2[2];
  v11 = a2[3];
  a0[4] = (long)v5;
  a0[5] = v23;
  a0[6] = v24;
  a0[7] = v25;
  *a0 = v12;
  a0[1] = v17;
  a0[2] = v8;
  a0[3] = v11;
  a0[8] = v26;
  a0[9] = (long)v6;
  a0[10] = v27;
  a0[0xb] = v28;
  a0[0xc] = v29;
  a0[0xd] = v30;
  return;
}

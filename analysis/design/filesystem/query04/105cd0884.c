// Generated c pseudocode; not original source.
// Address: 0x105cd0884; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb8worktree12desired_path(long *a0,void *a1,long *a2,long *a3,unsigned long a4,unsigned long a5) // return-dupe
{
  unsigned long v1; // x0 | x15
  long v2; // x11
  unsigned int v3; // w8
  unsigned char v4; // w12
  unsigned long v5; // tmp
  char v6 [16]; // d0 | q0 | stack - 0x58 | stack - 0x60 | stack - 0x70 | stack - 0x78 | stack - 0x90 | x1 | x8
  long v7; // d0 | stack - 0x60 | x0 | x8
  long v8; // stack - 0x60 | stack - 0x78 | x8
  unsigned long v9; // x9
  unsigned long v10; // x10 | x11
  long v11; // x12
  unsigned char v12; // b0 | d0 | h0 | s0 | w13
  unsigned long v13; // x11 | x13 | x14 | x16 | x17
  long v14; // x16
  unsigned long v15; // d2
  long v16; // stack - 0x50 | stack - 0x68 | stack - 0x80 | x8
  unsigned long v17; // stack - 0x70
  long v18; // stack - 0x68 | x8
  unsigned long v19; // q0 | stack - 0x58
  char v20 [16]; // q0 | stack - 0x50 | x8
  unsigned long v21; // stack - 0x40 | x8
  
  v3 = *(unsigned int *)&a3[4];
  if (((v3 == ((unsigned int *)a1)[0x2e]) && (*a3 == ((long *)a1)[0x13])) && (*(unsigned char *)&a3[1] == ((unsigned char *)a1)[0xa0])) {
    if (*(unsigned char *)&a3[1] & 1) { // branch-flip
      if (*(long *)((long)a3 + 0x11) == *(long *)((long)a1 + 0xa9) && *(long *)((long)a3 + 9) == *(long *)((long)a1 + 0xa1)) {
label_105cd08f4:
        *(unsigned __int128 *)v6 = ZEXT816(1) << 0x40;
        v16 = 0;
        v7 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v6,a4,a5);
        goto label_105cd0bf8;
      }
    }
    else if ((*(long *)((long)a3 + 9) == *(long *)((long)a1 + 0xa1) && *(long *)((long)a3 + 0x11) == *(long *)((long)a1 + 0xa9)) && *(int *)((long)a3 + 0x19) == *(int *)((long)a1 + 0xb1)) goto label_105cd08f4;
  }
  if (a2[3]) {
    v9 = *a3;
    v4 = *(unsigned char *)&a3[1];
    v10 = (unsigned long)v4 ^ ((unsigned long)(v9 * 0x517cc1b727220a95) >> 0x3b | v9 * 0x2f9836e4e44152a0);
    if (v4 != 1) { // branch-flip
      v10 = (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0) ^ 0x14;
      v10 = *(unsigned long *)((long)a3 + 9) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v10 = *(unsigned long *)((long)a3 + 0x11) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v13 = *(unsigned int *)((long)a3 + 0x19);
    }
    else {
      v10 = *(unsigned long *)((long)a3 + 9) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v13 = *(unsigned long *)((long)a3 + 0x11);
    }
    v13 ^= v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0;
    v13 = ((unsigned long)v3 ^ (v13 * 0x517cc1b727220a95 >> 0x3b | v13 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v2 = *a2;
    v10 = a2[1];
    v12 = v13 >> 0x39;
    if (v4 & 1) { // branch-flip
      v11 = 0;
      v13 &= v10;
      v15 = *(unsigned long *)(v2 + v13);
      v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
label_105cd0a1c:
      if (v1) {
        v5 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
        v14 = v2 + (v13 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v10) * -0xc0;
        if (((v3 == *(unsigned int *)(v14 + -0xa0)) && (v9 == *(long *)(v14 + -0xc0))) && ((*(char *)(v14 + -0xb8) && (*(long *)((long)a3 + 0x11) == *(long *)(v14 + -0xaf) && *(long *)((long)a3 + 9) == *(long *)(v14 + -0xb7))))) goto label_105cd0b9c;
        v1 = v1 - 1 & v1;
        goto label_105cd0a1c;
      }
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
        v11 += 8;
        v13 = v13 + v11 & v10;
        v15 = *(unsigned long *)(v2 + v13);
        v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
        goto label_105cd0a1c;
      }
    }
    else {
      v11 = 0;
      v13 &= v10;
      v15 = *(unsigned long *)(v2 + v13);
      v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
label_105cd0acc:
      if (v1) {
        v5 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
        v14 = v2 + (v13 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v10) * -0xc0;
        if (((v3 == *(unsigned int *)(v14 + -0xa0)) && (v9 == *(long *)(v14 + -0xc0))) && ((!(*(unsigned char *)(v14 + -0xb8) & 1) && ((*(long *)((long)a3 + 9) == *(long *)(v14 + -0xb7) && *(long *)((long)a3 + 0x11) == *(long *)(v14 + -0xaf)) && *(int *)((long)a3 + 0x19) == *(int *)(v14 + -0xa7))))) goto label_105cd0b9c;
        v1 = v1 - 1 & v1;
        goto label_105cd0acc;
      }
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
        v11 += 8;
        v13 = v13 + v11 & v10;
        v15 = *(unsigned long *)(v2 + v13);
        v1 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
        goto label_105cd0acc;
      }
    }
  }
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree7path_of(&v7,a1,a3);
  v8 = v7;
  if (v7 == -1) {
label_105cd0c34:
    *a0 = v8;
    return;
  }
  *(unsigned long *)&v6[8] = v19;
  *(unsigned long *)v6 = v7;
  v16 = *(unsigned long *)v20;
label_105cd0be0:
  v7 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v6,a4,a5);
label_105cd0bf8:
  if (!v7) {
    *a0 = *(unsigned long *)v6;
    a0[1] = *(unsigned long *)&v6[8];
    a0[2] = v16;
    return;
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v7);
  *a0 = -1;
  if (!*(unsigned long *)v6)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v6[8],*(unsigned long *)v6,1);
  return;
label_105cd0b9c:
  v7 = *(long *)(v14 + -0x30);
  v19 = *(unsigned long *)(v14 + -0x28);
  *(unsigned __int128 *)v20 = *(char (*)[16])(v14 + -0x20);
  v21 = *(unsigned long *)(v14 + -0x10);
  __RNvNtCs3D23YHuNlAj_7deltadb8worktree12desired_path(&v8,a1,a2,&v7,*(long *)(v14 + -0x98) + 0x10,*(unsigned long *)(v14 + -0x90));
  if (v8 == -1) goto label_105cd0c34;
  *(unsigned long *)&v6[8] = v17;
  *(unsigned long *)v6 = v8;
  v16 = v18;
  goto label_105cd0be0;
}

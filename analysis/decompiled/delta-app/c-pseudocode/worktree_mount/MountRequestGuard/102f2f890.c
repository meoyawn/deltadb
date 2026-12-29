// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountRequestGuard>::is_current
// Address: 0x102f2f890; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvMs5_Cs22YO9kUvf1T_14worktree_mountNtB5_17MountRequestGuard10is_current(void *a0)
{
  long *v1; // x23
  long v2; // x27
  long v3; // stack - 0x88 | x14
  long v4; // stack - 0xa0 | x12 | x23
  unsigned long v5; // stack - 0x98 | x15 | x28
  unsigned long v6; // x26
  long v7; // x28
  unsigned char v8; // w20
  void *v9; // x0 | x19
  bool v10; // tmpzr | w0 | zr
  int v11; // w0
  unsigned long v12; // stack - 0x98 | stack - 0xa8 | x1 | x3 | x8
  unsigned char v13; // b8 | d8 | h8 | s8 | w8
  long v14; // x25 | x8
  long v15; // stack - 0x90 | x1 | x10
  long v16; // stack - 0x80 | x16
  long v17; // x21
  unsigned long v18; // x22
  unsigned long v19; // x23 | x27
  unsigned long v20; // x24
  long v21; // stack - 0x78 | x10 | x27
  unsigned long v22; // d9
  
  v9 = a0;
  v17 = ((long *)a0)[0x19];
  v18 = *(unsigned long *)(v17 + 0x10);
  if (0x7fffffffffffffff <= v18)
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fb80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v21 = ((long *)a0)[0x36];
  *(unsigned long *)(v17 + 0x10) = v18 + 1;
  if (*(long *)(v17 + 0x30)) {
    v1 = (long *)((long)a0 + 0x139);
    a0 = (unsigned long)__RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyEB1R_(v17 + 0x38,(long)a0 + 0x130);
    v14 = *(long *)(v17 + 0x18);
    v5 = *(unsigned long *)(v17 + 0x20);
    v13 = (unsigned long)a0 >> 0x39;
    v3 = ((long *)v9)[0x2a];
    v6 = ((unsigned long *)v9)[0x2b];
    v16 = ((long *)v9)[0x26];
    v8 = ((unsigned char *)v9)[0x138];
    if (v8 & 1) { // branch-flip
      v15 = 0;
      v4 = *v1;
      v7 = *(long *)((long)v9 + 0x141);
      v20 = (unsigned long)a0 & v5;
      v22 = *(unsigned long *)(v14 + v20);
      v12 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v13),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v13),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v13),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v13),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v13),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v13),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v13),-((unsigned char)v22 == v13))))))));
      while( true ) {
        v12 &= 0x8080808080808080;
        if (v12) {
          do {
            v19 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
            v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
            v19 = v20 + ((unsigned long)LZCOUNT(v19 >> 0x20 | v19 << 0x20) >> 3) & v5;
            v2 = v14 + v19 * -0x90;
            if (((v3 == *(long *)(v2 + -0x70) && v6 == *(unsigned long *)(v2 + -0x68)) || ((v6 == *(unsigned long *)(v2 + -0x68) && (v11 = memcmp((void *)(v3 + 0x10),(void *)(*(long *)(v2 + -0x70) + 0x10),v6), !v11)))) && ((v16 == *(long *)(v2 + -0x90) && ((*(unsigned char *)(v2 + -0x88) == v8 && (v7 == *(long *)(v2 + -0x7f) && v4 == *(long *)(v2 + -0x87))))))) goto label_102f2fb2c;
            v12 = v12 - 1 & v12;
          } while (v12);
        }
        if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1) break;
        v15 += 8;
        v20 = v20 + v15 & v5;
        v22 = *(unsigned long *)(v14 + v20);
        v12 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v13),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v13),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v13),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v13),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v13),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v13),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v13),-((unsigned char)v22 == v13))))))));
      }
    }
    else {
      v15 = 0;
      v20 = (unsigned long)a0 & v5;
      v22 = *(unsigned long *)(v14 + v20);
      v12 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v13),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v13),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v13),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v13),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v13),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v13),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v13),-((unsigned char)v22 == v13))))))));
      while( true ) {
        v12 &= 0x8080808080808080;
        if (v12) {
          do {
            v19 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
            v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
            v19 = v20 + ((unsigned long)LZCOUNT(v19 >> 0x20 | v19 << 0x20) >> 3) & v5;
            v4 = v14 + v19 * -0x90;
            if ((((v3 == *(long *)(v4 + -0x70) && v6 == *(unsigned long *)(v4 + -0x68)) || ((v6 == *(unsigned long *)(v4 + -0x68) && (v11 = memcmp((void *)(v3 + 0x10),(void *)(*(long *)(v4 + -0x70) + 0x10),v6), !v11)))) && (v16 == *(long *)(v4 + -0x90))) && ((*(unsigned char *)(v4 + -0x88) == v8 && ((*(long *)((long)v9 + 0x139) == *(long *)(v4 + -0x87) && *(long *)((long)v9 + 0x141) == *(long *)(v4 + -0x7f)) && *(int *)((long)v9 + 0x149) == *(int *)(v4 + -0x77))))) goto label_102f2fb2c;
            v12 = v12 - 1 & v12;
          } while (v12);
        }
        if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1) break;
        v15 += 8;
        v20 = v20 + v15 & v5;
        v22 = *(unsigned long *)(v14 + v20);
        v12 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v13),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v13),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v13),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v13),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v13),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v13),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v13),-((unsigned char)v22 == v13))))))));
      }
    }
  }
label_102f2fbfc:
  v10 = 0;
label_102f2fc00:
  *(unsigned long *)(v17 + 0x10) = v18;
  return v10;
label_102f2fb2c:
  v14 += v19 * -0x90;
  if ((*(long *)(v14 + -0x10) == v21) && ((*(long *)(v14 + -0x60) == ((long *)v9)[0x2c] && (*(char *)(v14 + -0x58) == ((char *)v9)[0x168])))) {
    if (*(char *)(v14 + -0x58)) { // branch-flip
      if (*(long *)(v14 + -0x4f) == *(long *)((long)v9 + 0x171) && *(long *)(v14 + -0x57) == *(long *)((long)v9 + 0x169)) {
label_102f2fbac:
        if (((*(long *)(v14 + -0x18) == ((long *)v9)[0x35] && *(long *)(v14 + -0x20) == ((long *)v9)[0x34]) && (*(long *)(v14 + -0x40) == ((long *)v9)[0x30])) && (*(char *)(v14 + -0x38) == ((char *)v9)[0x188])) {
          if (*(char *)(v14 + -0x38)) // branch-flip
            v10 = *(long *)(v14 + -0x37) == *(long *)((long)v9 + 0x189) && *(long *)(v14 + -0x2f) == *(long *)((long)v9 + 0x191);
          else {
            v10 = 0;
            if (*(long *)(v14 + -0x37) == *(long *)((long)v9 + 0x189) && *(long *)(v14 + -0x2f) == *(long *)((long)v9 + 0x191))
              v10 = *(int *)(v14 + -0x27) == *(int *)((long)v9 + 0x199);
          }
          goto label_102f2fc00;
        }
      }
    }
    else if ((*(long *)(v14 + -0x57) == *(long *)((long)v9 + 0x169) && *(long *)(v14 + -0x4f) == *(long *)((long)v9 + 0x171)) && *(int *)(v14 + -0x47) == *(int *)((long)v9 + 0x179)) goto label_102f2fbac;
  }
  goto label_102f2fbfc;
}

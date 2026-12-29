// Generated c pseudocode; not original source.
// Address: 0x106114b30; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client39drain_confirmed_outgoing_history_deltas(void *a0,long *a1,unsigned long a2,long *a3) // return-dupe x4
{
  char *v1; // x0
  char (*v2)[16]; // x8
  unsigned long *v3; // x10
  long v4; // x12 | x20 | x25
  unsigned long v5; // x22
  unsigned long v6; // tmp
  char v7 [16]; // q0 | ram 0x1099441e0 | stack - 0x70 | stack - 0x90
  char v8 [16]; // q0 | stack - 0x70 | stack - 0x90 | x9
  long v9; // x1 | x11 | x9
  unsigned long v10; // x1
  unsigned long v11; // x1
  unsigned long v12; // x10 | x16
  long v13; // x11 | x23 | x9
  char v14; // w13
  unsigned long v15; // x10 | x13
  unsigned long v16; // x14 | x23
  unsigned char v17; // b0 | b1 | d0 | d1 | h0 | h1 | s0 | s1 | w24
  long v18; // x20 | x25
  char v19; // wzr
  unsigned long v20; // d0
  unsigned long v21; // d0 | x14 | x15
  unsigned long v22; // d0 | d2 | x1
  char v23 [16]; // q1 | ram 0x1099441f0 | stack - 0x60 | stack - 0x80
  char v24 [16]; // q0 | q1 | stack - 0x60 | stack - 0x80
  
  v9 = a3[2];
  if (!v9) {
    if (!*a3)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[1],*a3 << 5,8); // tail-call
    return;
  }
  v13 = *a3;
  v4 = a3[1];
  memcpy(&v7,&dat_1099441e0,0x10);
  memcpy(&v23,&dat_1099441f0,0x10);
  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v7,v9,v8,1);
  v18 = 0;
  do {
    v2 = (char (*)[16])(v4 + v18);
    *(unsigned __int128 *)v8 = *v2;
    *(unsigned __int128 *)v24 = v2[1];
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v7,v8);
    v18 += 0x20;
  } while (v9 * 0x20 - v18);
  v22 = v10;
  if (v13) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v13 << 5,8);
    v22 = v11;
  }
  memcpy(&v8,&v7,0x10);
  memcpy(&v24,&v23,0x10);
  if (*(char *)((long)a0 + 0x420)) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x420,v22,0xffffffff);
    v9 = ((long *)a0)[0x88];
  }
  else {
    *(char *)((long)a0 + 0x420) = '\x01';
    v9 = ((long *)a0)[0x88];
  }
  if (v9) {
    v9 = 0;
    v18 = *a1;
    v5 = a1[1];
    v16 = (v5 ^ ((unsigned long)(v18 * 0x517cc1b727220a95) >> 0x3b | v18 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v12 = ((unsigned long *)a0)[0x86];
    v13 = ((long *)a0)[0x85];
    v17 = v16 >> 0x39;
    v15 = v16 & v12;
    v22 = *(unsigned long *)(v13 + v15);
    v21 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v17),-((unsigned char)v22 == v17)))))))) & 0x8080808080808080;
label_106114c68:
    if (!v21) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1)) {
        v9 += 8;
        v15 = v15 + v9 & v12;
        v22 = *(unsigned long *)(v13 + v15);
        v21 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v17),-((unsigned char)v22 == v17)))))))) & 0x8080808080808080;
        goto label_106114c68;
      }
      goto label_106114cf4;
    }
    v6 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
    v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
    v4 = v13 + (v15 + ((unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 3) & v12) * -0x28;
    if (v5 != *(unsigned long *)(v4 + -0x20) || v18 != *(long *)(v4 + -0x28)) {
      v21 = v21 - 1 & v21;
      goto label_106114c68;
    }
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client20OutgoingHistoryDeltaE6retainNCNvMsY_BH_NtBH_6Client39drain_confirmed_outgoing_history_deltas0EBJ_(v4 + -0x18,a2,v8);
    if (!*(long *)(v4 + -8)) {
      v9 = 0;
      v15 = ((unsigned long *)a0)[0x86];
      v13 = ((long *)a0)[0x85];
      v16 &= v15;
      v22 = *(unsigned long *)(v13 + v16);
      v21 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v17),-((unsigned char)v22 == v17)))))))) & 0x8080808080808080;
      goto label_106114d7c;
    }
  }
label_106114cf4:
  v1 = &((char *)a0)[0x420];
  if (*v1 != '\x01') { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
    if (!*(unsigned long *)&v8[8])
      return;
  }
  else {
    *v1 = v19;
    if (!*(unsigned long *)&v8[8])
      return;
  }
  v9 = *(long *)&v8[8] * 0x21 + 0x29;
  if (!v9)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v8 + *(long *)&v8[8] * -0x20 + -0x20,v9,8);
  return;
label_106114d7c:
  if (!v21) {
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1)) {
      v9 += 8;
      v16 = v16 + v9 & v15;
      v22 = *(unsigned long *)(v13 + v16);
      v21 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v17),-((unsigned char)v22 == v17)))))))) & 0x8080808080808080;
      goto label_106114d7c;
    }
    goto label_106114cf4;
  }
  v12 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
  v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
  v12 = v16 + ((unsigned long)LZCOUNT(v12 >> 0x20 | v12 << 0x20) >> 3) & v15;
  v4 = v13 + v12 * -0x28;
  if (v5 == *(unsigned long *)(v4 + -0x20) && v18 == *(long *)(v4 + -0x28)) {
    v9 = ((long)(v12 * 0x28) >> 3) * -0x3333333333333333;
    v3 = (unsigned long *)(v13 + (v9 - 8U & v15));
    v22 = *v3;
    v20 = *(unsigned long *)(v13 + v9);
    v21 = CONCAT17(-((char)((unsigned long)v20 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v20 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v20 >> 8) == '\xff'),-((char)v20 == '\xff'))))))));
    v21 = (v21 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v21 & 0x5555555555555555) << 1;
    v21 = (v21 & 0xcccccccccccccccc) >> 2 | (v21 & 0x3333333333333333) << 2;
    v21 = (v21 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v21 & 0xf0f0f0f0f0f0f0f) << 4;
    v21 = (v21 & 0xff00ff00ff00ff00) >> 8 | (v21 & 0xff00ff00ff00ff) << 8;
    v21 = (v21 & 0xffff0000ffff0000) >> 0x10 | (v21 & 0xffff0000ffff) << 0x10;
    if (8 <= ((unsigned long)LZCOUNT(v21 >> 0x20 | v21 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff'))))))))) >> 3)) // branch-flip
      v14 = 0x80;
    else {
      ((long *)a0)[0x87] = ((long *)a0)[0x87] + 1;
      v14 = 0xff;
    }
    *(char *)(v13 + v9) = v14;
    *(char *)&v3[1] = v14;
    ((long *)a0)[0x88] = ((long *)a0)[0x88] + -1;
    if ((unsigned long)(*(long *)(v4 + -0x18) - 1U) <= 0xfffffffffffffffd)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v4 + -0x10),*(long *)(v4 + -0x18) << 6,8);
    goto label_106114cf4;
  }
  v21 = v21 - 1 & v21;
  goto label_106114d7c;
}

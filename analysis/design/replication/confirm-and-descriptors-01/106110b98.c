// Generated c pseudocode; not original source.
// Address: 0x106110b98; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client29queue_outgoing_history_deltas(void *a0,long *a1,unsigned long *a2,char (*a3)[16],unsigned long a4) // return-dupe
{
  char *v1; // x0
  unsigned long v2; // x21
  unsigned long v3; // x23 | x9
  unsigned long v4; // tmp
  unsigned char *v5; // tmp
  unsigned char v6; // tmp
  char (*v7)[16]; // x3
  unsigned long *v8; // x9
  long *v9; // x11
  unsigned long v10; // x12
  unsigned long v11; // stack - 0x98 | x13 | x14 | x15
  long v12; // d0 | x1 | x13 | x14
  unsigned long v13; // d0 | x14 | x15 | x17
  unsigned long v14; // x16
  long *v15; // x19
  unsigned char v16; // b0 | d0 | h0 | s0 | w20
  char v17; // wzr
  char v18 [16]; // d0 | q0 | q2 | stack - 0x60
  unsigned long v19; // d0
  long v20; // d0
  unsigned long v21; // q0
  unsigned long v22; // q1
  unsigned char v23; // b2
  unsigned char v24; // h2
  unsigned char v25; // s2
  unsigned char v26; // s2
  unsigned char v27; // d2
  unsigned char v28; // d2
  unsigned char v29; // d2
  unsigned char v30; // d2
  char v31 [16]; // q1 | q3 | stack - 0x50
  
  if (!a4)
    return;
  if (*(char *)((long)a0 + 0x420)) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x420,a1,0xffffffff);
  else {
    *(char *)((long)a0 + 0x420) = '\x01';
  }
  v12 = 0;
  v2 = *a1;
  v3 = a1[1];
  v11 = (v3 ^ ((unsigned long)(v2 * 0x517cc1b727220a95) >> 0x3b | v2 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v10 = ((unsigned long *)a0)[0x86];
  v9 = ((long **)a0)[0x85];
  v6 = v11 >> 0x38;
  v16 = v6 >> 1;
  v14 = v11 & v10;
  v5 = &((unsigned char *)v9)[v14];
  v23 = *v5;
  v24 = v5[1];
  v25 = v5[2];
  v26 = v5[3];
  v27 = v5[4];
  v28 = v5[5];
  v29 = v5[6];
  v30 = v5[7];
  v13 = CONCAT17(-(v30 == v16),CONCAT16(-(v29 == v16),CONCAT15(-(v28 == v16),CONCAT14(-(v27 == v16),CONCAT13(-(v26 == v16),CONCAT12(-(v25 == v16),CONCAT11(-(v24 == v16),-(v23 == v16)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v13) {
      if (!(NEON_umaxv(CONCAT17(-(v30 == 0xff),CONCAT16(-(v29 == 0xff),CONCAT15(-(v28 == 0xff),CONCAT14(-(v27 == 0xff),CONCAT13(-(v26 == 0xff),CONCAT12(-(v25 == 0xff),CONCAT11(-(v24 == 0xff),-(v23 == 0xff)))))))),1) & 1)) {
        v12 += 8;
        v14 = v14 + v12 & v10;
        v5 = &((unsigned char *)v9)[v14];
        v23 = *v5;
        v24 = v5[1];
        v25 = v5[2];
        v26 = v5[3];
        v27 = v5[4];
        v28 = v5[5];
        v29 = v5[6];
        v30 = v5[7];
        v13 = CONCAT17(-(v30 == v16),CONCAT16(-(v29 == v16),CONCAT15(-(v28 == v16),CONCAT14(-(v27 == v16),CONCAT13(-(v26 == v16),CONCAT12(-(v25 == v16),CONCAT11(-(v24 == v16),-(v23 == v16)))))))) & 0x8080808080808080;
        continue;
      }
      if (((long *)a0)[0x87]) { // branch-flip
        v11 = v10 & v11;
        v12 = *(long *)((long)v9 + v11);
        v13 = CONCAT17(-(v12 < 0),CONCAT16(-((char)((unsigned long)v12 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v12 >> 8) < '\0'),-((char)v12 < '\0'))))))));
      }
      else {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtNtBU_6client14history_resets17HistoryResetEventEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_((long)a0 + 0x428,1,(long)a0 + 0x448,1);
        v9 = ((long **)a0)[0x85];
        v10 = ((unsigned long *)a0)[0x86];
        v11 = v10 & v11;
        v12 = *(long *)((long)v9 + v11);
        v13 = CONCAT17(-(v12 < 0),CONCAT16(-((char)((unsigned long)v12 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v12 >> 8) < '\0'),-((char)v12 < '\0'))))))));
      }
      if (!v13) {
        v12 = 8;
        do {
          v11 = v11 + v12 & v10;
          v20 = *(long *)((long)v9 + v11);
          v13 = CONCAT17(-(v20 < 0),CONCAT16(-((char)((unsigned long)v20 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v20 >> 8) < '\0'),-((char)v20 < '\0'))))))));
          v12 += 8;
        } while (!v13);
      }
      v13 = (v13 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v13 & 0x5555555555555555) << 1;
      v13 = (v13 & 0xcccccccccccccccc) >> 2 | (v13 & 0x3333333333333333) << 2;
      v13 = (v13 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v13 & 0xf0f0f0f0f0f0f0f) << 4;
      v13 = (v13 & 0xff00ff00ff00ff00) >> 8 | (v13 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v11 = v11 + ((unsigned long)LZCOUNT(v13 >> 0x20 | v13 << 0x20) >> 3) & v10;
      v13 = ((char *)v9)[v11];
      if ('\0' <= ((char *)v9)[v11]) {
        v12 = *v9;
        v13 = CONCAT17(-(v12 < 0),CONCAT16(-((char)((unsigned long)v12 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v12 >> 8) < '\0'),-((char)v12 < '\0'))))))));
        v13 = (v13 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v13 & 0x5555555555555555) << 1;
        v13 = (v13 & 0xcccccccccccccccc) >> 2 | (v13 & 0x3333333333333333) << 2;
        v13 = (v13 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v13 & 0xf0f0f0f0f0f0f0f) << 4;
        v13 = (v13 & 0xff00ff00ff00ff00) >> 8 | (v13 & 0xff00ff00ff00ff) << 8;
        v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
        v11 = (unsigned long)LZCOUNT(v13 >> 0x20 | v13 << 0x20) >> 3;
        v13 = ((unsigned char *)v9)[v11];
      }
      ((unsigned char *)v9)[v11] = v6 >> 1;
      ((unsigned char *)v9)[(v11 - 8 & v10) + 8] = v6 >> 1;
      v15 = &v9[v11 * -5];
      v15[-5] = v2;
      v15[-4] = v3;
      v15[-3] = 0;
      v15[-2] = 8;
      v15[-1] = 0;
      *(long *)v18 = *(long *)*(char (*)[16])((long)a0 + 0x438) - (v13 & 1);
      *(long *)&v18[8] = ((long *)a0)[0x88] + 1;
      *(char (*)[16])((long)a0 + 0x438) = *(unsigned __int128 *)v18;
label_106110d08:
      v12 = v15[-1];
      if ((unsigned long)(v15[-3] - v12) < a4) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v15[-3],v12,a4,8,0x40);
        v12 = v15[-1];
      }
      v8 = (unsigned long *)(v15[-2] + v12 * 0x40);
      do {
        v22 = a2[1];
        v19 = a2[2];
        v21 = a2[3];
        v7 = &a3[2];
        *(unsigned __int128 *)v18 = *a3;
        v31 = a3[1];
        *v8 = *a2;
        v8[1] = v22;
        v8[2] = v19;
        v8[3] = v21;
        *(char (*)[16])&v8[4] = *(unsigned __int128 *)v18;
        *(char (*)[16])&v8[6] = v31;
        v12 += 1;
        v8 = &v8[8];
        a4 -= 1;
        a3 = v7;
      } while (a4);
      v15[-1] = v12;
      v1 = &((char *)a0)[0x420];
      if (*v1 == '\x01') {
        *v1 = v17;
        return;
      }
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0); // tail-call
      return;
    }
    v4 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
    v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
    v15 = &v9[(v14 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v10) * -5];
    if (v15[-4] == v3 && v15[-5] == v2) goto label_106110d08;
    v13 = v13 - 1 & v13;
  }
}

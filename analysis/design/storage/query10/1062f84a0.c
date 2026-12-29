// Generated c pseudocode; not original source.
// Address: 0x1062f84a0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(void *a0,unsigned long *a1) // early-return x2, return-dupe
{
  long *v1; // x8
  unsigned long v2; // x9
  void *v3; // pc
  long v4; // stack - 0xd0 | x19
  long *v5; // sp | stack - 0xc8 | w8 | x24 | x27 | x8
  char v6 [24]; // stack - 0x80
  unsigned long *v7; // x1
  unsigned long v8; // d0 | x10 | x12 | x13 | x8
  long v9; // d0 | x9
  unsigned long v10; // x10 | x11 | x28
  unsigned long v11; // x10
  unsigned long v12; // x12
  unsigned long v13; // x14
  long v14; // stack - 0xa8 | x19
  long v15; // d0 | stack - 0xd0 | tmp_ldxn | x11 | x19 | x28 | x8
  unsigned long v16; // stack - 0xa0 | x10 | x20
  void *v17; // stack - 0xc0 | x21
  unsigned long v18; // stack - 0xb8 | x22
  void *v19; // x0 | x23
  long *v20; // stack - 0xc8 | x24 | x27
  unsigned long v21; // stack - 0x90 | x25
  unsigned long *v22; // x1 | x26
  unsigned char v23; // b0 | d0 | h0 | s0 | w27
  unsigned long *v24; // x27
  char v25 [16]; // d0 | q0 | x1:x0
  unsigned long v26; // d2 | x0 | x21 | x23
  char v27 [16]; // q0 | stack - 0xc0 | x21
  unsigned long v28; // stack - 0xb8 | x22
  char v29 [16]; // q1 | stack - 0xb0
  long v30; // stack - 0xa8 | x19
  unsigned long v31; // stack - 0xa0 | x10 | x20
  char v32 [16]; // q2 | stack - 0x98 | x2
  unsigned long v33; // stack - 0x90 | x25
  long v34; // stack - 0x68 | x1 | x23
  
  v20 = (long *)*a1;
  v24 = (unsigned long *)&v20[2];
  if (0x7fffffffffffffff <= *v24) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
label_1062f88b0:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e2e8);
label_1062f88bc:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e148);
  }
  else {
    if (v20[5]) {
      ((char *)v20)[0x4b] = 1;
      return 0;
    }
    v15 = v20[4];
    v4 = v15;
    (**(void **)(((long *)a0)[7] + 0x118))(&v5,((unsigned long *)a0)[6],v15);
    if ((int)v5 != -1)
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v5);
    v17 = v27;
    if (v27 == (void *)0xffffffffffffffff)
      return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb7storage14MissingNodeRowE4fromB1n_(v15);
    v18 = v28;
    v1 = (long *)(((long *)a0)[0x23] + 0x18);
    *v1 = *v1 + 1;
    v1 = (long *)(((long *)a0)[0x23] + 0x20);
    *v1 = *v1 + v32;
    v8 = ((unsigned long *)a0)[4];
    v14 = v30;
    v16 = v31;
    v19 = a0;
    v21 = v33;
    v22 = a1;
    if (0x7fffffffffffffff <= v8) goto label_1062f88b0;
    ((long *)a0)[4] = v8 + 1;
    v15 = *(long *)(((long *)a0)[5] + 0x50);
    ((unsigned long *)a0)[4] = v8;
    if (*v24) goto label_1062f88bc;
    v20[2] = -1;
    if (!v20[5]) {
      *(unsigned __int128 *)v25 = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry11deserialize(*(unsigned short *)&v20[9],v31,v32);
      v34 = SUB168(*(unsigned __int128 *)v25,8);
      if (SUB168(*(unsigned __int128 *)v25,0) == 1) {
        v27 = CONCAT88(v28,__RNvXNtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB2_6NodeIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt);
        v5 = &v4;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109434cdd,&v5);
        v5 = (long *)0xffffffffffffffff;
        v26 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v6,&v5);
        *v24 = *v24 + 1;
        if (v17)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v17,1);
        if (!v30)
          return v26;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v30,1);
        return v26;
      }
      v20[5] = v34;
      if (!*(int *)&v20[3]) {
        *(unsigned int *)&v20[3] = 1;
        ((unsigned int *)v20)[7] = SUB164(v32,8);
      }
      *v24 = *v24 + 1;
      v8 = ((unsigned long *)a0)[4];
      if (v8 <= 0x7ffffffffffffffe) {
        ((long *)a0)[4] = v8 + 1;
        v9 = *(long *)(((long *)a0)[5] + 0x50);
        ((unsigned long *)a0)[4] = v8;
        if (v9 == v15) goto label_1062f8770;
        if (((long *)a0)[8]) goto label_1062f88f8;
        ((unsigned long *)a0)[8] = 0xffffffffffffffff;
        v15 = *v20;
        *v20 = v15 + 1;
        if (0 <= v15) {
          v15 = 0;
          v10 = (long)v24 * 0x517cc1b727220a95;
          v24 = (unsigned long *)(v10 >> 0x39);
          v1 = ((long **)a0)[9];
          v2 = ((unsigned long *)a0)[10];
          v23 = v10 >> 0x39;
          v12 = v10 & v2;
          v26 = *(unsigned long *)((long)v1 + v12);
          v8 = CONCAT17(-((unsigned char)((unsigned long)v26 >> 0x38) == v23),CONCAT16(-((unsigned char)((unsigned long)v26 >> 0x30) == v23),CONCAT15(-((unsigned char)((unsigned long)v26 >> 0x28) == v23),CONCAT14(-((unsigned char)((unsigned long)v26 >> 0x20) == v23),CONCAT13(-((unsigned char)((unsigned long)v26 >> 0x18) == v23),CONCAT12(-((unsigned char)((unsigned long)v26 >> 0x10) == v23),CONCAT11(-((unsigned char)((unsigned long)v26 >> 8) == v23),-((unsigned char)v26 == v23))))))));
          while( true ) {
            for (v8 = v8 & 0x8080808080808080; v5 = v20, v8; v8 = v8 - 1 & v8) {
              v13 = (v8 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v8 >> 7 & 0xff00ff00ff00ff) << 8;
              v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
              v13 = v12 + ((unsigned long)LZCOUNT(v13 >> 0x20 | v13 << 0x20) >> 3) & v2;
              if ((long *)v1[v13 * -2 + -2] == v20) {
                v15 = *v20;
                *v20 = v15 + -1;
                LORelease();
                if (v15 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v5);
                }
                if (*(int *)&v1[v13 * -2 + -1] != 1) goto label_1062f8760;
                *(unsigned int *)&v1[v13 * -2 + -1] = 2;
                goto label_1062f8760;
              }
            }
            if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v26 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v26 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v26 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v26 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v26 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v26 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v26 >> 8) == '\xff'),-((char)v26 == '\xff')))))))),1) & 1) break;
            v15 += 8;
            v12 = v12 + v15 & v2;
            v26 = *(unsigned long *)((long)v1 + v12);
            v8 = CONCAT17(-((unsigned char)((unsigned long)v26 >> 0x38) == v23),CONCAT16(-((unsigned char)((unsigned long)v26 >> 0x30) == v23),CONCAT15(-((unsigned char)((unsigned long)v26 >> 0x28) == v23),CONCAT14(-((unsigned char)((unsigned long)v26 >> 0x20) == v23),CONCAT13(-((unsigned char)((unsigned long)v26 >> 0x18) == v23),CONCAT12(-((unsigned char)((unsigned long)v26 >> 0x10) == v23),CONCAT11(-((unsigned char)((unsigned long)v26 >> 8) == v23),-((unsigned char)v26 == v23))))))));
          }
          if (!((long *)a0)[0xb]) goto label_1062f8904;
          v10 = v2 & v10;
          v15 = *(long *)((long)v1 + v10);
          v8 = CONCAT17(-(v15 < 0),CONCAT16(-((char)((unsigned long)v15 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v15 >> 8) < '\0'),-((char)v15 < '\0'))))))));
          goto label_1062f8708;
        }
        v3 = (void *)SoftwareBreakpoint(1,0x1062f8980); // jump-as-call
        return (*v3)(SUB168(*(unsigned __int128 *)v25,0),a1);
      }
      goto label_1062f88e0;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("Node is already loadedNode must be loaded to serializefailed to write the buffered data",0x2d,0x10994e1a8);
label_1062f88e0:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e300);
  a1 = v7;
  a0 = v19;
  do {
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e318,a1);
label_1062f88f8:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e330);
    v10 = v11;
label_1062f8904:
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcNodeHandleNtBU_9DirtyKindEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1L_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBW_((long)a0 + 0x48,1,(long)a0 + 0x68,1);
    v1 = ((long **)a0)[9];
    v2 = ((unsigned long *)a0)[10];
    v10 = v2 & v10;
    v15 = *(long *)((long)v1 + v10);
    v8 = CONCAT17(-(v15 < 0),CONCAT16(-((char)((unsigned long)v15 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v15 >> 8) < '\0'),-((char)v15 < '\0'))))))));
    a1 = v22;
    v33 = v21;
label_1062f8708:
    if (!v8) {
      v15 = 8;
      do {
        v10 = v10 + v15 & v2;
        v9 = *(long *)((long)v1 + v10);
        v8 = CONCAT17(-(v9 < 0),CONCAT16(-((char)((unsigned long)v9 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v9 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v9 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v9 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v9 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v9 >> 8) < '\0'),-((char)v9 < '\0'))))))));
        v15 += 8;
      } while (!v8);
    }
    v8 = (v8 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v8 & 0x5555555555555555) << 1;
    v8 = (v8 & 0xcccccccccccccccc) >> 2 | (v8 & 0x3333333333333333) << 2;
    v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
    v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
    v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
    v8 = v10 + ((unsigned long)LZCOUNT(v8 >> 0x20 | v8 << 0x20) >> 3) & v2;
    v10 = ((char *)v1)[v8];
    if ('\0' <= ((char *)v1)[v8]) {
      v15 = *v1;
      v8 = CONCAT17(-(v15 < 0),CONCAT16(-((char)((unsigned long)v15 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v15 >> 8) < '\0'),-((char)v15 < '\0'))))))));
      v8 = (v8 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v8 & 0x5555555555555555) << 1;
      v8 = (v8 & 0xcccccccccccccccc) >> 2 | (v8 & 0x3333333333333333) << 2;
      v8 = (v8 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v8 & 0xf0f0f0f0f0f0f0f) << 4;
      v8 = (v8 & 0xff00ff00ff00ff00) >> 8 | (v8 & 0xff00ff00ff00ff) << 8;
      v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
      v8 = (unsigned long)LZCOUNT(v8 >> 0x20 | v8 << 0x20) >> 3;
      v10 = ((unsigned char *)v1)[v8];
    }
    ((char *)v1)[v8] = (char)v24;
    ((char *)v1)[(v8 - 8 & v2) + 8] = (char)v24;
    v1[v8 * -2 + -2] = (long)v20;
    *(unsigned int *)&v1[v8 * -2 + -1] = 2;
    *(int *)((long)v1 + v8 * -0x10 + -4) = v33;
    *(long *)v25 = ((long *)a0)[0xb] - (v10 & 1);
    *(long *)&v25[8] = ((long *)a0)[0xc] + 1;
    *(char (*)[16])((long)a0 + 0x58) = *(unsigned __int128 *)v25;
    v22 = a1;
label_1062f8760:
    ((long *)a0)[8] = ((long *)a0)[8] + 1;
    v8 = ((unsigned long *)a0)[4];
label_1062f8770:
    v21 = v33;
  } while (v8);
  ((unsigned long *)a0)[4] = 0xffffffffffffffff;
  __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState12clock_insert(((unsigned long *)a0)[5],a1);
  ((long *)a0)[4] = ((long *)a0)[4] + 1;
  if (v17)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v17,1);
  if (!v14)
    return 0;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v14,1);
  return 0;
}

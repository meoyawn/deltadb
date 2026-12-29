// Generated c pseudocode; not original source.
// Address: 0x105ebd3b8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsj_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_22InMemoryStorageBackendNtB5_14StorageBackend23history_version_reaches(unsigned int *a0,char *a1,long *a2,long *a3,char (*a4)[16]) // return-dupe x2
{
  unsigned long *v1; // x8 | x9
  unsigned long v2; // x10 | x15 | x2 | x8
  long v3; // x10
  char v4 [16]; // q0 | stack - 0x68 | stack - 0x70 | stack - 0xa0 | x0 | x1 | x8
  char v5 [16]; // d0 | q0 | ram 0x10993c138 | stack - 0x90 | w28 | w9
  long v6; // d0 | stack - 0x90 | stack - 0xc0 | x9
  long v7; // stack - 0x70 | x0 | x8
  bool v8; // tmpzr | zr
  int v9; // w0 | w8
  unsigned long v10; // d0 | stack - 0x90 | x0 | x14 | x22
  long *v11; // x0 | x19
  unsigned int v12; // w8
  unsigned long v13; // x2 | x8
  long v14; // x20 | x8
  unsigned char v15; // b0 | d0 | h0 | s0 | stack - 0x88 | w11 | w28
  long v16; // x16 | x19 | x20 | x21 | x25
  char (*v17)[16]; // x20 | x22 | x23 | x24 | x3 | x9
  char (*v18)[16]; // x20 | x23 | x3 | x9
  long v19; // x1 | x21 | x25
  long *v20; // stack - 0xe8 | x10 | x2 | x26
  unsigned long v21; // stack - 0xc8 | x11 | x2 | x27 | x9
  unsigned long v22; // stack - 0xc8 | x11 | x27 | x9
  unsigned int v23; // w28
  char v24; // wzr
  unsigned long v25; // d2
  char v26 [16]; // stack - 0x90 | x1:x0
  long v27; // q0 | stack - 0x88 | stack - 0xb8 | x9
  char v28 [16]; // q0 | q1 | ram 0x10993c148 | stack - 0x80 | stack - 0xb0
  char v29 [16]; // q1 | ram 0x10993c148 | stack - 0x80
  long v30; // stack - 0x68 | x1
  
  v2 = *(unsigned long *)&(*a4)[8];
  v18 = *(char (**)[16])*a4;
  if (*(unsigned long *)a4[2] <= 1) {
    v2 = *(unsigned long *)a4[2];
    v18 = a4;
  }
  v19 = v2 * 0x20;
  v22 = a3[1];
  v20 = (long *)*a3;
  if ((unsigned long)a3[4] <= 1) {
    v22 = a3[4];
    v20 = a3;
  }
  if (v22) { // branch-flip
    if (v22 != 1) { // branch-flip
      v17 = v18;
      do {
        if (v17 == &v18[v2 * 2]) goto label_105ebd488;
        v16 = 0;
        v10 = *(unsigned long *)*v17;
        *(unsigned __int128 *)v29 = v17[1];
        v5[8] = (unsigned char)*(unsigned long *)&(*v17)[8];
        v15 = v5[8];
        v21 = v22;
        *(unsigned __int128 *)v5 = *v17;
        do {
          v14 = (v21 >> 1) + v16;
          v1 = (unsigned long *)&v20[v14 * 4];
          v13 = *v1;
          v12 = v10 < v13;
          if (v13 < v10)
            v12 = 0xffffffff;
          v23 = v15;
          if (v13 == v10) {
            v12 = *(unsigned char *)&v1[1] - v23;
            if (!v12) {
              v13 = 0x10;
              if (!*(unsigned char *)&v1[1])
                v13 = 0x14;
              v9 = memcmp((void *)((long)v1 + 9),&v5[9],v13);
              v12 = 0 < v9;
              if (v9 <= -1)
                v12 = 0xffffffff;
            }
          }
          if ((v12 & 0xff) != 1)
            v16 = v14;
          v21 -= v21 >> 1;
        } while (2 <= v21);
        v1 = (unsigned long *)&v20[v16 * 4];
        if ((*v1 != v10) || (*(unsigned char *)&v1[1] != v23)) break;
        v17 = &v17[2];
        v21 = 0x10;
        if (!v23)
          v21 = 0x14;
      } while (!memcmp((void *)((long)v1 + 9),&v5[9],v21));
    }
    else {
      v16 = v19;
      v17 = v18;
      do {
        if (!v16) goto label_105ebd488;
        v26 = *v17;
        *(unsigned __int128 *)v29 = v17[1];
        memcpy(&v5,&v26,0x10);
        if (*v20 != *(long *)*v17) break;
        v5[8] = (char)*(unsigned long *)&(*v17)[8];
        v8 = (unsigned char)*(char *)&v20[1] != v5[8];
        if (v8) break;
        v17 = &v17[2];
        v2 = 0x10;
        if (!*(char *)&v20[1])
          v2 = 0x14;
        v16 -= 0x20;
      } while (!memcmp((void *)((long)v20 + 9),&v5[9],v2));
    }
  }
  else if (!v2) {
label_105ebd488:
    *(char *)&a0[1] = 1;
    *a0 = 0xffffffff;
    return;
  }
  if (*a1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1);
    v16 = *(long *)&a1[0x18];
    v14 = *(long *)(v16 + 0x28);
  }
  else {
    *a1 = '\x01';
    v16 = *(long *)&a1[0x18];
    v14 = *(long *)(v16 + 0x28);
  }
  if (v14) {
    v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(v16 + 0x30,a2);
    v14 = 0;
    v3 = *(long *)(v16 + 0x10);
    v21 = *(unsigned long *)(v16 + 0x18);
    v15 = v10 >> 0x39;
    v10 &= v21;
    v25 = *(unsigned long *)(v3 + v10);
    v2 = CONCAT17(-((unsigned char)((unsigned long)v25 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v25 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v25 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v25 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v25 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v25 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v25 >> 8) == v15),-((unsigned char)v25 == v15)))))))) & 0x8080808080808080;
    while( true ) {
      if (v2) {
        v13 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
        v16 = v3 + (v10 + ((unsigned long)LZCOUNT(v13 >> 0x20 | v13 << 0x20) >> 3) & v21) * -0x18;
        if (!(a2[1] == *(long *)(v16 + -0x10) && *a2 == *(long *)(v16 + -0x18))) {
          v2 = v2 - 1 & v2;
          continue;
        }
        __RNvMse_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_15InMemoryHistory9reachable(&v6,*(long *)(v16 + -8) + 0x10,a3);
        goto label_105ebd6e4;
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v25 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v25 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v25 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v25 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v25 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v25 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v25 >> 8) == '\xff'),-((char)v25 == '\xff')))))))),1) & 1) break;
      v14 += 8;
      v10 = v10 + v14 & v21;
      v25 = *(unsigned long *)(v3 + v10);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v25 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v25 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v25 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v25 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v25 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v25 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v25 >> 8) == v15),-((unsigned char)v25 == v15)))))))) & 0x8080808080808080;
    }
  }
  v11 = (long *)(*dat_1099fcff8)();
  if (*(char *)&v11[2] != '\x01') { // branch-flip
    v26 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v30 = SUB168(v26,8);
    v7 = SUB168(v26,0);
    v11[1] = v30;
    *(char *)&v11[2] = 1;
  }
  else {
    v7 = *v11;
    v30 = v11[1];
  }
  *v11 = v7 + 1;
  memcpy(&v5,&dat_10993c138,0x10);
  memcpy(&v29,&dat_10993c148,0x10);
  if (v22) {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(v5,v22,&v7,1);
    do {
      v6 = *v20;
      v27 = v20[1];
      *(unsigned __int128 *)v28 = *(char (*)[16])&v20[2];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBR_(v5,&v6);
      v20 = &v20[4];
      v22 -= 1;
    } while (v22);
  }
  v6 = *(unsigned long *)v5;
  v27 = *(unsigned long *)&v5[8];
  memcpy(&v28,&v29,0x10);
  *(unsigned long *)&v4[8] = v30;
  *(unsigned long *)v4 = v7;
label_105ebd6e4:
  do {
    v16 = v19;
    if (!v16) break;
    v17 = &v18[2];
    *(unsigned __int128 *)v5 = *v18;
    *(unsigned __int128 *)v29 = v18[1];
    v18 = v17;
    v19 = v16 + -0x20;
  } while (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE12contains_keyBO_EBS_(&v6,v5) & 1);
  *(bool *)&a0[1] = v16 == 0;
  *a0 = 0xffffffff;
  v19 = v27 * 0x21 + 0x29;
  if (v27 && v19)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6 + v27 * -0x20 + -0x20,v19,8);
  if (*a1 == '\x01') {
    *a1 = v24;
    return;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
  return;
}

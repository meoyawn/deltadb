// Generated c pseudocode; not original source.
// Address: 0x105e4f8b0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMse_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_15InMemoryHistory9reachable(unsigned long *a0,void *a1,unsigned long *a2) // return-dupe x2
{
  unsigned long *v1; // x10 | x9
  char (*v2)[16]; // x8
  unsigned long v3; // x12 | x15
  unsigned long v4; // tmp
  char v5 [16]; // q0 | stack - 0x100 | stack - 0xf8
  char v6 [16]; // q0 | stack - 0x100 | stack - 0xf8
  unsigned long v7; // stack - 0xe8 | x10 | x20 | x23 | x28 | x8 | x9
  char v8 [16]; // d0 | q0 | ram 0x10993c138 | stack - 0x120
  char v9 [16]; // q0 | q1 | stack - 0x90 | stack - 0xb0 | stack - 0xd0
  char v10 [16]; // q1 | stack - 0x90 | stack - 0xb0 | stack - 0xd0
  unsigned long v11; // stack - 0xe8 | x10 | x20 | x23 | x28 | x8 | x9
  long *v12; // x0 | x20
  long v13; // stack - 0xe0 | x0 | x22
  unsigned long v14; // x0 | x10 | x11 | x13 | x23 | x9
  unsigned char v15; // b0 | d0 | h0 | s0 | w8
  long v16; // x10 | x8
  long v17; // x14
  unsigned long v18; // stack - 0xd8 | stack - 0xe8 | x10 | x20 | x23 | x8 | x9
  long v19; // x21 | x23 | x26
  unsigned long v20; // stack - 0xe8 | x10 | x20 | x23 | x25 | x8 | x9
  unsigned long *v21; // x14 | x2 | x22 | x27 | x8 | x9
  unsigned long *v22; // x11 | x27
  unsigned long v23; // q0
  unsigned long v24; // d1
  char v25 [16]; // d1 | q1
  char v26 [16]; // d1 | q1 | x1:x0
  unsigned long v27; // q1
  char v28 [16]; // d1 | q1 | ram 0x10993c148 | stack - 0x110
  long v29; // d0 | stack - 0x100 | x0 | x8
  long v30; // q0 | stack - 0xf8 | x1
  long v31; // stack - 0xe0 | x0 | x22
  unsigned long v32; // stack - 0xd8 | x20
  char v33 [16]; // q0 | stack - 0x80 | stack - 0xa0 | stack - 0xc0
  long v34; // stack - 0xb0 | x8
  unsigned char v35; // stack - 0xa8 | w9
  undefined7 v36; // stack - 0xa7
  char v37; // stack - 0xa0
  long v38; // stack - 0x9f | x11 | x16
  int v39; // stack - 0x97 | w0
  undefined3 v40; // stack - 0x93
  char v41 [16]; // q0 | q1 | stack - 0x80 | stack - 0xa0 | stack - 0xc0
  
  v12 = (long *)(*dat_1099fcff8)();
  if (*(char *)&v12[2] != '\x01') { // branch-flip
    *(unsigned __int128 *)v26 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v30 = SUB168(*(unsigned __int128 *)v26,8);
    v29 = SUB168(*(unsigned __int128 *)v26,0);
    v12[1] = v30;
    *(char *)&v12[2] = 1;
  }
  else {
    v29 = *v12;
    v30 = v12[1];
  }
  *v12 = v29 + 1;
  memcpy(&v8,&dat_10993c138,0x10);
  memcpy(&v28,&dat_10993c148,0x10);
  v18 = a2[1];
  v21 = (unsigned long *)*a2;
  if ((unsigned long)a2[4] <= 1) {
    v18 = a2[4];
    v21 = a2;
  }
  if (!v18) {
    *(unsigned long *)v8 = SUB168(dat_10993c138,0);
    *(unsigned long *)&v8[8] = SUB168(dat_10993c138,8);
    *(unsigned long *)v28 = SUB168(dat_10993c148,0);
    *(unsigned long *)&v28[8] = SUB168(dat_10993c148,8);
    *a0 = *(unsigned long *)v8;
    a0[1] = *(unsigned long *)&v8[8];
    a0[2] = *(unsigned long *)v28;
    a0[3] = *(unsigned long *)&v28[8];
    a0[4] = v29;
    a0[5] = v30;
    return;
  }
  v19 = v18 * 0x20;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,8);
  if (!v13)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v19); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v16 = 0;
  v20 = v18;
  do {
    v1 = (unsigned long *)((long)v21 + v16);
    v22 = (unsigned long *)(v13 + v16);
    v23 = v1[1];
    v24 = v1[2];
    v27 = v1[3];
    *v22 = *v1;
    v22[1] = v23;
    v22[2] = v24;
    v22[3] = v27;
    v16 += 0x20;
    v20 -= 1;
  } while (v20);
  v31 = v13;
  v11 = v18;
  if (((long *)a1)[0x2b]) {
    v19 = ((long *)a1)[0x28];
    v20 = ((unsigned long *)a1)[0x29];
label_105e4f98c:
    v7 = v11;
    v18 -= 1;
    v2 = (char (*)[16])(v13 + v18 * 0x20);
    *(unsigned __int128 *)v10 = *v2;
    *(unsigned __int128 *)v33 = v2[1];
    v36 = SUB167(*(unsigned __int128 *)v10,9);
    v35 = SUB161(*(unsigned __int128 *)v10,8);
    v34 = SUB168(*(unsigned __int128 *)v10,0);
    v40 = SUB163(*(unsigned __int128 *)v33,0xd);
    v39 = SUB164(*(unsigned __int128 *)v33,9);
    v38 = SUB168(*(unsigned __int128 *)v33,1);
    v37 = SUB161(*(unsigned __int128 *)v33,0);
    v32 = v18;
    memcpy(&v9,&v10,0x10);
    memcpy(&v41,&v33,0x10);
    if (!__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBR_(v8,v9)) {
      v14 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdEB1J_((long)a1 + 0x160,v10);
      v15 = v14 >> 0x39;
      if (v35 & 1) { // branch-flip
        v16 = 0;
        v14 &= v20;
        *(unsigned long *)v25 = *(unsigned long *)(v19 + v14);
        *(unsigned long *)&v25[8] = 0;
        v3 = CONCAT17(-((unsigned char)(*(unsigned long *)v25 >> 0x38) == v15),CONCAT16(-((unsigned char)(*(unsigned long *)v25 >> 0x30) == v15),CONCAT15(-((unsigned char)(*(unsigned long *)v25 >> 0x28) == v15),CONCAT14(-((unsigned char)(*(unsigned long *)v25 >> 0x20) == v15),CONCAT13(-((unsigned char)(*(unsigned long *)v25 >> 0x18) == v15),CONCAT12(-((unsigned char)(*(unsigned long *)v25 >> 0x10) == v15),CONCAT11(-((unsigned char)(*(unsigned long *)v25 >> 8) == v15),-((unsigned char)*(unsigned long *)v25 == v15)))))))) & 0x8080808080808080;
label_105e4f9fc:
        if (v3) {
          v4 = (v3 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v3 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v17 = v19 + (v14 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v20) * -200;
          if (((v34 == *(long *)(v17 + -200)) && (*(unsigned char *)(v17 + -0xc0) == v35)) && (v38 == *(long *)(v17 + -0xb7) && CONCAT17(v37,v36) == *(long *)(v17 + -0xbf))) goto label_105e4fb48;
          v3 = v3 - 1 & v3;
          goto label_105e4f9fc;
        }
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v25,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v25,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v25,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v25,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v25,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v25,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v25,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v25,0) == '\xff')))))))),1) & 1)) {
          v16 += 8;
          v14 = v14 + v16 & v20;
          *(unsigned long *)v25 = *(unsigned long *)(v19 + v14);
          *(unsigned long *)&v25[8] = 0;
          v3 = CONCAT17(-((unsigned char)(*(unsigned long *)v25 >> 0x38) == v15),CONCAT16(-((unsigned char)(*(unsigned long *)v25 >> 0x30) == v15),CONCAT15(-((unsigned char)(*(unsigned long *)v25 >> 0x28) == v15),CONCAT14(-((unsigned char)(*(unsigned long *)v25 >> 0x20) == v15),CONCAT13(-((unsigned char)(*(unsigned long *)v25 >> 0x18) == v15),CONCAT12(-((unsigned char)(*(unsigned long *)v25 >> 0x10) == v15),CONCAT11(-((unsigned char)(*(unsigned long *)v25 >> 8) == v15),-((unsigned char)*(unsigned long *)v25 == v15)))))))) & 0x8080808080808080;
          goto label_105e4f9fc;
        }
      }
      else {
        v16 = 0;
        v14 &= v20;
        *(unsigned long *)v26 = *(unsigned long *)(v19 + v14);
        *(unsigned long *)&v26[8] = 0;
        v3 = CONCAT17(-((unsigned char)(*(unsigned long *)v26 >> 0x38) == v15),CONCAT16(-((unsigned char)(*(unsigned long *)v26 >> 0x30) == v15),CONCAT15(-((unsigned char)(*(unsigned long *)v26 >> 0x28) == v15),CONCAT14(-((unsigned char)(*(unsigned long *)v26 >> 0x20) == v15),CONCAT13(-((unsigned char)(*(unsigned long *)v26 >> 0x18) == v15),CONCAT12(-((unsigned char)(*(unsigned long *)v26 >> 0x10) == v15),CONCAT11(-((unsigned char)(*(unsigned long *)v26 >> 8) == v15),-((unsigned char)*(unsigned long *)v26 == v15)))))))) & 0x8080808080808080;
label_105e4faa4:
        if (v3) {
          v4 = (v3 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v3 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v17 = v19 + (v14 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v20) * -200;
          if (((v34 == *(long *)(v17 + -200)) && (*(unsigned char *)(v17 + -0xc0) == v35)) && ((CONCAT17(v37,v36) == *(long *)(v17 + -0xbf) && v38 == *(long *)(v17 + -0xb7)) && v39 == *(int *)(v17 + -0xaf))) goto label_105e4fb48;
          v3 = v3 - 1 & v3;
          goto label_105e4faa4;
        }
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v26,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v26,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v26,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v26,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v26,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v26,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v26,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v26,0) == '\xff')))))))),1) & 1)) {
          v16 += 8;
          v14 = v14 + v16 & v20;
          *(unsigned long *)v26 = *(unsigned long *)(v19 + v14);
          *(unsigned long *)&v26[8] = 0;
          v3 = CONCAT17(-((unsigned char)(*(unsigned long *)v26 >> 0x38) == v15),CONCAT16(-((unsigned char)(*(unsigned long *)v26 >> 0x30) == v15),CONCAT15(-((unsigned char)(*(unsigned long *)v26 >> 0x28) == v15),CONCAT14(-((unsigned char)(*(unsigned long *)v26 >> 0x20) == v15),CONCAT13(-((unsigned char)(*(unsigned long *)v26 >> 0x18) == v15),CONCAT12(-((unsigned char)(*(unsigned long *)v26 >> 0x10) == v15),CONCAT11(-((unsigned char)(*(unsigned long *)v26 >> 8) == v15),-((unsigned char)*(unsigned long *)v26 == v15)))))))) & 0x8080808080808080;
          goto label_105e4faa4;
        }
      }
    }
    goto label_105e4f988;
  }
  v20 = v18;
  do {
    v19 -= 0x20;
    v20 -= 1;
    *(unsigned __int128 *)v9 = *(char (*)[16])(v13 + v19);
    *(unsigned __int128 *)v41 = ((char (*)[16])(v13 + v19))[1];
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBR_(v8,v9);
  } while (v20);
  v32 = 0;
  *a0 = *(unsigned long *)v8;
  a0[1] = *(unsigned long *)&v8[8];
  *(char (*)[16])&a0[2] = *(unsigned __int128 *)v28;
  *(unsigned long *)&v6[8] = v30;
  *(unsigned long *)v6 = v29;
  *(char (*)[16])&a0[4] = *(unsigned __int128 *)v6;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v18 << 5,8); // return-dupe
  return;
label_105e4fb48:
  v14 = *(unsigned long *)(v17 + -0x20);
  v21 = *(unsigned long **)(unsigned long *)(v17 + -0x28);
  if (*(unsigned long *)(v17 + -8) <= 1) {
    v14 = *(unsigned long *)(v17 + -8);
    v21 = (unsigned long *)(v17 + -0x28);
  }
  if (v14 <= v7 - v18) { // branch-flip
    v32 = v18;
    if (!v14) goto label_105e4f984;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v11,v18,v14,8,0x20);
    v13 = v31;
  }
  v16 = v32 << 5;
  v18 = v14 + v32;
  do {
    v1 = (unsigned long *)(v13 + v16);
    v22 = &v21[4];
    v23 = v21[1];
    v24 = v21[2];
    v27 = v21[3];
    *v1 = *v21;
    v1[1] = v23;
    v1[2] = v24;
    v1[3] = v27;
    v16 += 0x20;
    v14 -= 1;
    v21 = v22;
  } while (v14);
label_105e4f984:
  v32 = v18;
label_105e4f988:
  if (!v18) goto label_105e4fbb4;
  goto label_105e4f98c;
label_105e4fbb4:
  *a0 = *(unsigned long *)v8;
  a0[1] = *(unsigned long *)&v8[8];
  *(char (*)[16])&a0[2] = *(unsigned __int128 *)v28;
  *(unsigned long *)&v5[8] = v30;
  *(unsigned long *)v5 = v29;
  *(char (*)[16])&a0[4] = *(unsigned __int128 *)v5;
  v18 = v11;
  if (!v11)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v18 << 5,8);
  return;
}

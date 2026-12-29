// Generated c pseudocode; not original source.
// Address: 0x1062f9748; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsh_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction20storage_invalidation(long *a0,long *a1,long a2)
{
  int v1; // w9
  unsigned long v2; // tmp
  char v3 [16]; // q0 | ram 0x10994c9f8 | stack - 0xe0 | x11 | x9
  unsigned long v4; // stack - 0x78 | x8
  long *v5; // stack - 0xb8 | x10 | x11 | x8
  unsigned long v6; // x8
  unsigned long v7; // stack - 0x68 | x24 | x27 | x9
  long *v8; // q1 | ram 0x10994ca10 | stack - 0xa8 | stack - 0xc8 | x12 | x14 | x8
  long *v9; // q1 | ram 0x10994ca10 | stack - 0xb0 | stack - 0xc8 | x12 | x13 | x8
  long v10; // d0 | stack - 0x70 | x0 | x22
  long v11; // d0 | stack - 0x70 | stack - 0xd8 | x0 | x10 | x11 | x21 | x23
  long *v12; // x24 | x25
  long *v13; // x25
  long *v14; // x25
  long v15; // d0 | x28
  unsigned long v16; // d1 | ram 0x10994ca08 | stack - 0xd0
  long *v17; // q1 | ram 0x10994ca10 | stack - 0xc8 | x8
  long *v18; // q1 | ram 0x10994ca10 | stack - 0xb0 | stack - 0xc8 | x11 | x12 | x13 | x8
  long *v19; // q1 | ram 0x10994ca10 | stack - 0xa8 | stack - 0xc8 | x10 | x12 | x14 | x8
  long *v20; // stack - 0xa0 | x9
  unsigned long v21; // stack - 0x98 | x12 | x14
  long *v22; // stack - 0x90 | x11
  long v23; // stack - 0x88 | x10
  long *v24; // q1 | ram 0x10994ca10 | stack - 0x80 | stack - 0xc8 | x8
  long v25; // stack - 0x70 | x21 | x22
  unsigned long v26; // stack - 0x68 | x24 | x25
  
  memcpy(&v3,&dat_10994c9f8,0x10);
  v16 = dat_10994ca08;
  v17 = dat_10994ca10;
  v10 = *a1;
  v7 = *(unsigned long *)(v10 + 0x40);
  if (0x7fffffffffffffff <= v7)
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e4c8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *(unsigned long *)(v10 + 0x40) = v7 + 1;
  v11 = *(long *)(v10 + 0x60);
  if (v11) { // branch-flip
    v12 = *(long **)(v10 + 0x48);
    v13 = &v12[1];
    v15 = *v12;
    v7 = CONCAT17(-(0 <= v15),CONCAT16(-('\0' <= (char)((unsigned long)v15 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v15 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v15 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v15 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v15 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v15 >> 8)),-('\0' <= (char)v15)))))))) & 0x8080808080808080;
    do {
      while (!v7) {
        v14 = &v13[1];
        v15 = *v13;
        v12 = &v12[-0x10];
        v7 = CONCAT17(-(0 <= v15),CONCAT16(-('\0' <= (char)((unsigned long)v15 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v15 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v15 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v15 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v15 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v15 >> 8)),-('\0' <= (char)v15)))))))) & 0x8080808080808080;
        v13 = v14;
      }
      v2 = (v7 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v7 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v2 = LZCOUNT(v2 >> 0x20 | v2 << 0x20) & 0x78;
      v15 = *(long *)((long)v12 + v2 * -2 + -0x10);
      v6 = *(unsigned long *)(v15 + 0x10);
      if (0x7fffffffffffffff <= v6) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e4c8);
      }
      *(unsigned long *)(v15 + 0x10) = v6 + 1;
      v1 = *(int *)((long)v12 + v2 * -2 + -8);
      if ((v1 == 2) || ((*(int *)(v15 + 0x18) == 1 && (v1 && !*(int *)(v15 + 0x1c))))) {
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb6remote16TestConnectionIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v3,*(unsigned long *)(v15 + 0x20));
        v6 = *(long *)(v15 + 0x10) - 1;
      }
      v7 = v7 - 1 & v7;
      *(unsigned long *)(v15 + 0x10) = v6;
      v11 -= 1;
    } while (v11);
    *(long *)(v10 + 0x40) = *(long *)(v10 + 0x40) + -1;
    v10 = *(long *)*(unsigned long *)v3;
    v8 = v17;
    v9 = v17;
    v11 = 0;
    if (*(unsigned long *)&v3[8]) {
      v8 = (long *)(*(unsigned long *)v3 + (0xffffffffffffffff - *(unsigned long *)&v3[8]) * 8);
      v9 = (long *)(*(unsigned long *)&v3[8] * 9 + 0x11);
      v11 = *(unsigned long *)&v3[8];
    }
    v5 = NULL;
    if (*(unsigned long *)&v3[8])
      v5 = (long *)0x8;
    v24 = v17;
    v20 = (long *)*(unsigned long *)v3;
  }
  else {
    v11 = 0;
    v24 = NULL;
    v5 = NULL;
    *(unsigned long *)(v10 + 0x40) = v7;
    v10 = -1;
    v20 = &dat_10921c9f8;
  }
  v21 = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
  v22 = &v20[1];
  v23 = (long)v20 + v11 + 1;
  v18 = v9;
  v19 = v8;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage5state6NodeIdEINtB2_12SpecFromIterBU_INtNtNtNtCs82bWklYMk3w_3std11collections4hash3set8IntoIterBU_EE9from_iterB10_(&v4,&v5);
  v7 = v26;
  if (v4 <= v26) // branch-flip
    v10 = v25; // crossjump-dupe
  else if (v26) { // branch-flip
    v11 = v26 << 3;
    v10 = __RNvCs1njKG4L9aB3_7___rustc14___rust_realloc(v25,v4 << 3,8,v11);
    if (!v10) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v11);
      v10 = v25;
    }
  }
  else {
    v10 = 8;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4 << 3,8);
  }
  v5 = (long *)a1[1];
  v20 = (long)((long)v5 + a1[2] + 1);
  v19 = &v5[1];
  v11 = *v5;
  v18 = (unsigned long)(CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080);
  v21 = a1[4];
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterB11_EEE9from_iterB15_(&v4,&v5);
  if (v26 < v4) {
    if (!v26) {
      v11 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4 << 4,1);
      goto label_1062f99e0;
    }
    v11 = __RNvCs1njKG4L9aB3_7___rustc14___rust_realloc(v25,v4 << 4,1,v26 << 4);
    if (v11) goto label_1062f99e0;
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v26 << 4);
  }
  v11 = v25;
label_1062f99e0:
  a0[3] = v26;
  a0[4] = a2;
  *a0 = v10;
  a0[1] = v7;
  a0[2] = v11;
  return;
}

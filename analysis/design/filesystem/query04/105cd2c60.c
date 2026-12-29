// Generated c pseudocode; not original source.
// Address: 0x105cd2c60; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb8worktree18order_disk_changes(void *a0,unsigned long a1) // return-dupe x2
{
  unsigned long v1; // tmp
  char v2 [16]; // q0 | ram 0x1099371c0 | stack - 0xd0
  undefined8 v3; // d1 | ram 0x1099371d0 | stack - 0x60 | stack - 0x98 | stack - 0xb8 | stack - 0xe0 | x19
  char v4 [16]; // q0 | ram 0x1099371c0 | stack - 0x70 | stack - 0xd0
  char v5 [16]; // q0 | ram 0x1099371c0 | stack - 0x70 | stack - 0xc0 | stack - 0xd0 | x19 | x21 | x22 | x9
  char v6 [16]; // q0 | ram 0x1099371c0 | stack - 0x70 | stack - 0xa0 | stack - 0xd0 | x19 | x21 | x22 | x9
  char *v7; // stack - 0x60 | stack - 0x78 | x8
  char *v8; // stack - 0x48 | x8
  long v9; // d0 | tmp_ldxn | x8
  long v10; // d0 | q0 | q1 | ram 0x1099371d8 | stack - 0x58 | stack - 0x88 | stack - 0xa8 | stack - 0xd8 | tmp_ldxn | x1 | x20 | x8
  unsigned long *v11; // x0 | x21
  long *v12; // x1 | x21
  long *v13; // x22 | x8
  long *v14; // x22
  unsigned long v15; // x1 | x19 | x23 | x24
  unsigned long v16; // d1 | ram 0x1099371d0 | stack - 0x60 | stack - 0xb0 | stack - 0xe0
  long v17; // q1 | ram 0x1099371d8 | stack - 0x58 | stack - 0xa8 | stack - 0xd8 | x20
  unsigned long v18; // stack - 0x90
  long v19; // q0 | q1 | ram 0x1099371d8 | stack - 0x58 | stack - 0x88 | stack - 0xd8 | x20
  char v20 [16]; // d0 | d1 | ram 0x1099371d0 | stack - 0x60 | stack - 0xe0
  long v21; // q0 | q1 | ram 0x1099371d8 | stack - 0x58 | stack - 0xd8
  
  v10 = dat_1099371d8;
  v3 = dat_1099371d0;
  v2 = dat_1099371c0;
  memcpy(&v4,&dat_1099371c0,0x10);
  v20 = (char *)dat_1099371d0;
  v21 = dat_1099371d8;
  if (a1) { // branch-flip
    v11 = &((unsigned long *)a0)[3];
    v15 = a1;
    do {
      if (v11[-3] == 5) {
        v12 = (long *)v11[-1];
        v9 = *v12;
        *v12 = v9 + 1;
        if (v9 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x105cd2f0c))(); // jump-as-call, return-dupe
          return;
        }
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(v4,v12,*v11);
      }
      v11 = &v11[0x1c];
      v15 -= 1;
    } while (v15);
    memcpy(&v5,&v4,0x10);
    v16 = (unsigned long)v20;
    v17 = v21;
    v20 = (char *)v3;
    v21 = v10;
    memcpy(&v4,&v2,0x10);
    v11 = &((unsigned long *)a0)[7];
    v15 = a1;
    do {
      if (((unsigned long)v11[-7] <= 1) && (!((char *)v11)[-0x17])) {
        v12 = (long *)v11[-1];
        v10 = *v12;
        *v12 = v10 + 1;
        if (v10 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x105cd2f0c))();
          return;
        }
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(v4,v12,*v11);
      }
      v11 = &v11[0x1c];
      v15 -= 1;
    } while (v15);
  }
  else {
    memcpy(&v5,&dat_1099371c0,0x10);
    v16 = dat_1099371d0;
    v17 = dat_1099371d8;
  }
  memcpy(&v6,&v4,0x10);
  v18 = (unsigned long)v20;
  v19 = v21;
  v7 = v5;
  *(unsigned long *)&v4[8] = (unsigned long)&v7;
  *(unsigned long *)v4 = (unsigned long)v6;
  v20 = CONCAT88(v21,v7);
  v8 = v4;
  if (2 <= a1) {
    if (0x15 <= a1) // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb8worktree10DiskChangeNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyTljENCNvB11_18order_disk_changess1_0E0INtNtB1S_3vec3VecBZ_EEB13_(a0,a1,&v8);
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb8worktree10DiskChangeNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyTljENCNvB1o_18order_disk_changess1_0E0EB1q_(a0,a1,1,&v8);
    }
  }
  v3 = *(unsigned long *)&v6[8];
  if (*(unsigned long *)&v6[8]) {
    if (v19) {
      v14 = (long *)(*(unsigned long *)v6 + 8);
      v10 = *(long *)*(unsigned long *)v6;
      v15 = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
      v12 = (long *)*(unsigned long *)v6;
      v10 = v19;
      do {
        while (!v15) {
          v13 = &v14[1];
          v9 = *v14;
          v12 = &v12[-0x10];
          v15 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
          v14 = v13;
        }
        v1 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v11 = (unsigned long *)((long)v12 + (LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78U) * -2 + -0x10);
        v13 = (long *)*v11;
        v9 = *v13;
        *v13 = v9 + -1;
        LORelease();
        if (v9 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v11);
        }
        v15 = v15 - 1 & v15;
        v10 -= 1;
      } while (v10);
    }
    v10 = v3 * 0x11 + 0x19;
    if (v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v6 + v3 * -0x10 + -0x10,v10,8);
  }
  v3 = *(unsigned long *)&v5[8];
  if (!*(unsigned long *)&v5[8])
    return;
  if (v17) {
    v14 = (long *)(*(unsigned long *)v5 + 8);
    v10 = *(long *)*(unsigned long *)v5;
    v15 = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
    v12 = (long *)*(unsigned long *)v5;
    v10 = v17;
    do {
      while (!v15) {
        v13 = &v14[1];
        v9 = *v14;
        v12 = &v12[-0x10];
        v15 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
        v14 = v13;
      }
      v1 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v11 = (unsigned long *)((long)v12 + (LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78U) * -2 + -0x10);
      v13 = (long *)*v11;
      v9 = *v13;
      *v13 = v9 + -1;
      LORelease();
      if (v9 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v11);
      }
      v15 = v15 - 1 & v15;
      v10 -= 1;
    } while (v10);
  }
  v10 = v3 * 0x11 + 0x19;
  if (!v10)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v5 + v3 * -0x10 + -0x10,v10,8);
  return;
}

// Generated c pseudocode; not original source.
// Address: 0x106185010; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsh_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_17HistoryCheckpoint11object_oids(unsigned long *a0,void *a1)
{
  unsigned long v1; // d0 | stack - 0x88 | stack - 0x98 | x10 | x20 | x8
  char v2; // stack - 0x61
  char (*v3)[16]; // stack - 0x90 | x0 | x11 | x8 | x9
  char (*v4)[16]; // stack - 0x90 | x0 | x8 | x9
  long v5; // x8
  long v6; // d0 | x22 | x8
  char (*v7)[16]; // stack - 0x90 | x0 | x9
  unsigned long v8; // stack - 0x88 | stack - 0x98 | x10 | x20 | x22 | x9
  long *v9; // x13
  unsigned long v10; // stack - 0x88 | stack - 0x98 | x10 | x12 | x20
  long v11; // x10 | x21 | x22 | x23
  long v12; // q0 | x23 | x28
  long *v13; // x11 | x27
  char v14 [16]; // q0
  char (*v15)[16]; // q0 | stack - 0x90 | x0 | x11 | x8 | x9
  unsigned long v16; // stack - 0x88 | stack - 0x98 | x10 | x20 | x8 | x9
  char v17 [16]; // q0 | stack - 0x80
  unsigned int v18; // stack - 0x70 | w8 | w9
  
  v10 = ((unsigned long *)a1)[8];
  if (v10) { // branch-flip
    v11 = ((long *)a1)[7];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10 * 0x14,1);
    if (v3) {
      v4 = (char (*)[16])(v11 + 200);
      v7 = v3;
      v8 = v10;
      do {
        v14 = *v4;
        *(unsigned int *)v7[1] = *(unsigned int *)v4[1];
        *v7 = v14;
        v4 = &v4[0xe];
        v8 -= 1;
        v7 = (char (*)[16])&v7[1][4];
      } while (v8);
      v15 = v3;
      v11 = ((long *)a1)[0x11];
      v4 = v3;
      goto label_1061850ac;
    }
    v3 = (char (*)[16])__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v10 * 0x14);
label_10618535c:
    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtCshxvaOLs88l5_5alloc3vec3VecBZ_EEB13_(v3,v10,&v2);
  }
  else {
    v3 = (char (*)[16])0x1;
    v15 = (char (*)[16])0x1;
    v11 = ((long *)a1)[0x11];
    v4 = v15;
label_1061850ac:
    v16 = v10;
    v1 = v10;
    if (v11) {
      v12 = ((long *)a1)[0x10];
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v1,v10,v11,1,0x14);
      v6 = v16 * 0x14;
      v7 = (char (*)[16])(v12 + 0x20);
      v16 = v11 + v16;
      do {
        v14 = *v7;
        *(unsigned int *)((char (*)[16])&(*v15)[v6])[1] = *(unsigned int *)v7[1];
        *(char (*)[16])&(*v15)[v6] = v14;
        v6 += 0x14;
        v7 = (char (*)[16])&v7[3][8];
        v11 -= 1;
        v3 = v15;
        v4 = v15;
      } while (v11);
    }
    v15 = v4;
    v11 = ((long *)a1)[0x13];
    v8 = ((unsigned long *)a1)[0x14];
    if (v8 <= v1 - v16) { // branch-flip
      v10 = v16;
      if (v8) goto label_1061850cc;
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v1,v16,v8,1,0x14);
      v3 = v15;
label_1061850cc:
      v6 = v16 * 0x14;
      v4 = (char (*)[16])(v11 + 0x20);
      v10 = v16 + v8;
      do {
        v14 = *v4;
        *(unsigned int *)((char (*)[16])&(*v3)[v6])[1] = *(unsigned int *)v4[1];
        *(char (*)[16])&(*v3)[v6] = v14;
        v6 += 0x14;
        v4 = (char (*)[16])&v4[3][8];
        v8 -= 1;
      } while (v8);
    }
    v16 = v10;
    if (((long *)a1)[0xb]) {
      v11 = ((long *)a1)[10];
      v6 = v11 + ((long *)a1)[0xb] * 0x198;
      do {
        if (*(long *)(v11 + 0x58)) {
          v13 = *(long **)(v11 + 0x50);
          v12 = *(long *)(v11 + 0x58) * 0x218;
          do {
            v5 = *v13;
            v8 = v5 + 0x7ffffffffffffffc;
            if (((3 <= v8 || v8 == 1) && v5 + 0x7ffffffffffffffe < 0) != ((3 <= v8 || v8 == 1) && SBORROW8(v5,-0x7ffffffffffffffe))) {
              *(unsigned __int128 *)v17 = *(char (*)[16])&v13[0x2c];
              v18 = *(unsigned int *)&v13[0x2e];
              if (v10 == v1)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidE8grow_oneBQ_(&v1);
              v3 = (char (*)[16])((long)v15 + v10 * 0x14);
              *v3 = *(unsigned __int128 *)v17;
              *(unsigned int *)v3[1] = v18;
              v10 += 1;
              v16 = v10;
            }
            v13 = &v13[0x43];
            v12 -= 0x218;
          } while (v12);
        }
        v11 += 0x198;
      } while (v11 != v6);
      v3 = v15;
    }
    if (v10 <= 1) goto label_1061851c8;
    if (0x15 <= v10) goto label_10618535c;
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v3,v10,1,&v2);
  }
  if (2 <= v16) {
    v10 = 2;
    v3 = v15;
    do {
      if ((*(long *)&v3[1][4] == *(long *)*v3 && *(long *)&v3[1][0xc] == *(long *)&(*v3)[8]) && *(int *)&v3[2][4] == *(int *)v3[1]) {
        v8 = v10 - 1;
        v11 = v16 - v10;
        if (v10 <= v16 && v11) {
          v13 = (long *)&v3[2][8];
          do {
            v9 = (long *)((long)v15 + v8 * 0x14);
            if ((*v13 != *(long *)((long)v9 + -0x14) || v13[1] != *(long *)((long)v9 + -0xc)) || *(int *)&v13[2] != ((int *)v9)[-1]) {
              v6 = *v13;
              v12 = v13[1];
              *(unsigned int *)&v9[2] = *(unsigned int *)&v13[2];
              *v9 = v6;
              v9[1] = v12;
              v8 += 1;
            }
            v13 = (long *)((long)v13 + 0x14);
            v11 -= 1;
          } while (v11);
        }
        v16 = v8;
        break;
      }
      v3 = (char (*)[16])&v3[1][4];
      v10 += 1;
    } while ((1 - v16) + v10 != 2);
  }
label_1061851c8:
  *a0 = v1;
  a0[1] = (unsigned long)v15;
  a0[2] = v16;
  return;
}

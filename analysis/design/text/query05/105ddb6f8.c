// Generated c pseudocode; not original source.
// Address: 0x105ddb6f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20edit_content_splices(char (*a0)[16],char (*a1)[16],void *a2,unsigned long *a3,long a4) // return-dupe x2
{
  unsigned long *v1; // stack - 0xb8 | x8
  char v2; // w21
  char v3 [16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0x98 | x8
  unsigned long *v4; // x22
  long v5; // stack - 0x98 | x8
  unsigned long v6; // d0 | stack - 0xb0 | x19 | x8
  bool v7; // tmpzr | w8 | zr
  unsigned long *v8; // x0 | x2 | x20 | x21
  unsigned long *v9; // x2 | x21 | x8
  unsigned long v10; // stack - 0xa0 | stack - 0xb0 | x19 | x27
  long v11; // x19 | x24 | x3
  unsigned long v12; // d1 | x19 | x23 | x27
  unsigned long *v13; // x23
  unsigned long v14; // stack - 0xa0 | x19 | x24 | x27 | x8
  long v15; // stack - 0x88 | stack - 0xa8 | x0 | x22 | x24 | x8
  char (*v16)[16]; // stack - 0xc0 | x26 | x8 | x9
  char (*v17)[16]; // x28
  unsigned long v18; // q1 | x25
  unsigned __int128 v19; // x1:x0
  long v20; // q0 | stack - 0xa8 | x0 | x8
  unsigned long v21; // stack - 0xa0 | x19 | x24 | x8
  long v22; // stack - 0x90 | x8
  long v23; // stack - 0x70 | stack - 0x88 | x24 | x8
  long v24; // stack - 0x70 | stack - 0x88 | x24 | x8 | x9
  
  v10 = ((unsigned long *)a2)[2];
  v15 = v10 * 0x38;
  v8 = a3;
  v11 = a4;
  if (v10 <= 0x249249249249249) goto label_105ddb750;
  v12 = 0;
  do {
    v19 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v12,v15);
    a2 = SUB168(v19,8);
    a1 = SUB168(v19,0);
    v8 = a3;
    v11 = a4;
label_105ddb750:
    if (!v15) {
      v6 = 0;
      v20 = 8;
      v15 = v20;
      goto label_105ddb7a8;
    }
    a3 = v8;
    a4 = v11;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = 8;
    v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v15,8);
  } while (!v20);
  v6 = v10;
  v15 = v20;
label_105ddb7a8:
  v21 = 0;
  v4 = &v8[v11 * 2];
  if (v10) {
    v21 = 0;
    v14 = 0;
    v13 = ((unsigned long **)a2)[1];
    v1 = &v13[v10 * 4];
    v11 = 2;
    v16 = a0;
    do {
      v5 = 0;
      v22 = 8;
      v23 = 0;
      v10 = v13[3] - v13[2];
      if ((unsigned long)v13[2] <= (unsigned long)v13[3] && v10) {
        v15 = 0;
        v7 = v11 == 2;
        v9 = v8;
        do {
          v8 = v9;
          if (v7) {
            if (v9 != v4) {
              v8 = &v9[2];
              v17 = (char (*)[16])*v9;
              v16 = (char (*)[16])v9[1];
              goto label_105ddb880;
            }
label_105ddb8e8:
            v12 = *(unsigned long *)*a1;
            v2 = ((char *)*a1)[8];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8);
            if (!v8) {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            *v8 = 0;
            v8[2] = 0;
            v8[5] = 0;
            v8[0xb] = 0;
            v8[0xc] = 8;
            v8[0xd] = 0;
            *(char *)&v8[0xf] = 2;
            *(char *)&v8[0x18] = 2;
            *(char *)&v8[0x1e] = 2;
            v8[0x1f] = 0;
            v8[0x20] = 0;
            *(char *)&v8[0x21] = 0;
            *(char (*)[16])((long)*a0 + 9) = *(char (*)[16])((long)*a1 + 9);
            *(unsigned long *)&a0[1][8] = *(unsigned long *)&a1[1][8];
            *(unsigned long **)a0[2] = v8;
            *(unsigned long *)*a0 = v12;
            ((char *)*a0)[8] = v2;
            a0[2][8] = 4;
label_105ddb95c:
            v10 = v21;
            if (v5) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v5 << 6,8);
              v10 = v21;
            }
            goto label_105ddb9dc;
          }
label_105ddb880:
          v14 = (long)v16 - (long)v17;
          if (v16 < v17) goto label_105ddb8e8;
          if (!v14) {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8);
            if (v8) {
              *v8 = 0;
              v8[2] = 0;
              v8[5] = 0;
              v8[0xb] = 0;
              v8[0xc] = 8;
              v8[0xd] = 0;
              *(char *)&v8[0xf] = 2;
              *(char *)&v8[0x18] = 2;
              *(char *)&v8[0x1e] = 2;
              v8[0x1f] = 0;
              v8[0x20] = 0;
              *(char *)&v8[0x21] = 0;
              v12 = *(unsigned long *)a1[1];
              v18 = *(unsigned long *)&a1[1][8];
              *a0 = *a1;
              *(unsigned long *)a0[1] = v12;
              *(unsigned long *)&a0[1][8] = v18;
              *(unsigned long **)a0[2] = v8;
              a0[2][8] = 4;
              goto label_105ddb95c;
            }
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
          }
          if (v10 <= v14)
            v14 = v10;
          if (v15 == v5)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v5);
          v9 = (unsigned long *)(v22 + v15 * 0x40);
          v12 = *(unsigned long *)a1[1];
          v18 = *(unsigned long *)&a1[1][8];
          *(char (*)[16])&v9[1] = *a1;
          *v9 = (unsigned long)v17;
          v9[3] = v12;
          v9[4] = v18;
          *(char *)&v9[5] = 0;
          v9[6] = 0;
          v9[7] = v14;
          v15 += 1;
          v17 = (char (*)[16])((long)*v17 + v14);
          v7 = v17 == v16;
          v10 -= v14;
          v9 = v8;
          v23 = v15;
        } while (v10);
        v11 = 1;
        if (v17 == v16)
          v11 = 2;
        v14 = v21;
      }
      v12 = *v13;
      v18 = v13[1];
      *(unsigned long *)&v3[8] = v22;
      *(unsigned long *)v3 = v5;
      v24 = v23;
      if (v14 == v6)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v6);
      v13 = &v13[4];
      v9 = (unsigned long *)(v20 + v14 * 0x38);
      *v9 = 0;
      v9[1] = v12;
      v9[2] = 0;
      v9[3] = v18;
      *(char (*)[16])&v9[4] = *(unsigned __int128 *)v3;
      v9[6] = v24;
      v14 += 1;
      v21 = v14;
    } while (v13 != v1);
    v15 = v20;
    if (v11 != 2) goto label_105ddb9f8;
  }
  v20 = v15;
  if (v8 == v4) {
    *(unsigned long *)a0[1] = v6;
    *(long *)&a0[1][8] = v20;
    *(unsigned long *)a0[2] = v21;
    ((char *)*a0)[8] = 2;
    return;
  }
label_105ddb9f8:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8);
  if (!v8)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
  *v8 = 0;
  v8[2] = 0;
  v8[5] = 0;
  v8[0xb] = 0;
  v8[0xc] = 8;
  v8[0xd] = 0;
  *(char *)&v8[0xf] = 2;
  *(char *)&v8[0x18] = 2;
  *(char *)&v8[0x1e] = 2;
  v8[0x1f] = 0;
  v8[0x20] = 0;
  *(char *)&v8[0x21] = 0;
  v12 = *(unsigned long *)a1[1];
  v18 = *(unsigned long *)&a1[1][8];
  *a0 = *a1;
  *(unsigned long *)a0[1] = v12;
  *(unsigned long *)&a0[1][8] = v18;
  *(unsigned long **)a0[2] = v8;
  a0[2][8] = 4;
  v10 = v21;
label_105ddb9dc:
  v21 = v10;
  if (v10) {
    v8 = (unsigned long *)(v20 + 0x28);
    do {
      if (v8[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v8,v8[-1] << 6,8);
      v8 = &v8[7];
      v10 -= 1;
    } while (v10);
  }
  if (v6) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v6 * 0x38,8);
    return;
  }
  return;
}

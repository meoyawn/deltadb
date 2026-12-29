// Generated c pseudocode; not original source.
// Address: 0x10091eca4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11push_spliceB1l_ECs8hsSsqM5tuH_9delta_app(long *a0,char (*a1)[16],long a2,unsigned long a3,char (*a4)[16],long *a5,void *a6,void *a7) // return-dupe x2
{
  long v1; // x1 | x28
  long *v2; // x24
  unsigned long v3; // x25
  unsigned long v4; // stack - 0xd0 | x24 | x8 | x9
  long *v5; // x23 | x26
  void *v6; // stack - 0xd0 | stack - 0xd8 | x26 | x27 | x28 | x6 | x7
  unsigned long v7; // stack - 0xa0 | x8
  long v8; // stack - 0xc8 | x23 | x27
  char v9 [16]; // d0 | q0 | stack - 0x80 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | stack - 0xb8 | stack - 0xc0 | x8
  long v10; // x1 | x27 | x28 | x8
  unsigned long *v11; // x8
  unsigned long v12; // x8
  long *v13; // x22
  long v14; // stack - 0xc8 | stack - 0xe0 | x0 | x20 | x23 | x26 | x9
  long v15; // x1 | x26 | x28
  long *v16; // x23 | x26
  long v17; // stack - 0xc8 | x1 | x27 | x28
  unsigned __int128 v18; // x1:x0
  long v19; // d1 | stack - 0xc0
  long v20; // q1 | stack - 0xb8
  char v21 [16]; // q0 | stack - 0x90 | stack - 0xb0
  char v22 [16]; // d0 | d1 | q0 | q1 | stack - 0x80 | stack - 0x90 | stack - 0xa0 | stack - 0xb0
  char v23 [16]; // d0 | q0 | stack - 0x80 | stack - 0x90 | stack - 0xa0
  unsigned long v24; // stack - 0x70 | x8 | x9
  
  v14 = *(long *)*a1;
  v4 = *(unsigned long *)&(*a1)[8];
  v10 = *(long *)a1[1];
  if (((v14 == v10) && (v14 || v4 == *(unsigned long *)&a1[1][8])) && (!*(long *)a4[1])) {
    if (*a5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a5[1],*a5 << 5,8);
    if (!*(long *)*a4)
      return;
    v14 = ((long *)*a4)[1];
    v10 = *(long *)*a4 << 6;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v10,8); // return-dupe, tail-call
    return;
  }
  v13 = &a0[0xe];
  v17 = *v13;
  *v13 = 0;
  if (!v17) {
    *(unsigned __int128 *)v9 = *a1;
    *(unsigned __int128 *)v22 = a1[1];
    *(unsigned __int128 *)v23 = *a4;
    v24 = *(unsigned long *)a4[1];
    v14 = a0[2];
    if (v14 == *a0)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(a0);
    v11 = (unsigned long *)(a0[1] + v14 * 0x38);
    *v11 = *(unsigned long *)v9;
    v11[1] = *(unsigned long *)&v9[8];
    v11[2] = *(unsigned long *)v22;
    v11[3] = *(unsigned long *)&v22[8];
    *(char (*)[16])&v11[4] = *(unsigned __int128 *)v23;
    v11[6] = v24;
    a0[2] = v14 + 1;
    if (!*a5)
      return;
    v14 = a5[1];
    v10 = *a5 << 5;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v10,8);
    return;
  }
  v19 = a0[0xf];
  v20 = a0[0x10];
  *(unsigned __int128 *)v21 = *(char (*)[16])&a0[0x11];
  v3 = *a5;
  v5 = (long *)a5[1];
  v8 = v17;
  if (!v14 && !a2) {
    v14 = a5[2];
    if (v10) { // branch-flip
      v10 = ((long *)a6)[0x5d];
      if (v10) {
        v24 &= 0xffffffff00000000;
        *(unsigned __int128 *)v9 = ZEXT816(0);
        memcpy(&v22,&v9,0x10);
        memcpy(&v23,&v9,0x10);
        if (*(unsigned int *)(v10 + 0x20)) {
          v15 = *(unsigned int *)(v10 + 0x20) * 0x38UL;
          v10 += 0x28;
          do {
            v1 = v10 + 0x38;
            __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v9,v10,1);
            v15 -= 0x38;
            v10 = v1;
          } while (v15);
          v12 = *(unsigned long *)v9 - v4;
          v7 = *(unsigned long *)v9;
          goto label_10091eee4;
        }
        if (v4) goto label_10091ed24;
        v12 = 0;
        goto label_10091eee8;
      }
    }
    else {
      v12 = *(unsigned long *)&a1[1][8] - v4;
      v7 = *(unsigned long *)&a1[1][8];
label_10091eee4:
      if (v4 <= v7) {
label_10091eee8:
        v4 = v12 + a3;
        if (!CARRY8(v12,a3)) {
          v24 &= 0xffffffff00000000;
          *(unsigned __int128 *)v9 = ZEXT816(0);
          memcpy(&v22,&v9,0x10); // branch-flip
          memcpy(&v23,&v9,0x10);
          if (*(unsigned int *)(v17 + 0x20)) {
            v10 = *(unsigned int *)(v17 + 0x20) * 0x38UL;
            v17 += 0x28;
            do {
              v15 = v17 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v9,v17,1);
              v10 -= 0x38;
              v17 = v15;
            } while (v10);
            if (v4 <= (unsigned long)*(unsigned long *)v9) {
label_10091efbc:
              if ((__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE16is_char_boundaryCs8hsSsqM5tuH_9delta_app(&v8,a3)) && (__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE16is_char_boundaryCs8hsSsqM5tuH_9delta_app(&v8,v4))) {
                __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8hsSsqM5tuH_9delta_app(&v8,a3,v4,1,0);
                if (v14) {
                  v2 = &v5[v14 * 4];
                  if (((long *)a6)[0x5d]) { // branch-flip
                    v16 = v5; // branch-flip
                    if (((long *)a7)[0x5d]) {
                      do {
                        if (*v16 == 2) break;
                        v6 = a6;
                        if (*(unsigned char *)&v16[3] & 1)
                          v6 = a7;
                        v18 = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19insert_cached_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(&v8,a3,(long)v6 + 0x2e8,v16[2],*v16,v16[1]);
                        a3 = SUB168(v18,8);
                        if (!(SUB168(v18,0) & 1)) goto label_10091ed24;
                        v16 = &v16[4];
                      } while (v16 != v2);
                    }
                    else {
                      do {
                        if (*v16 == 2) break;
                        if (*(unsigned char *)&v16[3] & 1) goto label_10091ed24;
                        v18 = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19insert_cached_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(&v8,a3,(long)a6 + 0x2e8,v16[2],*v16,v16[1]);
                        a3 = SUB168(v18,8);
                        if (SUB168(v18,0) != 1) goto label_10091ed24;
                        v16 = &v16[4];
                      } while (v16 != v2);
                    }
                  }
                  else if (((long *)a7)[0x5d]) { // branch-flip
                    v16 = v5;
                    do {
                      if (*v16 == 2) break;
                      if (!(*(unsigned char *)&v16[3] & 1)) goto label_10091ed24;
                      v18 = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19insert_cached_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(&v8,a3,(long)a7 + 0x2e8,v16[2],*v16,v16[1]);
                      a3 = SUB168(v18,8);
                      if (SUB168(v18,0) != 1) goto label_10091ed24;
                      v16 = &v16[4];
                    } while (v16 != v2);
                  }
                  else if (*v5 != 2) goto label_10091ed24;
                }
                if (v3)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v3 << 5,8);
                *(unsigned long *)&v9[8] = v20;
                *(unsigned long *)v9 = v19;
                v10 = *v13;
                v14 = v8;
                memcpy(&v22,&v21,0x10);
                goto label_10091f12c;
              }
            }
          }
          else if (!v4) goto label_10091efbc;
        }
      }
    }
  }
label_10091ed24:
  if (v3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v3 << 5,8);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v8);
  v14 = 0;
  v10 = *v13;
label_10091f12c:
  if (v10)
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v13);
  a0[0xe] = v14;
  a0[0xf] = *(unsigned long *)v9;
  a0[0x10] = *(unsigned long *)&v9[8];
  a0[0x11] = *(unsigned long *)v22;
  a0[0x12] = *(unsigned long *)&v22[8];
  *(unsigned long *)v9 = *(unsigned long *)*a1;
  *(unsigned long *)&v9[8] = *(unsigned long *)&(*a1)[8];
  *(unsigned __int128 *)v22 = a1[1];
  *(unsigned __int128 *)v23 = *a4;
  v24 = *(unsigned long *)a4[1];
  v14 = a0[2];
  if (v14 == *a0)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(a0);
  v11 = (unsigned long *)(a0[1] + v14 * 0x38);
  *v11 = *(unsigned long *)v9;
  v11[1] = *(unsigned long *)&v9[8];
  v11[2] = *(unsigned long *)v22;
  v11[3] = *(unsigned long *)&v22[8];
  v11[4] = *(unsigned long *)v23;
  v11[5] = *(unsigned long *)&v23[8];
  v11[6] = v24;
  a0[2] = v14 + 1;
  return;
}

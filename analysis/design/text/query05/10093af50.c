// Generated c pseudocode; not original source.
// Address: 0x10093af50; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19project_source_spanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(unsigned long *a0,unsigned long *a1,unsigned long a2,unsigned long a3,void *a4,void *a5,unsigned long a6,int a7) // return-dupe x4
{
  unsigned long *v1; // x12
  unsigned int v2; // w13 | w8
  unsigned long v3; // stack - 0x308 | x25
  unsigned long *v4; // stack - 0x2e8 | stack - 0x318 | x0 | x22 | x8
  unsigned long v5; // stack - 0x2e0 | x28
  unsigned long v6; // d0 | stack - 0x310 | stack - 0xa0 | x8
  char v7 [40]; // stack - 0xd0
  unsigned long v8; // d0 | stack - 0x2f0 | x27 | x9
  unsigned long v9; // d0 | stack - 0xa0 | x8
  bool v10; // cy | tmpcy | tmpzr | w10 | w11 | zr
  long *v11; // x0 | x8 | x9
  unsigned long v12; // x8
  unsigned long v13; // stack - 0x300 | stack - 0x310 | x2 | x23 | x26 | x8 | x9
  unsigned long v14; // stack - 0x2f8 | x10 | x24 | x3 | x9
  unsigned long *v15; // stack - 0x2e8 | stack - 0x318 | x0 | x22 | x8 | x9
  unsigned long *v16; // x9
  unsigned long v17; // stack - 0x2f0 | x10 | x27
  long v18; // x10 | x23
  unsigned int v19; // w11
  unsigned long v20; // x11
  unsigned long *v21; // x12
  unsigned long *v22; // x12
  long v23; // x10 | x23
  unsigned long v24; // q0 | stack - 0x308 | stack - 0x98 | x25
  unsigned long v25; // d1 | stack - 0x300 | stack - 0x90 | x8
  unsigned long v26; // q1 | stack - 0x2f8 | stack - 0x88 | x9
  unsigned long *v27; // q0 | stack - 0x2e8 | stack - 0x318 | x0 | x10 | x22 | x8
  unsigned long v28; // d0 | stack - 0x2e0 | x1 | x10 | x28
  unsigned long v29; // q0 | stack - 0x2d8
  char v30 [16]; // q0 | stack - 0x2d0
  char v31; // stack - 0xa8 | w8
  unsigned long v32; // q0 | stack - 0x98
  char v33 [16]; // d1 | q1 | stack - 0x90
  char v34 [16]; // q0 | stack - 0x80
  
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25direct_extent_from_cursorCs8hsSsqM5tuH_9delta_app(&v6,a5,a1);
  v13 = v6;
  if (v6 != 2) goto label_10093b24c;
  v2 = ((unsigned int *)a5)[6];
  if (((((v2) && (v11 = *(long **)((long)a5 + v2 * 0x20UL + 0x10), *v11 == 1)) && (v13 = *(unsigned long *)((long)a5 + v2 * 0x20UL + 0x18), v13 < *(unsigned int *)&v11[0x43])) && ((*(char *)&v11[v13 * 0xd + 0x4b] == *(char *)&a1[5] && (v11[v13 * 0xd + 0x47] == a1[1])))) && (*(char *)&v11[v13 * 0xd + 0x48] == *(char *)&a1[2])) {
    if (!*(char *)&v11[v13 * 0xd + 0x48]) {
      if ((*(long *)((long)v11 + v13 * 0x68 + 0x241) == *(long *)((long)a1 + 0x11) && *(long *)((long)v11 + v13 * 0x68 + 0x249) == *(long *)((long)a1 + 0x19)) && *(int *)((long)v11 + v13 * 0x68 + 0x251) == *(int *)((long)a1 + 0x21)) goto label_10093b110;
      goto label_10093b040;
    }
    if (*(long *)((long)v11 + v13 * 0x68 + 0x249) != *(long *)((long)a1 + 0x19) || *(long *)((long)v11 + v13 * 0x68 + 0x241) != *(long *)((long)a1 + 0x11)) goto label_10093b040;
label_10093b110:
    if (*a1 < (unsigned long)v11[v13 * 0xd + 0x46]) goto label_10093b040;
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a5);
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25direct_extent_from_cursorCs8hsSsqM5tuH_9delta_app(&v6,a5,a1);
    v13 = v6;
    if (v6 == 2) {
      v2 = ((unsigned int *)a5)[6];
      if (((v2) && (v11 = *(long **)((long)a5 + v2 * 0x20UL + 0x10), *v11 == 1)) && (*(unsigned long *)((long)a5 + v2 * 0x20UL + 0x18) < (unsigned long)*(unsigned int *)&v11[0x43])) {
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a5);
        __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25direct_extent_from_cursorCs8hsSsqM5tuH_9delta_app(&v6,a5,a1);
        v13 = v6;
        if (v6 != 2) goto label_10093b24c;
      }
      goto label_10093b040;
    }
label_10093b24c:
    v3 = v24;
    if (v13 == 1) {
      v2 = *(unsigned int *)(((long *)a4)[0x23] + 0x20);
      v13 = v25; // branch-flip
      if (v2) {
        v19 = 0;
        v17 = 0;
        v1 = (unsigned long *)(((long *)a4)[0x23] + 0x28);
        v21 = v1;
        do {
          v22 = &v21[2];
          v19 |= (unsigned int)*v21;
          v17 = v21[1] + v17;
          v21 = v22;
        } while (v22 != &v1[v2 * 2UL]);
        v14 = v26; // branch-flip
        if (v19 & 1) {
label_10093b2b4:
          if (v13 || v14) {
label_10093b2f4:
            v10 = v13 < a2;
            if (v13 == a2)
              v10 = !v13 && v14 < a3;
            if (!v10) {
              v13 = a2;
              v14 = a3;
            }
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansCs8hsSsqM5tuH_9delta_app(&v8,(long)a4 + 0x118,v24,v13,v14);
            v17 = v8;
            if (v8 != 0xffffffffffffffff) {
              v5 = v28;
              v4 = v27;
              v23 = v28 << 6;
              v12 = 0;
              v20 = 0;
              if (v28) {
                v15 = &v27[7];
                v18 = v23;
                do {
                  while( true ) {
                    if (v20 == 1) goto label_10093b3ac;
                    if (*(unsigned int *)&v15[-1] & 1) break;
                    v16 = &v15[8];
                    v10 = CARRY8(*v15,v12);
                    v12 = *v15 + v12;
                    if (v10) goto label_10093b3ac;
                    v20 = 0;
                    v18 -= 0x40;
                    v15 = v16;
                    if (!v18) goto label_10093b398;
                  }
                  v20 = 1;
                  v15 = &v15[8];
                  v18 -= 0x40;
                } while (v18);
              }
label_10093b398:
              if ((v20 == v13) && ((v13 || (v12 == v14)))) {
                if ((a7) && (v28)) {
                  v15 = v27;
                  do {
                    v8 = *v15;
                    v27 = (unsigned long *)v15[1];
                    v28 = v15[2];
                    v29 = v15[3];
                    *(unsigned __int128 *)v30 = *(char (*)[16])&v15[4];
                    if (__RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection13validate_baseNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1g_ECs8hsSsqM5tuH_9delta_app(&v8,a4,a6)) {
                      *a0 = 0xffffffffffffffff;
                      if (!v17)
                        return;
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v17 << 6,8); // return-dupe
                      return;
                    }
                    v15 = &v15[8];
                    v23 -= 0x40;
                  } while (v23);
                }
                a0[2] = v17;
                a0[3] = (unsigned long)v4;
                *a0 = v13;
                a0[1] = v14;
                a0[4] = v5;
                a0[5] = v3;
                return;
              }
label_10093b3ac:
              *a0 = 0xffffffffffffffff;
              if (!v8)
                return;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v17 << 6,8);
              return;
            }
            v13 = 0xffffffffffffffff;
            goto label_10093b2c0;
          }
        }
        else {
          v14 = v17 - v24;
          if (v24 <= v17) goto label_10093b2a8;
        }
      }
      else {
        v14 = -v24;
        if (!v24) {
label_10093b2a8:
          if (v25) {
            v13 = 0;
            goto label_10093b2b4;
          }
          if (v26 <= v14)
            v14 = v26;
          if (v14) goto label_10093b2f4;
        }
      }
    }
  }
  else {
label_10093b040:
    v11 = (long *)__RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE9next_itemCs8hsSsqM5tuH_9delta_app(a5);
    if ((((v11) && (*(char *)&v11[7] == *(char *)&a1[5])) && (v11[3] == a1[1])) && (*(char *)&v11[4] == *(char *)&a1[2])) {
      if (!*(char *)&v11[4]) {
        if ((*(long *)((long)v11 + 0x21) == *(long *)((long)a1 + 0x11) && *(long *)((long)v11 + 0x29) == *(long *)((long)a1 + 0x19)) && *(int *)((long)v11 + 0x31) == *(int *)((long)a1 + 0x21)) goto label_10093b0cc;
        goto label_10093b1ac;
      }
      if (*(long *)((long)v11 + 0x29) != *(long *)((long)a1 + 0x19) || *(long *)((long)v11 + 0x21) != *(long *)((long)a1 + 0x11)) goto label_10093b1ac;
label_10093b0cc:
      if (*a1 < (unsigned long)v11[2]) goto label_10093b1ac;
      if (*v11) // branch-flip
        v2 = -(int)*v11;
      else {
        v2 = 0;
        if (*a1 - v11[2] < (unsigned long)v11[1])
          v2 = 0xffffffff;
      }
      if (!(v2 >> 7 & 1)) goto label_10093b1ac;
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a5);
      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25direct_extent_from_cursorCs8hsSsqM5tuH_9delta_app(&v6,a5,a1);
label_10093b248:
      v13 = v6;
      goto label_10093b24c;
    }
label_10093b1ac:
    v28 = ((unsigned long *)a5)[0x44];
    v27 = *(unsigned long **)(v28 + 0x20);
    if (*(unsigned long *)(v28 + 8)) { // branch-flip
      if (v27)
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v8 = 0;
      v27 = (unsigned long *)(v28 + 8);
    }
    else {
      v8 = 1;
      if (!v27)
        v8 = 2;
    }
    v29 &= 0xffffffff00000000;
    v9 = *a1;
    v32 = a1[1];
    *(unsigned __int128 *)v33 = *(char (*)[16])&a1[2];
    *(unsigned __int128 *)v34 = *(char (*)[16])&a1[4];
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeCs8hsSsqM5tuH_9delta_app(v7,v28,&v8,&v9);
    if ((v31 != '\x02') && (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25direct_extent_from_cursorCs8hsSsqM5tuH_9delta_app(&v9,&v8,a1), v9 != 2)) {
      v6 = v9;
      v24 = v32;
      v25 = *(unsigned long *)v33;
      v26 = *(unsigned long *)&v33[8];
      memcpy(a5,&v8,0x220);
      goto label_10093b248;
    }
  }
  v13 = 2;
label_10093b2c0:
  *a0 = v13;
  return;
}

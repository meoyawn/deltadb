// Generated c pseudocode; not original source.
// Address: 0x10093a9dc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(void *a0,long *a1)
{
  unsigned int v1; // w11
  char v2 [16]; // tmp
  long *v3; // stack - 0x288 | x0 | x19
  long v4; // stack - 0x290 | x21 | x9
  long v5 [5]; // stack - 0x70 | x8
  long v6; // stack - 0x2c0 | stack - 0x320 | x22
  char v7 [16]; // d0 | stack - 0x2c0 | stack - 0x320 | x1:x0 | x22
  char v8 [16]; // q0 | q1 | stack - 0x2e0 | stack - 0x300 | stack - 0x310 | x1:x0
  long *v9; // x1
  long *v10; // x1
  long *v11; // x1
  long *v12; // x1
  long *v13; // x1
  long *v14; // x1
  long v15; // stack - 0x2d0 | stack - 0x2f8 | x2 | x8
  unsigned long v16; // stack - 0x290 | x21 | x8
  unsigned int v17; // w9
  unsigned long *v18; // x10
  unsigned long *v19; // x10
  long v20; // stack - 0x2c0 | stack - 0x320 | x10 | x22
  unsigned long *v21; // x10
  unsigned int v22; // w12
  long v23; // d0 | stack - 0x2f0 | stack - 0x318
  unsigned long v24; // q0 | stack - 0x2e8
  long v25; // d0 | stack - 0x2c0 | stack - 0x320 | x1 | x22
  long v26; // d0 | q0 | stack - 0x2f0 | stack - 0x318 | x8
  unsigned char v27; // stack - 0x310 | w8
  undefined7 v28; // stack - 0x30f
  char v29; // stack - 0x308
  undefined7 v30; // stack - 0x307
  char v31; // stack - 0x300
  int v32; // stack - 0x2ff | w12
  char v33; // stack - 0x2f8 | w8
  long v34; // d0 | stack - 0x2b8
  long v35; // q0 | stack - 0x2b0
  char v36 [16]; // q0 | stack - 0x2a8
  long v37; // stack - 0x298 | x8
  long *v38; // stack - 0x288 | x0 | x10 | x19 | x8
  long *v39; // stack - 0x280 | x1 | x10 | x19 | x8
  unsigned int v40; // stack - 0x278
  char v41; // stack - 0x48 | w8
  
  v1 = *(unsigned int *)(*a1 + 0x20);
  if (v1) {
    v17 = 0;
    v16 = 0;
    v21 = (unsigned long *)(*a1 + 0x28);
    v18 = v21;
    do {
      v19 = &v18[2];
      v17 |= (unsigned int)*v18;
      v16 = v18[1] + v16;
      v18 = v19;
    } while (v19 != &v21[v1 * 2UL]);
    v20 = a1[0x23];
    v1 = *(unsigned int *)(v20 + 0x20);
    if (v1) { // branch-flip
label_10093aa50:
      v22 = 0;
      v15 = 0;
      v21 = (unsigned long *)(v20 + 0x28);
      do {
        v18 = &v21[2];
        v22 |= (unsigned int)*v21;
        v15 = v21[1] + v15;
        v21 = v18;
      } while (v18 != &((unsigned long *)(v20 + 0x28))[v1 * 2UL]);
      if (!(v17 & 1)) goto label_10093aae0;
      if (v22 & 1) goto label_10093ab90;
label_10093aa7c:
      a1 = SUB168(__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansCs8hsSsqM5tuH_9delta_app(&v4,a1,v15,1),8);
      v12 = a1;
      if (v4 == -1) {
        *(unsigned long *)&v8[8] = (unsigned long)v12;
        *(unsigned long *)v8 = 2;
        return *(unsigned __int128 *)v8;
      }
      if ((v39 == (long *)0x1) && (*(unsigned int *)&v38[6] & 1)) {
        v25 = *v38;
        v26 = v38[1];
        *(unsigned __int128 *)v8 = *(char (*)[16])&v38[2];
        v30 = SUB167(*(unsigned __int128 *)v8,9);
        v29 = SUB161(*(unsigned __int128 *)v8,8);
        v28 = SUB167(*(unsigned __int128 *)v8,1);
        v27 = SUB161(*(unsigned __int128 *)v8,0);
        *(unsigned __int128 *)v8 = *(char (*)[16])&v38[4];
        v33 = SUB161(*(unsigned __int128 *)v8,8);
        v32 = SUB164(*(unsigned __int128 *)v8,1);
        v31 = SUB161(*(unsigned __int128 *)v8,0);
        if (v4) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v4 << 6,8);
          a1 = v9;
        }
        goto label_10093ab98;
      }
    }
    else {
      if (v17 & 1) {
        v15 = 0;
        goto label_10093aa7c;
      }
label_10093aae0:
      if (!v16) goto label_10093ab90;
      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansCs8hsSsqM5tuH_9delta_app(&v4,a1,v16 + -1,0,1);
      v16 = v4;
      v12 = v10;
      if (v4 == -1) {
        *(unsigned long *)&v8[8] = (unsigned long)v12;
        *(unsigned long *)v8 = 2;
        return *(unsigned __int128 *)v8;
      }
      v3 = v38;
      v12 = v10;
      if (((v39 == (long *)0x1) && (v12 = v10, !(*(unsigned int *)&v38[6] & 1))) && (v12 = v10, v38[7] == 1)) {
        v20 = *v38 + 1;
        v12 = v10;
        if (*v38 != -1) {
          v23 = v38[1];
          v24 = v38[2];
          *(unsigned __int128 *)v8 = *(char (*)[16])&v38[3];
          v15 = v38[5];
          v34 = v38[1];
          v35 = v38[2];
          *(unsigned __int128 *)v36 = *(char (*)[16])&v38[3];
          v37 = v38[5];
          v38 = (long *)a1[4];
          v6 = v20; // branch-flip
          if (a1[1]) {
            if (v38)
              __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            v4 = 0;
            v38 = &a1[1];
          }
          else {
            v4 = 1;
            if (!v38)
              v4 = 2;
          }
          v40 = 0;
          v39 = a1;
          __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeCs8hsSsqM5tuH_9delta_app(v5,a1,&v4,&v6);
          a1 = v13;
          if (v41 != '\x02') { // branch-flip
            a1 = &v4;
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25direct_extent_from_cursorCs8hsSsqM5tuH_9delta_app(v5,a1,&v6);
            if (v5[0] == 2) goto label_10093acec;
            v33 = '\x02';
          }
          else {
label_10093acec:
            v28 = (undefined7)(v24 >> 8);
            v27 = v24;
            v30 = SUB167(*(unsigned __int128 *)v8,1);
            v29 = SUB161(*(unsigned __int128 *)v8,0);
            v32 = SUB164(*(unsigned __int128 *)v8,9);
            v31 = SUB161(*(unsigned __int128 *)v8,8);
            v33 = v15;
            v25 = v20;
            v26 = v23;
          }
          if (v16) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v16 << 6,8);
            a1 = v14;
          }
          goto label_10093ab98;
        }
      }
    }
    if (v4) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v4 << 6,8);
      v12 = v11;
    }
    *(unsigned long *)&v8[8] = (unsigned long)v12;
    *(unsigned long *)v8 = 2;
    return *(unsigned __int128 *)v8;
  }
  v20 = a1[0x23];
  v1 = *(unsigned int *)(v20 + 0x20);
  if (v1) {
    v17 = 0;
    v16 = 0;
    goto label_10093aa50;
  }
label_10093ab90:
  v33 = '\x02';
label_10093ab98:
  if (((v33 != '\x02') && (v33 == ((char *)a0)[0x28])) && ((v26 == ((long *)a0)[1] && (v27 == ((unsigned char *)a0)[0x10])))) {
    if (v27 & 1) { // branch-flip
      if (CONCAT17(v31,v30) == *(long *)((long)a0 + 0x19) && CONCAT17(v29,v28) == *(long *)((long)a0 + 0x11)) {
        *(unsigned long *)&v7[8] = v25;
        *(unsigned long *)v7 = 1;
        return *(unsigned __int128 *)v7;
      }
    }
    else if ((CONCAT17(v29,v28) == *(long *)((long)a0 + 0x11) && CONCAT17(v31,v30) == *(long *)((long)a0 + 0x19)) && v32 == *(int *)((long)a0 + 0x21)) {
      *(unsigned long *)&v7[8] = v25;
      *(unsigned long *)v7 = 1;
      return *(unsigned __int128 *)v7;
    }
  }
  *(unsigned long *)&v2[8] = 0;
  *(unsigned long *)v2 = (unsigned long)a1;
  return *(unsigned __int128 *)v2 << 0x40;
}

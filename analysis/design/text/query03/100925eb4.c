// Generated c pseudocode; not original source.
// Address: 0x100925eb4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE4editINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2E_5slice4iter4IterTINtNtNtB2E_3ops5range5RangejEjEEEECs8hsSsqM5tuH_9delta_app(long *a0,char (*a1)[16],unsigned long *a2,unsigned long *a3) // return-dupe
{
  unsigned long *v1; // stack - 0x268 | stack - 0x2a0 | x25 | x27
  unsigned long v2; // stack - 0x150 | stack - 0x278 | stack - 0x2d0 | x10 | x20 | x24
  void *v3; // x11 | x9
  char v4 [16]; // q1 | stack - 0x2b0 | stack - 0xc8 | stack - 0xd8 | x12 | x19 | x1:x0
  char v5 [16]; // stack - 0x270 | stack - 0x2a8 | stack - 0x2d8 | stack - 0xd8 | x11 | x19 | x27
  long v6; // stack - 0x210 | x8 | x9
  char v7 [16]; // q0 | stack - 0x230 | stack - 0x238 | stack - 0x240 | x23 | x24 | x8 | x9
  unsigned long v8; // stack - 0x280 | stack - 0x2c8 | x21 | x9
  unsigned long v9 [17]; // stack - 0x1f0
  unsigned long v10; // stack - 0x158 | stack - 0x280 | stack - 0x2c8 | x21 | x24 | x9
  void *v11 [4]; // d0 | d1 | q0 | q1 | stack - 0x100 | stack - 0x108 | stack - 0x88 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | stack - 0xf0 | stack - 0xf8 | x0 | x24
  long v12; // stack - 0x258 | x8
  char v13 [16]; // d0 | q0 | stack - 0x140 | stack - 0x148 | stack - 0x250 | stack - 0x258 | stack - 0xd8 | stack - 0xe0 | x8
  unsigned long v14; // stack - 0x168 | stack - 0x240 | x23 | x9
  unsigned long v15; // d0 | stack - 0x148 | stack - 0xe0
  void *v16; // x0 | x24
  unsigned long v17; // x0
  unsigned long v18; // x1
  unsigned long v19; // stack - 0x238 | stack - 0x2b0 | stack - 0xd8 | x1 | x10 | x12 | x19 | x24 | x8 | x9
  unsigned long v20; // x1
  long *v21; // stack - 0x200 | stack - 0x208 | stack - 0x2c0 | x10 | x23 | x25 | x5 | x6 | x8
  long v22; // stack - 0x248 | x19 | x8 | x9
  unsigned long v23; // x8
  unsigned long v24; // stack - 0x240 | stack - 0xe8 | x0 | x10 | x19 | x23 | x8 | x9
  unsigned long *v25; // x10 | x22 | x9
  unsigned long *v26; // x10 | x9
  long v27; // d0 | x10 | x11 | x8
  long *v28; // stack - 0x200 | x10 | x25
  unsigned long v29; // stack - 0x270 | stack - 0x2a8 | stack - 0x2d8 | stack - 0xd8 | x11 | x19 | x23 | x27
  unsigned long v30; // stack - 0x240 | stack - 0x298 | x23 | x9
  unsigned long v31; // stack - 0x150 | stack - 0x158 | stack - 0x238 | stack - 0x278 | stack - 0x280 | stack - 0x2c8 | stack - 0x2d0 | x10 | x19 | x20 | x21 | x24 | x8 | x9
  unsigned long v32; // stack - 0x150 | stack - 0x158 | stack - 0x238 | stack - 0x278 | stack - 0x280 | stack - 0x2c8 | stack - 0x2d0 | x10 | x19 | x20 | x21 | x24 | x8 | x9
  char (*v33)[16]; // stack - 0x2e0 | x1 | x26
  long v34; // q0
  long v35; // q1
  long v36; // stack - 0x290 | stack - 0xd0 | x21
  unsigned long v37; // stack - 0x278 | stack - 0x2d0 | x10 | x20
  unsigned long v38; // stack - 0x270 | stack - 0x2d8 | x11 | x19
  unsigned long *v39; // stack - 0x268 | x27
  unsigned long *v40; // stack - 0x260 | stack - 0x2b8 | x3 | x8
  long v41; // stack - 0x250 | x8
  long v42; // stack - 0x248 | x19 | x8
  char v43 [16]; // q0 | stack - 0x230 | stack - 0x240
  unsigned long v44; // stack - 0x220 | x10 | x8
  long v45; // stack - 0x218 | x11 | x8
  long *v46; // stack - 0x208 | x10 | x8
  long *v47; // stack - 0x200 | stack - 0x2f0 | x0 | x10 | x25 | x8
  unsigned int v48; // stack - 0x1f8 | w23 | w24
  unsigned long v49; // stack - 0x150 | stack - 0x158 | stack - 0x160 | stack - 0x238 | stack - 0x278 | stack - 0x280 | stack - 0x2c8 | stack - 0x2d0 | x10 | x19 | x20 | x21 | x24 | x8 | x9
  unsigned long v50; // stack - 0x150 | stack - 0x278 | stack - 0x2d0 | x10 | x20 | x24
  long v51; // q0 | stack - 0x140 | stack - 0xd8 | x23
  long v52; // d0 | d1 | stack - 0x138
  unsigned long v53; // q0 | q1 | stack - 0x130
  char v54 [16]; // d1 | q1 | stack - 0x128 | stack - 0xc0
  char v55 [16]; // q0 | stack - 0x118
  unsigned long v56; // stack - 0xe8 | x10 | x19 | x8
  long v57; // d0 | d1 | stack - 0x138 | stack - 0x248 | stack - 0x290 | stack - 0xd0 | x19 | x21 | x8
  unsigned long v58; // q0 | q1 | stack - 0x130 | stack - 0xc8
  unsigned long v59; // d1 | stack - 0x128 | stack - 0xc0
  unsigned long v60; // d0 | q1 | stack - 0x120 | stack - 0xb8
  char v61 [16]; // q0 | stack - 0x118 | stack - 0xb0
  char v62 [16]; // q0 | q1 | stack - 0x90 | stack - 0xa0
  char v63 [16]; // q0 | q2 | stack - 0x90 | stack - 0xa0
  unsigned long v64; // stack - 0x80 | stack - 0xe8 | x10 | x19 | x8
  
  if (a2 == a3)
    return;
  v1 = &a2[3];
  v32 = *a2;
  v2 = a2[1];
  v29 = a2[2];
  v12 = 0;
  v41 = 8;
  v42 = 0;
  v21 = (long *)a0[4];
  v8 = v32; // branch-flip
  v37 = v2;
  v38 = v29;
  v39 = v1;
  v40 = a3;
  if (a0[1]) {
    if (v21) {
label_1009264e4:
      *(unsigned __int128 *)v4 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x109536de0);
      v18 = SUB168(*(unsigned __int128 *)v4,8);
      v24 = SUB168(*(unsigned __int128 *)v4,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v18,0x10953b050); // return-dupe
      v33 = a1;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v33); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v6 = 0;
    v21 = &a0[1];
  }
  else {
    v6 = 1;
    if (!v21)
      v6 = 2;
  }
  v48 = 0;
  *(unsigned __int128 *)v7 = ZEXT816(0);
  v44 = 2;
  memcpy(&v43,&v7,0x10);
  v46 = v21;
  v47 = a0;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE4seekjECs8hsSsqM5tuH_9delta_app(v7,&v8,0);
  v36 = 0;
  v14 = *(unsigned long *)v7;
  v49 = *(unsigned long *)&v7[8];
  v10 = v32;
  v50 = v2;
  v30 = *(unsigned long *)v7;
  v24 = *(unsigned long *)v7;
  v31 = *(unsigned long *)&v7[8];
  v19 = *(unsigned long *)&v7[8];
  while( true ) {
    if (v44 != 2) {
      v24 = v44 | v24;
      v19 = v45 + v19;
    }
    v10 = v32;
    v50 = v2;
    if ((!(v24 & 1)) && (v19 <= v32)) {
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE4seekjECs8hsSsqM5tuH_9delta_app(v7,&v10,0);
      v30 = *(unsigned long *)v7;
      if ((!(*(unsigned long *)v7 & 1)) && (*(unsigned long *)&v7[8] < v32)) {
        if (v44 != 2) { // branch-flip
          v30 = 0;
          if ((!(v44 & 1)) && (v45 + *(unsigned long *)&v7[8] == v32)) {
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v7);
            v30 = *(unsigned long *)v7;
          }
        }
        else {
          v30 = 0;
        }
      }
      v14 = v30;
      v49 = *(unsigned long *)&v7[8];
      v31 = *(unsigned long *)&v7[8];
    }
    v21 = v47;
    if (!(v30 & 1)) {
      v19 = v32 - v31;
      if (v31 <= v32 && v19) {
        v31 = v48;
        if (!v48) {
          __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068); // return-dupe
          *(unsigned long *)&v13[8] = v41; // return-dupe
          *(unsigned long *)v13 = v12;
          v57 = v42;
          __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEECs8hsSsqM5tuH_9delta_app(a0,v13);
          return;
        }
        v22 = v31 << 3;
        v25 = v9;
        v28 = v47;
        while( true ) {
          v27 = *v28;
          v26 = &v25[1];
          v24 = *v25;
          v18 = *(unsigned int *)(v27 + 0x228);
          if (*(unsigned int *)(v27 + 0x10) & 1) break;
          if (v18 <= v24) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v18,0x10953b050);
            v33 = a1;
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v33);
          }
          v28 = (long *)(v27 + v24 * 8 + 0x230);
          v22 -= 8;
          v25 = v26;
          if (!v22) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
            *(unsigned long *)&v13[8] = v41;
            *(unsigned long *)v13 = v12;
            v57 = v42;
            __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEECs8hsSsqM5tuH_9delta_app(a0,v13);
            return;
          }
        }
        if (v18 <= v24) {
label_1009264c8:
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953bf20);
          v19 = v20;
          v31 = v23;
label_1009264d4:
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v31,v19,0x10953b050);
          goto label_1009264e4;
        }
        v27 += v24 * 0x68;
        v52 = *(long *)(v27 + 0x240);
        v53 = *(unsigned long *)(v27 + 0x248);
        *(unsigned __int128 *)v54 = *(char (*)[16])(v27 + 0x250);
        *(unsigned __int128 *)v55 = *(char (*)[16])(v27 + 0x260);
        v24 = *(unsigned long *)(v27 + 0x278);
        v3 = *(void **)(v27 + 0x270);
        if (*(unsigned long *)(v27 + 0x290) <= 1) {
          v24 = *(unsigned long *)(v27 + 0x290);
          v3 = (void *)(v27 + 0x270);
        }
        v33 = (char (*)[16])(v24 << 5);
        if (2 <= v24) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v16 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v33,8);
          if (!v16) {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v33);
          }
          memcpy(v16,v3,(unsigned long)v33);
          v11[0] = v16;
          v22 = 8;
          v31 = v48;
          v21 = v47;
          v56 = v24;
        }
        else {
          memcpy(v11,v3,(unsigned long)v33);
          v22 = 0x20;
        }
        *(unsigned long *)((long)v11 + v22) = v24;
        v57 = v52;
        v58 = v53;
        v59 = *(unsigned long *)v54;
        v60 = *(unsigned long *)&v54[8];
        *(unsigned long *)&v62[8] = (unsigned long)v11[1];
        *(unsigned long *)v62 = (unsigned long)v11[0];
        *(unsigned long *)&v63[8] = (unsigned long)v11[3];
        *(unsigned long *)v63 = (unsigned long)v11[2];
        memcpy(&v61,&v55,0x10);
        v64 = v56;
        v17 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(v21);
        v21 = NULL;
        if (v6 != 2)
          v21 = &v6;
        __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E4editINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB3T_5slice4iter4IterTINtNtNtB3T_3ops5range5RangejEjEEEE0ECs8hsSsqM5tuH_9delta_app(v17,v9,v31,v19,&v12,1,v21);
        *(unsigned long *)&v4[8] = 0;
        *(unsigned long *)v4 = v19;
        *(unsigned __int128 *)v13 = *(unsigned __int128 *)v4 << 0x40;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v13,1);
        v14 = 0;
        v49 = v32;
        v31 = v32;
      }
    }
    v22 = v42;
    if (v29) {
      if (v42 == v12)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&v12);
      v35 = ((long *)*a1)[1];
      v27 = *(long *)a1[1];
      v34 = *(long *)&a1[1][8];
      v21 = (long *)(v41 + v22 * 0x30);
      v21[1] = *(long *)*a1;
      v21[2] = v35;
      *(unsigned __int128 *)v4 = *a1;
      v21[3] = v27;
      v21[4] = v34;
      *v21 = v36;
      *(char *)&v21[5] = 0;
      v42 = v22 + 1;
      *(unsigned long *)&v5[8] = 0;
      *(unsigned long *)v5 = v29;
      *(unsigned __int128 *)v13 = *(unsigned __int128 *)v5 << 0x40;
      v59 = SUB168(*(unsigned __int128 *)v4,8);
      v58 = SUB168(*(unsigned __int128 *)v4,0);
      v60 = *(unsigned long *)a1[1];
      v61[8] = 0;
      *(unsigned long *)v61 = *(unsigned long *)&a1[1][8];
      *(unsigned __int128 *)v62 = ZEXT816(0);
      v64 = 0;
      v57 = v36;
      memcpy(&v63,&v62,0x10);
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v13,1);
      v36 = v29 + v36;
    }
    v32 = v31;
    if (!(((unsigned int)v30 | (unsigned int)(v2 <= v31)) & 1)) {
      do {
        while( true ) {
          v29 = v48;
          if (!v48) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
            *(unsigned long *)&v13[8] = v41;
            *(unsigned long *)v13 = v12;
            v57 = v42;
            __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEECs8hsSsqM5tuH_9delta_app(a0,v13);
            return;
          }
          v22 = v29 << 3;
          v21 = v47;
          v25 = v9;
          while( true ) {
            v27 = *v21;
            v26 = &v25[1];
            v31 = *v25;
            v19 = *(unsigned int *)(v27 + 0x228);
            if (*(unsigned int *)(v27 + 0x10) & 1) break;
            if (v19 <= v31) goto label_1009264d4;
            v21 = (long *)(v27 + v31 * 8 + 0x230);
            v22 -= 8;
            v25 = v26;
            if (!v22) {
              __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
              *(unsigned long *)&v13[8] = v41;
              *(unsigned long *)v13 = v12;
              v57 = v42;
              __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEECs8hsSsqM5tuH_9delta_app(a0,v13);
              return;
            }
          }
          if (v19 <= v31) {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953bf38);
            goto label_1009264c8;
          }
          v27 += v31 * 0x68;
          v19 = *(unsigned long *)(v27 + 0x278);
          if (*(unsigned long *)(v27 + 0x290) <= 1)
            v19 = *(unsigned long *)(v27 + 0x290);
          if (!v19) break;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE4seekB2k_ECs8hsSsqM5tuH_9delta_app(v7,&v14,1);
          v31 = v32;
          if (v2 <= v32) goto label_100925fb0;
        }
        if ((*(unsigned long *)(v27 + 0x230) & 1) || (v31 = *(long *)(v27 + 0x238) + v32, v2 < v31)) {
          v52 = *(long *)(v27 + 0x240);
          v53 = *(unsigned long *)(v27 + 0x248);
          *(unsigned __int128 *)v54 = *(char (*)[16])(v27 + 0x250);
          *(unsigned __int128 *)v55 = *(char (*)[16])(v27 + 0x260);
          v56 = 0;
          v15 = 0;
          v51 = v2 - v32;
          __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(&v15,a1);
          v17 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(v47);
          v21 = NULL;
          if (v6 != 2)
            v21 = &v6;
          __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E4editINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB3T_5slice4iter4IterTINtNtNtB3T_3ops5range5RangejEjEEEE0ECs8hsSsqM5tuH_9delta_app(v17,v9,v48,v2 - v32,&v12,1,v21);
          *(unsigned long *)&v62[8] = (unsigned long)v11[1];
          *(unsigned long *)v62 = (unsigned long)v11[0];
          *(unsigned long *)&v63[8] = (unsigned long)v11[3];
          *(unsigned long *)v63 = (unsigned long)v11[2];
          v64 = v56;
          *(unsigned long *)&v13[8] = v51;
          *(unsigned long *)v13 = v15;
          v57 = v52;
          v58 = v53;
          v60 = SUB168(*(unsigned __int128 *)v54,8);
          v59 = SUB168(*(unsigned __int128 *)v54,0);
          memcpy(&v61,&v55,0x10);
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v7,v13,1);
          v30 = 0;
          v49 = v2;
          v31 = v2;
          goto label_100925fbc;
        }
        v17 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(v47);
        v21 = NULL;
        if (v6 != 2)
          v21 = &v6;
        __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMNtB14_14content_spliceINtB14_13FragmentIndexB1R_B2e_E20delete_content_range0ECs8hsSsqM5tuH_9delta_app(v17,v9,v29,a1,1,v21);
        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v7);
        v14 = 0;
        v49 = v31;
        v32 = v31;
      } while (v31 < v2);
label_100925fb0:
      v30 = 0;
    }
label_100925fbc:
    if (v1 == a3) {
      *(unsigned long *)&v13[8] = v41;
      *(unsigned long *)v13 = v12;
      v57 = v42;
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEECs8hsSsqM5tuH_9delta_app(a0,v13);
      return;
    }
    v32 = *v1;
    v2 = v1[1];
    v29 = v1[2];
    v1 = &v1[3];
    v10 = v32;
    v50 = v2;
    v24 = *(unsigned long *)v7;
    v19 = *(unsigned long *)&v7[8];
  }
}

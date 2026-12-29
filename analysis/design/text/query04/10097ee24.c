// Generated c pseudocode; not original source.
// Address: 0x10097ee24; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E22join_incoming_fragmentCs8hsSsqM5tuH_9delta_app(void *a0,unsigned int *a1,unsigned int a2,unsigned long *a3,unsigned int a4) // return-dupe x4
{
  char v1; // stack - 0x518 | w8
  unsigned int *v2; // x1 | x8
  char v3 [16]; // q0 | q1 | stack - 0x520 | stack - 0x528 | stack - 0x530 | stack - 0x578 | stack - 0x588 | stack - 0x590 | stack - 0x598
  char v4 [16]; // q1 | stack - 0x4f0 | stack - 0x57f | stack - 0x580 | stack - 0x587 | stack - 0x588 | w8 | w9
  char v5 [16]; // q2 | stack - 0x56f | stack - 0x573 | stack - 0x577 | stack - 0x578 | w13
  char v6 [16]; // q0 | stack - 0x4e0 | stack - 0x56f | stack - 0x573 | stack - 0x577 | stack - 0x578 | w13
  char v7 [16]; // q2 | stack - 0x56f | stack - 0x573 | stack - 0x577 | stack - 0x578 | w13
  void *v8; // d0 | stack - 0x568 | x0 | x25
  char v9 [16]; // d0 | q0 | stack - 0x508 | stack - 0x510 | stack - 0x5a0 | stack - 0x5a8 | x20 | x22 | x23 | x8
  long v10; // d0 | d1 | stack - 0x500 | stack - 0x598 | x25 | x8
  unsigned long v11; // d0 | stack - 0x510 | stack - 0x5a8
  unsigned char v12; // stack - 0x530 | w8
  unsigned long v13; // d0 | q0 | stack - 0x538 | x8
  char v14; // stack - 0x520
  char v15; // stack - 0x528
  void *v16; // x0 | x25
  long v17; // x8
  long *v18; // x8
  char (*v19)[16]; // x8
  long v20; // stack - 0x598 | x25 | x28 | x9
  unsigned long v21; // stack - 0x548 | stack - 0x560 | stack - 0x5a0 | x10 | x20 | x21 | x22 | x23 | x8 | x9
  unsigned long v22; // stack - 0x500 | stack - 0x5a0 | x20 | x23 | x8 | x9
  unsigned long v23; // x20
  unsigned long v24; // x23
  unsigned long v25; // stack - 0x5a0 | x23 | x8
  unsigned long v26; // x26
  long v27; // x20 | x28 | x9
  unsigned long v28; // q0 | stack - 0x508 | stack - 0x5a0 | x20 | x22 | x23 | x8
  unsigned long v29; // q0 | q1 | stack - 0x4f8 | stack - 0x590 | x9
  unsigned char v30; // stack - 0x588 | w9
  undefined7 v31; // stack - 0x587
  char v32; // stack - 0x580
  undefined7 v33; // stack - 0x57f
  char v34; // stack - 0x578
  int v35; // stack - 0x577 | w13
  unsigned int v36; // stack - 0x573 | w9
  undefined7 v37; // stack - 0x56f
  unsigned long v38; // q0 | stack - 0x548 | stack - 0x560 | x10 | x8 | x9
  unsigned long v39; // d1 | stack - 0x558
  unsigned long v40; // q1 | stack - 0x550
  unsigned long v41; // stack - 0x548 | x10 | x21 | x8 | x9
  long v42; // d0 | stack - 0x540 | x8 | x9
  undefined7 v43; // stack - 0x52f
  undefined7 v44; // stack - 0x527
  int v45; // stack - 0x51f | w12
  unsigned int v46; // stack - 0x51b | w8
  undefined7 v47; // stack - 0x517
  char v48 [16]; // d0 | d1 | q0 | q1 | stack - 0x4f8 | stack - 0x500 | stack - 0x590 | stack - 0x598 | stack - 0x5a0 | w8 | x23 | x8 | x9
  void *v49; // d0 | stack - 0x4d0 | stack - 0x568
  unsigned long v50; // q0 | stack - 0x4c8 | stack - 0x560 | x9
  unsigned long v51; // d1 | stack - 0x4c0 | stack - 0x558
  unsigned long v52; // q1 | stack - 0x4b8 | stack - 0x550
  unsigned long v53; // stack - 0x4b0 | stack - 0x548 | x8
  
  if (*a1 & 1) {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c638);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v24); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v26 = *(unsigned long *)&a1[2];
  v27 = ((long *)a0)[0xd4];
  v10 = *(long *)&a1[4];
  v29 = *(unsigned long *)&a1[6];
  *(unsigned __int128 *)v3 = *(char (*)[16])&a1[8];
  v33 = SUB167(*(unsigned __int128 *)v3,9);
  v32 = SUB161(*(unsigned __int128 *)v3,8);
  v31 = SUB167(*(unsigned __int128 *)v3,1);
  v30 = SUB161(*(unsigned __int128 *)v3,0);
  *(unsigned __int128 *)v3 = *(char (*)[16])&a1[0xc];
  v37 = SUB167(*(unsigned __int128 *)v3,9);
  v36 = SUB164(*(unsigned __int128 *)v3,5);
  v35 = SUB164(*(unsigned __int128 *)v3,1);
  v34 = SUB161(*(unsigned __int128 *)v3,0);
  v21 = *(unsigned long *)&a1[0x12];
  v2 = *(unsigned int **)&a1[0x10];
  if (*(unsigned long *)&a1[0x18] <= 1) {
    v21 = *(unsigned long *)&a1[0x18];
    v2 = &a1[0x10];
  }
  v24 = v21 << 5;
  if (2 <= v21) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v24,8);
    if (!v16) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v24);
    }
    memcpy(v16,v2,v24);
    v8 = v16;
    v17 = 8;
    v20 = ((long *)a0)[0xd4];
    v41 = v21;
  }
  else {
    memcpy(&v8,v2,v24);
    v17 = 0x20;
    v20 = v27;
  }
  v25 = v26 - v27;
  *(unsigned long *)((long)&v8 + v17) = v21;
  v20 = v10 + v20;
  v11 = 0;
  v28 = v25;
  v10 = v20;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19fragment_span_at_idCs8hsSsqM5tuH_9delta_app(v9,((unsigned long *)a0)[0xaf],&v10);
  if (*(unsigned long *)v9 != 2) { // branch-flip
    if (v41 <= 1)
      v38 = v41;
    if (a2 & 1) { // branch-flip
      if (!v38) {
        v21 = *a3;
        v22 = v21;
        if (v25 <= v21)
          v22 = v25;
        *a3 = v21 - v22;
        v25 = v22;
        if (!(a4 & 1)) {
          v27 = ((long *)a0)[0xa4];
          if (v27 == ((long *)a0)[0xa2])
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_((long)a0 + 0x510);
          v19 = (char (*)[16])(((long *)a0)[0xa3] + v27 * 0x38);
          *(unsigned long *)&v3[8] = v29;
          *(unsigned long *)v3 = v10;
          *(unsigned long *)v19[1] = CONCAT71(v31,v30);
          *(unsigned long *)&v19[1][8] = CONCAT71(v33,v32);
          *(unsigned long *)v19[2] = CONCAT35((undefined3)v36,CONCAT41(v35,v34));
          *(unsigned long *)&v19[2][8] = CONCAT71(v37,((char *)&v36)[3]);
          *v19 = *(unsigned __int128 *)v3;
          *(unsigned long *)v19[3] = v22;
          ((long *)a0)[0xa4] = v27 + 1;
          v22 = ((long *)a0)[0xd4] + v22;
          ((unsigned long *)a0)[0xd4] = v22;
          goto label_10097f0cc;
        }
      }
    }
    else if (!v38) {
      v21 = ((unsigned long *)a0)[0xd5];
      if (v21) {
        v22 = v21;
        if (v25 <= v21)
          v22 = v25;
        ((long *)a0)[0xd5] = v21 - v22;
        v22 = ((long *)a0)[0xd4] + v22;
        ((unsigned long *)a0)[0xd4] = v22;
        goto label_10097f0cc;
      }
label_10097f400:
      v23 = 0;
      goto label_10097f0e8;
    }
    v22 = ((long *)a0)[0xd4] + v25;
    ((unsigned long *)a0)[0xd4] = v22;
  }
  else {
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19fragment_span_at_idCs8hsSsqM5tuH_9delta_app(v9,(long)a0 + 0x580,&v10);
    if (*(unsigned long *)v9 == 2) {
      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17fragment_ids_fromCs8hsSsqM5tuH_9delta_app(v9,(long)a0 + 0x580,&v10);
      if (*(unsigned long *)v9 != -1) { // branch-flip
        if (*(unsigned int *)&v48[8]) {
          v18 = *(long **)&(&v12)[(unsigned int)*(unsigned int *)&v48[8] * 0x48UL];
          if ((*v18 == 1) && (v21 = (&v13)[(unsigned int)*(unsigned int *)&v48[8] * 9UL], v21 < *(unsigned int *)&v18[0xe3])) {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtB7_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1N_5delta7DeltaIdENtB5_11BTreeNodeIdEINtB16_18CowBTreeMapSummaryB1I_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v9);
            v13 = v18[v21 * 7 + 0xe6];
            v43 = (undefined7)((unsigned long)v18[v21 * 7 + 0xe7] >> 8);
            v12 = v18[v21 * 7 + 0xe7];
            *(unsigned __int128 *)v3 = *(char (*)[16])&v18[v21 * 7 + 0xe8];
            v46._0_3_ = SUB163(*(unsigned __int128 *)v3,0xd);
            v45 = SUB164(*(unsigned __int128 *)v3,9);
            v14 = SUB161(*(unsigned __int128 *)v3,8);
            v44 = SUB167(*(unsigned __int128 *)v3,1);
            v15 = SUB161(*(unsigned __int128 *)v3,0);
            v42 = v18[v21 * 7 + 0xe5];
            v1 = *(char *)&v18[v21 * 7 + 0xea];
label_10097f164:
            if (((v1 == ((char *)&v36)[3]) && (v13 == v29)) && (v12 == v30)) {
              if (v12 & 1) { // branch-flip
                if (CONCAT17(v14,v44) == CONCAT17(v34,v33) && CONCAT17(v15,v43) == CONCAT17(v32,v31)) {
label_10097f1b0:
                  v28 = v42 - v20;
                  if (v25 <= v28)
                    v28 = v25;
                  v11 = 0;
                  v25 = v28;
                }
              }
              else if ((CONCAT17(v15,v43) == CONCAT17(v32,v31) && CONCAT17(v14,v44) == CONCAT17(v34,v33)) && v45 == v35) goto label_10097f1b0;
            }
          }
        }
      }
      else if (*(unsigned int *)v4) {
        v18 = *(long **)&(&v14)[(unsigned int)*(unsigned int *)v4 * 0x40UL];
        if ((*v18 == 1) && (v21 = *(unsigned long *)&(&v15)[(unsigned int)*(unsigned int *)v4 * 0x40UL], v21 < *(unsigned int *)&v18[0xc3])) {
          v42 = v18[v21 * 6 + 0xc4];
          v13 = v18[v21 * 6 + 0xc5];
          *(unsigned __int128 *)v3 = *(char (*)[16])&v18[v21 * 6 + 0xc6];
          v44 = SUB167(*(unsigned __int128 *)v3,9);
          v15 = SUB161(*(unsigned __int128 *)v3,8);
          v43 = SUB167(*(unsigned __int128 *)v3,1);
          v12 = SUB161(*(unsigned __int128 *)v3,0);
          *(unsigned __int128 *)v3 = *(char (*)[16])&v18[v21 * 6 + 200];
          v47 = SUB167(*(unsigned __int128 *)v3,9);
          v46 = SUB164(*(unsigned __int128 *)v3,5);
          v45 = SUB164(*(unsigned __int128 *)v3,1);
          v14 = SUB161(*(unsigned __int128 *)v3,0);
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionB13_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v9[8]);
          v1 = ((char *)&v46)[3];
          if (((char *)&v46)[3] != '\x02') goto label_10097f164;
        }
      }
      v21 = v38;
      if (v41 <= 1)
        v21 = v41;
      if (v21) {
        v27 = ((long *)a0)[0xa7];
        if (v27 == ((long *)a0)[0xa5])
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
        v18 = (long *)(((long *)a0)[0xa6] + v27 * 0x30);
        *(unsigned int *)&v5[1] = v35;
        v5[0] = v34;
        *(unsigned int *)&v5[5] = v36;
        memcpy(&v5[9],&v37,7);
        v18[2] = CONCAT71(v31,v30);
        v18[3] = CONCAT71(v33,v32);
        *(char (*)[16])&v18[4] = *(unsigned __int128 *)v5;
        *v18 = v10;
        v18[1] = v29;
        ((long *)a0)[0xa7] = v27 + 1;
        v49 = v8;
        v50 = v38;
        v51 = v39;
        v52 = v40;
        v53 = v41;
        *(unsigned long *)&v9[8] = v28;
        *(unsigned long *)v9 = v11;
        *(unsigned long *)&v48[8] = v29;
        *(unsigned long *)v48 = v10;
        *(unsigned int *)&v6[1] = v35;
        v6[0] = v34;
        *(unsigned int *)&v6[5] = v36;
        memcpy(&v6[9],&v37,7);
        memcpy(&v4[1],&v31,7);
        v4[0] = v30;
        v4[8] = v32;
        memcpy(&v4[9],&v33,7);
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v9,1);
        v25 = ((long *)a0)[0xd4] + v25;
        ((unsigned long *)a0)[0xd4] = v25;
        if (v25 < v26)
          return 1;
        goto label_10097f370;
      }
      if (a2) { // branch-flip
        v22 = *a3;
        v21 = v22;
        if (v25 <= v22)
          v21 = v25;
        if (a4 & 1) {
          *(unsigned __int128 *)v9 = *(char (*)[16])((long)a0 + 0x558);
          *(unsigned __int128 *)v48 = *(char (*)[16])((long)a0 + 0x568);
          __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(&v11,v9);
        }
        *a3 = v22 - v21;
        v11 = 0;
        v27 = ((long *)a0)[0xa7];
        v28 = v21;
        if (v27 == ((long *)a0)[0xa5]) {
label_10097f2f0:
          v11 = 0;
          v28 = v21;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
        }
      }
      else {
        v21 = ((unsigned long *)a0)[0xd5];
        if (!v21) goto label_10097f400;
        if (v25 <= v21)
          v21 = v25;
        *(unsigned __int128 *)v9 = *(char (*)[16])((long)a0 + 0x558);
        *(unsigned __int128 *)v48 = *(char (*)[16])((long)a0 + 0x568);
        __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(&v11,v9);
        ((long *)a0)[0xd5] = ((long *)a0)[0xd5] - v21;
        v11 = 0;
        v27 = ((long *)a0)[0xa7];
        v28 = v21;
        if (v27 == ((long *)a0)[0xa5]) goto label_10097f2f0;
      }
      v18 = (long *)(((long *)a0)[0xa6] + v27 * 0x30);
      *(unsigned int *)&v7[1] = v35;
      v7[0] = v34;
      *(unsigned int *)&v7[5] = v36;
      memcpy(&v7[9],&v37,7);
      v18[2] = CONCAT71(v31,v30);
      v18[3] = CONCAT71(v33,v32);
      *(char (*)[16])&v18[4] = *(unsigned __int128 *)v7;
      *v18 = v10;
      v18[1] = v29;
      ((long *)a0)[0xa7] = v27 + 1;
      v49 = v8;
      v50 = v38;
      v51 = v39;
      v52 = v40;
      v53 = v41;
      *(unsigned long *)&v9[8] = v28;
      *(unsigned long *)v9 = v11;
      *(unsigned long *)&v48[8] = v29;
      *(unsigned long *)v48 = v10;
      *(unsigned int *)&v6[1] = v35;
      v6[0] = v34;
      *(unsigned int *)&v6[5] = v36;
      memcpy(&v6[9],&v37,7);
      memcpy(&v4[1],&v31,7);
      v4[0] = v30;
      v4[8] = v32;
      memcpy(&v4[9],&v33,7);
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v9,1);
      v21 = ((long *)a0)[0xd4] + v21;
      ((unsigned long *)a0)[0xd4] = v21;
      if (v21 < v26)
        return 1;
label_10097f370:
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0);
      ((unsigned long *)a0)[0xd4] = 0;
      return 1;
    }
    if (v25 <= *(unsigned long *)v48)
      *(unsigned long *)v48 = v25;
    if (v41 <= 1)
      v38 = v41;
    v22 = *(unsigned long *)v48;
    if (!v38) {
      if (!(a2 & 1)) {
        v21 = ((unsigned long *)a0)[0xd5];
        if (!v21) goto label_10097f400;
        v22 = v21;
        if (*(unsigned long *)v48 <= v21)
          v22 = *(unsigned long *)v48;
        ((long *)a0)[0xd5] = v21 - v22;
        v22 = ((long *)a0)[0xd4] + v22;
        ((unsigned long *)a0)[0xd4] = v22;
        goto label_10097f0cc;
      }
      v21 = *a3;
      v22 = v21;
      if (*(unsigned long *)v48 <= v21)
        v22 = *(unsigned long *)v48;
      *a3 = v21 - v22;
    }
    v22 = ((long *)a0)[0xd4] + v22;
    ((unsigned long *)a0)[0xd4] = v22;
  }
label_10097f0cc:
  if (v26 <= v22) {
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0);
    ((unsigned long *)a0)[0xd4] = 0;
  }
  v23 = 1;
label_10097f0e8:
  if (2 <= v41) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v41 << 5,8);
    return v23;
  }
  return v23;
}

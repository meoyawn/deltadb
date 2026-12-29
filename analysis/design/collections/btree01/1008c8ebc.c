// Generated c pseudocode; not original source.
// Address: 0x1008c8ebc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_11BTreeNodeIdENtNtB7_9allocator12ArcAllocatorE17append_leaf_itemsCs8hsSsqM5tuH_9delta_app(void *a0,void *a1,long a2,unsigned long a3,unsigned long *a4,unsigned long a5) // return-dupe x12
{
  unsigned long *v1; // x13 | x25 | x8
  unsigned long v2; // stack - 0x118 | x10 | x8
  unsigned int v3; // w8
  char v4 [16]; // q0 | stack - 0x80 | stack - 0xa9 | stack - 0xb0 | stack - 0xb1 | stack - 0xc9 | stack - 0xd0 | stack - 0xd1
  char v5 [16]; // q0 | stack - 0x80 | stack - 0xa9 | stack - 0xb0 | stack - 0xb1 | stack - 0xe9 | stack - 0xf0 | stack - 0xf1
  unsigned long v6; // stack - 0x98 | x22 | x28
  unsigned long *v7; // x13 | x14 | x25 | x8 | x9
  unsigned long *v8; // x14
  unsigned long *v9; // stack - 0x110 | x15
  unsigned long v10; // q0 | stack - 0x98 | x22
  unsigned long v11; // x24 | x9
  char v12; // stack - 0x90 | w26
  char v13; // w27
  unsigned long v14; // stack - 0x98 | x28
  unsigned long v15; // d0 | stack - 0xf1
  unsigned long v16; // d0 | stack - 0x100 | stack - 0xc0
  undefined7 v17; // stack - 0xb8 | stack - 0xf8
  char v18; // stack - 0xb1 | stack - 0xf1
  undefined7 v19; // stack - 0xb0 | stack - 0xf0
  unsigned long v20; // q0 | stack - 0xa9 | stack - 0xe9
  undefined7 v21; // stack - 0xd8
  char v22; // stack - 0xb1 | stack - 0xd1
  undefined7 v23; // stack - 0xb0 | stack - 0xd0
  unsigned long v24; // q0 | stack - 0xc9
  unsigned long v25; // d0 | stack - 0xc0 | stack - 0xe0
  undefined7 v26; // stack - 0xb8 | stack - 0xd8
  char v27; // stack - 0xb1 | stack - 0xd1
  undefined7 v28; // stack - 0xb0 | stack - 0xd0
  unsigned long v29; // q0 | stack - 0xa9 | stack - 0xc9
  char v30; // stack - 0x90 | w26 | w27
  unsigned long v31; // d0 | stack - 0x100 | stack - 0x8f | stack - 0xc0 | stack - 0xe0
  undefined7 v32; // stack - 0x87 | stack - 0xb8 | stack - 0xd8 | stack - 0xf8
  char v33; // stack - 0x80 | stack - 0xb1 | stack - 0xd1 | stack - 0xf1
  char v34 [15]; // stack - 0x7f
  
  if (!a2)
    return;
  v9 = ((unsigned long **)a1)[3];
  v7 = ((unsigned long **)a1)[1];
  if (!a4) {
    v11 = ((unsigned int *)a0)[2];
    while( true ) {
      if (v7 == v9)
        return;
      v1 = &v7[0xb];
      ((unsigned long **)a1)[1] = v1;
      v13 = *(char *)&v7[1];
      if (v13 == '\x02')
        return;
      v14 = *v7;
      v16 = *(unsigned long *)((long)v7 + 9);
      v17 = (undefined7)*(unsigned long *)((long)v7 + 0x11);
      v15 = v7[3];
      v20 = v7[4];
      v19 = (undefined7)((unsigned long)v15 >> 8);
      v18 = (char)v15;
      v10 = v7[5];
      v12 = *(char *)&v7[6];
      if (0x20 <= v11) { // branch-flip
        v25 = *(unsigned long *)((long)v7 + 0x31);
        v26 = (undefined7)*(unsigned long *)((long)v7 + 0x39);
        v29 = v7[9];
        v28 = (undefined7)((unsigned long)v7[8] >> 8);
        v27 = (char)v7[8];
        if (v12 != '\xff') goto label_1008c92f4;
      }
      else {
        v8 = (unsigned long *)((long)a0 + v11 * 0x28 + 0x10);
        *v8 = v10;
        *(char *)&v8[1] = v12;
        v10 = *(unsigned long *)((long)v7 + 0x39);
        *(unsigned long *)((long)v8 + 9) = *(unsigned long *)((long)v7 + 0x31);
        *(unsigned long *)((long)v8 + 0x11) = v10;
        v10 = v7[9];
        v8[3] = v7[8];
        v8[4] = v10;
        v11 += 1;
        ((unsigned int *)a0)[2] = (int)v11;
      }
      v3 = ((unsigned int *)a0)[0x144];
      v30 = v13;
      if (0x1f < v3) {
        v31 = v16; // return-dupe
        v32 = v17;
        memcpy(&v5[1],&v19,7);
        v5[0] = v18;
        *(unsigned long *)&v5[8] = v20;
        v34._0_15_ = SUB1615(*(unsigned __int128 *)v5,1);
        v33 = v18;
        v6 = v14;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v6,0x109538d68,0x10953a198); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v7 = (unsigned long *)((long)a0 + v3 * 0x28UL + 0x518);
      *v7 = v14;
      *(char *)&v7[1] = v13;
      *(unsigned long *)((long)v7 + 9) = v16;
      *(unsigned long *)((long)v7 + 0x11) = CONCAT17(v18,v17);
      v7[3] = v15;
      v7[4] = v20;
      ((int *)a0)[0x144] = v3 + 1;
      a2 -= 1;
      v7 = v1;
      if (!a2)
        return;
    }
  }
  v2 = a4[1];
  v11 = ((unsigned int *)a0)[2];
  if (!(*a4 & 1)) {
    if (!(a5 & 1)) {
      while( true ) {
        if (v7 == v9)
          return;
        v1 = &v7[0xb];
        ((unsigned long **)a1)[1] = v1;
        v13 = *(char *)&v7[1];
        if (v13 == '\x02')
          return;
        v14 = *v7;
        v16 = *(unsigned long *)((long)v7 + 9);
        v17 = (undefined7)*(unsigned long *)((long)v7 + 0x11);
        v15 = v7[3];
        v20 = v7[4];
        v19 = (undefined7)((unsigned long)v15 >> 8);
        v18 = (char)v15;
        v10 = v7[5];
        v12 = *(char *)&v7[6];
        v25 = *(unsigned long *)((long)v7 + 0x31);
        v21 = (undefined7)*(unsigned long *)((long)v7 + 0x39);
        *(unsigned __int128 *)v4 = *(char (*)[16])&v7[8];
        v24 = SUB168(*(unsigned __int128 *)v4,8);
        v23 = SUB167(*(unsigned __int128 *)v4,1);
        v22 = SUB161(*(unsigned __int128 *)v4,0);
        if (*(unsigned char *)&v7[10] & 1)
          __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapuNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertCs8hsSsqM5tuH_9delta_app(v2 + 8,a3);
        if (0x20 <= v11) { // branch-flip
          v26 = v21;
          v29 = v24;
          v27 = v22;
          v28 = v23;
          if (v12 != '\xff') goto label_1008c92f4;
        }
        else {
          v7 = (unsigned long *)((long)a0 + v11 * 0x28 + 0x10);
          *v7 = v10;
          *(char *)&v7[1] = v12;
          *(unsigned long *)((long)v7 + 9) = v25;
          *(unsigned long *)((long)v7 + 0x11) = CONCAT17(v22,v21);
          v7[3] = SUB168(*(unsigned __int128 *)v4,0);
          v7[4] = v24;
          v11 += 1;
          ((unsigned int *)a0)[2] = (int)v11;
        }
        v3 = ((unsigned int *)a0)[0x144];
        v30 = v13;
        if (0x20 <= v3) {
          v31 = v16;
          v32 = v17;
          memcpy(&v5[1],&v19,7);
          v5[0] = v18;
          *(unsigned long *)&v5[8] = v20;
          v34._0_15_ = SUB1615(*(unsigned __int128 *)v5,1);
          v33 = v18;
          v6 = v14;
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v6,0x109538d68,0x10953a198);
        }
        v7 = (unsigned long *)((long)a0 + v3 * 0x28UL + 0x518);
        *v7 = v14;
        *(char *)&v7[1] = v13;
        *(unsigned long *)((long)v7 + 9) = v16;
        *(unsigned long *)((long)v7 + 0x11) = CONCAT17(v18,v17);
        v7[3] = v15;
        v7[4] = v20;
        ((int *)a0)[0x144] = v3 + 1;
        a2 -= 1;
        v7 = v1;
        if (!a2)
          return;
      }
    }
    while( true ) {
      if (v7 == v9)
        return;
      v1 = &v7[0xb];
      ((unsigned long **)a1)[1] = v1;
      v13 = *(char *)&v7[1];
      if (v13 == '\x02')
        return;
      v14 = *v7;
      v16 = *(unsigned long *)((long)v7 + 9);
      v17 = (undefined7)*(unsigned long *)((long)v7 + 0x11);
      v15 = v7[3];
      v20 = v7[4];
      v19 = (undefined7)((unsigned long)v15 >> 8);
      v18 = (char)v15;
      v10 = v7[5];
      v12 = *(char *)&v7[6];
      v25 = *(unsigned long *)((long)v7 + 0x31);
      v21 = (undefined7)*(unsigned long *)((long)v7 + 0x39);
      *(unsigned __int128 *)v4 = *(char (*)[16])&v7[8];
      v24 = SUB168(*(unsigned __int128 *)v4,8);
      v23 = SUB167(*(unsigned __int128 *)v4,1);
      v22 = SUB161(*(unsigned __int128 *)v4,0);
      __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapuNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertCs8hsSsqM5tuH_9delta_app(v2 + 8,a3);
      if (0x20 <= v11) { // branch-flip
        v26 = v21;
        v29 = v24;
        v27 = v22;
        v28 = v23;
        if (v12 != '\xff') goto label_1008c92f4;
      }
      else {
        v7 = (unsigned long *)((long)a0 + v11 * 0x28 + 0x10);
        *v7 = v10;
        *(char *)&v7[1] = v12;
        *(unsigned long *)((long)v7 + 9) = v25;
        *(unsigned long *)((long)v7 + 0x11) = CONCAT17(v22,v21);
        v7[3] = SUB168(*(unsigned __int128 *)v4,0);
        v7[4] = v24;
        v11 += 1;
        ((unsigned int *)a0)[2] = (int)v11;
      }
      v3 = ((unsigned int *)a0)[0x144];
      v30 = v13;
      if (0x1f < v3) {
        v31 = v16;
        v32 = v17;
        memcpy(&v5[1],&v19,7);
        v5[0] = v18;
        *(unsigned long *)&v5[8] = v20;
        v34._0_15_ = SUB1615(*(unsigned __int128 *)v5,1);
        v33 = v18;
        v6 = v14;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v6,0x109538d68,0x10953a198);
      }
      v7 = (unsigned long *)((long)a0 + v3 * 0x28UL + 0x518);
      *v7 = v14;
      *(char *)&v7[1] = v13;
      *(unsigned long *)((long)v7 + 9) = v16;
      *(unsigned long *)((long)v7 + 0x11) = CONCAT17(v18,v17);
      v7[3] = v15;
      v7[4] = v20;
      ((int *)a0)[0x144] = v3 + 1;
      a2 -= 1;
      v7 = v1;
      if (!a2)
        return;
    }
  }
  while( true ) {
    if (v7 == v9)
      return;
    v1 = &v7[0xb];
    ((unsigned long **)a1)[1] = v1;
    v13 = *(char *)&v7[1];
    if (v13 == '\x02')
      return;
    v14 = *v7;
    v16 = *(unsigned long *)((long)v7 + 9);
    v17 = (undefined7)*(unsigned long *)((long)v7 + 0x11);
    v15 = v7[3];
    v20 = v7[4];
    v19 = (undefined7)((unsigned long)v15 >> 8);
    v18 = (char)v15;
    v10 = v7[5];
    v12 = *(char *)&v7[6];
    v25 = *(unsigned long *)((long)v7 + 0x31);
    v21 = (undefined7)*(unsigned long *)((long)v7 + 0x39);
    *(unsigned __int128 *)v4 = *(char (*)[16])&v7[8];
    v24 = SUB168(*(unsigned __int128 *)v4,8);
    v23 = SUB167(*(unsigned __int128 *)v4,1);
    v22 = SUB161(*(unsigned __int128 *)v4,0);
    if ((a5 & 1) || (*(unsigned char *)&v7[10] & 1)) {
      __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapuNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertCs8hsSsqM5tuH_9delta_app(v2 + 0x28,a3);
      if (v11 <= 0x1f) goto label_1008c8f70;
label_1008c8fbc:
      v26 = v21;
      v29 = v24;
      v27 = v22;
      v28 = v23;
      if (v12 != '\xff') {
label_1008c92f4:
        v31 = v25;
        v32 = v26;
        memcpy(&v4[1],&v28,7);
        v4[0] = v27;
        *(unsigned long *)&v4[8] = v29;
        v34._0_15_ = SUB1615(*(unsigned __int128 *)v4,1);
        v33 = v27;
        v6 = v10;
        v30 = v12;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v6,0x109538ec8,0x10953a180);
        v30 = v13;
        v31 = v16;
        v32 = v17;
        memcpy(&v5[1],&v19,7);
        v5[0] = v18;
        *(unsigned long *)&v5[8] = v20;
        v34._0_15_ = SUB1615(*(unsigned __int128 *)v5,1);
        v33 = v18;
        v6 = v14;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v6,0x109538d68,0x10953a198);
      }
    }
    else {
      if (0x20 <= v11) goto label_1008c8fbc;
label_1008c8f70:
      v7 = (unsigned long *)((long)a0 + v11 * 0x28 + 0x10);
      *v7 = v10;
      *(char *)&v7[1] = v12;
      *(unsigned long *)((long)v7 + 9) = v25;
      *(unsigned long *)((long)v7 + 0x11) = CONCAT17(v22,v21);
      v7[3] = SUB168(*(unsigned __int128 *)v4,0);
      v7[4] = v24;
      v11 += 1;
      ((unsigned int *)a0)[2] = (int)v11;
    }
    v3 = ((unsigned int *)a0)[0x144];
    v30 = v13;
    if (0x1f < v3) {
      v31 = v16;
      v32 = v17;
      memcpy(&v5[1],&v19,7);
      v5[0] = v18;
      *(unsigned long *)&v5[8] = v20;
      v34._0_15_ = SUB1615(*(unsigned __int128 *)v5,1);
      v33 = v18;
      v6 = v14;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v6,0x109538d68,0x10953a198);
    }
    v7 = (unsigned long *)((long)a0 + v3 * 0x28UL + 0x518);
    *v7 = v14;
    *(char *)&v7[1] = v13;
    *(unsigned long *)((long)v7 + 9) = v16;
    *(unsigned long *)((long)v7 + 0x11) = CONCAT17(v18,v17);
    v7[3] = v15;
    v7[4] = v20;
    ((int *)a0)[0x144] = v3 + 1;
    a2 -= 1;
    v7 = v1;
    if (!a2)
      return;
  }
}

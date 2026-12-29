// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::diff::diff3_range_to_merge_range
// Address: 0x105cd01e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb4diff26diff3_range_to_merge_range(long *a0,void *a1,long a2,unsigned long a3,unsigned long a4,unsigned long a5)
{
  bool v1; // tmpzr | zr
  bool v2; // tmpzr | zr
  bool v3; // tmpzr | zr
  long v4; // d0 | stack - 0x90 | x8
  unsigned long v5; // stack - 0xd8
  unsigned long v6; // stack - 0xa8
  unsigned long v7; // stack - 0xc0
  long v8; // stack - 0x78 | stack - 0xa0 | stack - 0xb8 | stack - 0xd0 | x11 | x12 | x14 | x21 | x24
  unsigned long *v9; // x11 | x8
  unsigned long *v10; // x8
  long v11; // stack - 0x110 | stack - 0x70 | stack - 0x98 | stack - 0xb0 | stack - 0xc8 | stack - 0xf0 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25 | x28
  long v12; // stack - 0x78 | stack - 0xa0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | x11 | x12 | x14 | x20 | x21 | x22 | x24 | x26 | x28 | x9
  long v13; // stack - 0x78 | stack - 0xa0 | stack - 0xe8 | x11 | x12 | x14 | x22 | x24 | x25 | x28 | x9
  long *v14; // x19
  unsigned long v15; // x19 | x22
  long v16; // stack - 0x120 | stack - 0x80 | x20
  long v17; // stack - 0x78 | stack - 0xb8 | stack - 0xe0 | x11 | x12 | x21 | x24 | x9
  long v18; // stack - 0x70 | stack - 0x98 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25
  long v19; // stack - 0x78 | stack - 0xa0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | x11 | x12 | x14 | x20 | x21 | x22 | x24 | x28 | x9
  long v20; // stack - 0x110 | stack - 0x70 | stack - 0x98 | stack - 0xb0 | stack - 0xc8 | stack - 0xf0 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25 | x26 | x28
  long v21; // stack - 0x70 | stack - 0xb0 | stack - 0xf0 | x10 | x11 | x23 | x25 | x28
  unsigned __int128 v22; // q0
  unsigned __int128 v23; // q1
  unsigned __int128 v24; // q2
  char v25 [16]; // d0 | d3 | q3 | stack - 0x110
  char v26 [16]; // d1 | d4 | q4 | stack - 0x120
  char v27 [16]; // d2 | d5 | q5 | stack - 0x130
  long v28; // stack - 0x70 | stack - 0x98 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25 | x8 | x9
  long v29; // stack - 0x70 | stack - 0xb0 | stack - 0xf0 | x10 | x11 | x23 | x25 | x28
  long v30; // stack - 0x78 | stack - 0xa0 | stack - 0xe8 | x11 | x12 | x14 | x22 | x24 | x28 | x9
  long v31; // stack - 0x78 | stack - 0xb8 | stack - 0xe0 | x11 | x12 | x21 | x24 | x9
  long v32; // stack - 0x78 | stack - 0xd0 | x12 | x24
  long v33; // stack - 0x70 | stack - 0xc8 | x11 | x25
  long v34; // stack - 0x78 | stack - 0xb8 | x11 | x12 | x21
  long v35; // stack - 0x70 | stack - 0xb0 | x10 | x11 | x28
  long v36; // stack - 0x78 | stack - 0xa0 | x11 | x12 | x14
  long v37; // stack - 0x70 | stack - 0x98 | x10 | x11 | x23
  long v38; // q0 | stack - 0x88 | x11 | x8
  long v39; // stack - 0x80 | x20 | x8
  long v40; // stack - 0x70 | stack - 0x98 | stack - 0xb0 | stack - 0xc8 | x10 | x11 | x23 | x25 | x28
  
  v5 = 0;
  v7 = 0;
  v6 = 0;
  v4 = 0;
  v38 = 8;
  v39 = 0;
  if (a2) {
    v16 = 0;
    v1 = 0;
    v2 = 0;
    v3 = 0;
    a2 *= 0x38;
    v14 = &((long *)a1)[2];
    do {
      v12 = v14[-2];
      if (3 <= v12) { // branch-flip
        if (v12 != 3) {
          if (v12 == 4) {
            v8 = v14[-1];
            v40 = *v14;
            if ((!v2) || (v17 == v21)) {
              v7 = 1;
              v17 = v8;
              v34 = v8;
label_105cd0480:
              v21 = v40;
              v35 = v40;
label_105cd0488:
              v2 = 1;
              goto label_105cd029c;
            }
            if (v8 == v40) goto label_105cd0488;
            if (v21 == v8) goto label_105cd0480;
            v10 = &v7; // return-dupe
            __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v10[2],&v8,0,a5,0x1099380e0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v8 = v14[-1];
          v40 = *v14;
          if ((!v3) || (v13 == v18)) {
            v6 = 1;
            v13 = v8;
            v36 = v8;
label_105cd04d4:
            v18 = v40;
            v37 = v40;
label_105cd04dc:
            v3 = 1;
            goto label_105cd029c;
          }
          if (v8 == v40) goto label_105cd04dc;
          if (v18 == v8) goto label_105cd04d4;
label_105cd07c4:
          v10 = &v6;
          __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v10[2],&v8,0,a5,0x1099380e0);
        }
        v8 = v14[-1];
        v40 = *v14;
        if ((v1) && (v19 != v20)) {
          if (v8 != v40) {
            if (v20 != v8) {
              v10 = &v5; // return-dupe
              __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v10[2],&v8,0,a5,0x1099380e0);
            }
            v20 = v40; // crossjump-dupe
            v33 = v40;
          }
        }
        else {
          v5 = 1;
          v19 = v8;
          v32 = v8;
          v20 = v40;
          v33 = v40;
        }
        v8 = v14[1];
        v40 = v14[2];
        if ((v3) && (v13 != v18)) {
          if (v8 != v40) {
            if (v18 != v8) goto label_105cd07c4;
            v18 = v40; // crossjump-dupe
            v37 = v40;
          }
        }
        else {
          v6 = 1;
          v13 = v8;
          v36 = v8;
          v18 = v40;
          v37 = v40;
        }
        v3 = 1;
        v1 = 1;
      }
      else if (v12) { // branch-flip
        if (v12 != 1) { // branch-flip
          v8 = v14[-1];
          v40 = *v14;
          if ((v1) && (v19 != v20)) {
            if (v8 != v40) {
              if (v20 != v8) {
                v10 = &v5;
                __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v10[2],&v8,0,a5,0x1099380e0);
              }
              v20 = v40; // crossjump-dupe
              v33 = v40;
            }
          }
          else {
            v5 = 1;
            v19 = v8;
            v32 = v8;
            v20 = v40;
            v33 = v40;
          }
          v8 = v14[1];
          v40 = v14[2];
          if ((v2) && (v17 != v21)) {
            if (v8 != v40) {
              if (v21 != v8) {
                v10 = &v7;
                __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v10[2],&v8,0,a5,0x1099380e0);
              }
              v21 = v40; // crossjump-dupe
              v35 = v40;
            }
          }
          else {
            v7 = 1;
            v17 = v8;
            v34 = v8;
            v21 = v40;
            v35 = v40;
          }
        }
        else {
          v8 = v14[-1];
          v40 = *v14;
          if ((v1) && (v19 != v20)) {
            if (v8 != v40) {
              if (v20 != v8) {
                v10 = &v5;
                __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v10[2],&v8,0,a5,0x1099380e0);
              }
              v20 = v40; // crossjump-dupe
              v33 = v40;
            }
          }
          else {
            v5 = 1;
            v19 = v8;
            v32 = v8;
            v20 = v40;
            v33 = v40;
          }
          if ((!v2) || (v17 == v21)) {
            v21 = 0;
            v17 = 0;
            v7 = 1;
            v34 = 0;
            v35 = 0;
          }
          if ((!v3) || (v13 == v18)) {
            v18 = 0;
            v13 = 0;
            v6 = 1;
            v3 = 1;
            v2 = 1;
            v1 = 1;
            v36 = 0;
            v37 = 0;
            goto label_105cd029c;
          }
          v3 = 1;
        }
        v2 = 1;
        v1 = 1;
      }
      else {
        v5 = 0;
        v7 = 0;
        v6 = 0;
        if (v1) {
          v12 = v19;
          v11 = v20;
          if (v2) {
            v28 = v18;
            v30 = v13;
            if (!v3) {
              v30 = 0;
              v28 = 0;
            }
            v15 = 1;
            v29 = v21;
            v31 = v17;
            goto label_105cd05a0;
          }
          if (v3) {
            v31 = 0;
            v29 = 0;
label_105cd056c:
            v15 = 1;
            v28 = v18;
            v30 = v13;
            goto label_105cd05a0;
          }
        }
        else {
          if (v2) {
            if (v3) {
              v12 = 0;
              v11 = 0;
              v29 = v21;
              v31 = v17;
              goto label_105cd056c;
            }
            v15 = 2;
            v12 = v17;
            v11 = v21;
          }
          else {
            if (!v3) goto label_105cd0650;
            v15 = 3;
            v12 = v13;
            v11 = v18;
          }
label_105cd05a0:
          if (v16 == v4)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v4);
          v9 = (unsigned long *)(v38 + v16 * 0x38);
          *v9 = v15;
          v9[1] = v12;
          v9[2] = v11;
          v9[3] = v31;
          v9[4] = v29;
          v9[5] = v30;
          v9[6] = v28;
          v16 += 1;
          v39 = v16;
        }
label_105cd0650:
        *(unsigned __int128 *)v25 = *(char (*)[16])&v14[3];
        *(unsigned __int128 *)v26 = *(char (*)[16])&v14[1];
        *(unsigned __int128 *)v27 = *(char (*)[16])&v14[-1];
        if (v16 == v4)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v4);
        v3 = 0;
        v2 = 0;
        v1 = 0;
        v22 = NEON_ext(*(unsigned __int128 *)v25,*(unsigned __int128 *)v25,8,1);
        v23 = NEON_ext(*(unsigned __int128 *)v26,*(unsigned __int128 *)v26,8,1);
        v24 = NEON_ext(*(unsigned __int128 *)v27,*(unsigned __int128 *)v27,8,1);
        v9 = (unsigned long *)(v38 + v16 * 0x38);
        *v9 = 0;
        *(unsigned long *)&v27[8] = SUB168(v24,0);
        *(char (*)[16])&v9[1] = *(unsigned __int128 *)v27;
        *(unsigned long *)&v26[8] = SUB168(v23,0);
        *(char (*)[16])&v9[3] = *(unsigned __int128 *)v26;
        *(unsigned long *)&v25[8] = SUB168(v22,0);
        *(char (*)[16])&v9[5] = *(unsigned __int128 *)v25;
        v16 += 1;
        v39 = v16;
      }
label_105cd029c:
      v14 = &v14[7];
      a2 -= 0x38;
    } while (a2);
    v5 = 0;
    v7 = 0;
    v6 = 0;
    if (v1) {
      if (v2) {
        if (!v3) {
          v18 = 0;
          v13 = 0;
        }
        v15 = 1;
      }
      else {
        if (!v3) goto label_105cd078c;
        v21 = 0;
        v17 = 0;
        v15 = 1;
      }
    }
    else if (v2) {
      if (v3) {
        v15 = 1;
        v20 = 0;
        v19 = 0;
      }
      else {
        v15 = 2;
        v20 = v21;
        v19 = v17;
      }
    }
    else {
      if (!v3) goto label_105cd078c;
      v15 = 3;
      v20 = v18;
      v19 = v13;
    }
    if (v16 == v4)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v4);
    v9 = (unsigned long *)(v38 + v16 * 0x38);
    *v9 = v15;
    v9[1] = v19;
    v9[2] = v20;
    v9[3] = v17;
    v9[4] = v21;
    v9[5] = v13;
    v9[6] = v18;
    v39 = v16 + 1;
  }
label_105cd078c:
  *a0 = v4;
  a0[1] = v38;
  a0[2] = v39;
  return;
}

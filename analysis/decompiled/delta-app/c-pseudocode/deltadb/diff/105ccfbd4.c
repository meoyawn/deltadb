// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::diff::merge_solutions
// Address: 0x105ccfbd4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb4diff15merge_solutions(unsigned long *a0,unsigned long *a1,long a2,unsigned long *a3,unsigned long a4)
{
  unsigned long *v1; // x8
  long v2; // tmp
  long v3; // tmp
  long v4; // tmp
  unsigned long v5; // stack - 0xc8 | x10 | x19 | x7
  unsigned long v6 [2]; // stack - 0x70 | stack - 0xe8 | x11 | x12 | x13 | x14 | x19 | x22
  unsigned long v7; // d0 | stack - 0xa0 | x11 | x12 | x16 | x8
  unsigned long v8; // stack - 0x70 | stack - 0xc0 | stack - 0xc8 | stack - 0xe8 | x10 | x11 | x12 | x13 | x14 | x19 | x22 | x9
  unsigned long v9; // stack - 0x70 | stack - 0xa0 | stack - 0xc0 | stack - 0xe8 | x11 | x12 | x13 | x14 | x16 | x19 | x22 | x9
  unsigned long v10; // stack - 0x90 | x23 | x4
  long v11; // stack - 0x128 | stack - 0xc8 | x7 | x9
  unsigned long v12; // stack - 0x70 | stack - 0xc0 | stack - 0xc8 | stack - 0xe8 | stack - 0xf8 | x10 | x11 | x12 | x13 | x14 | x19 | x22 | x8 | x9
  unsigned long v13; // stack - 0x118 | stack - 0x70 | stack - 0xa0 | stack - 0xc0 | stack - 0xe8 | x10 | x11 | x12 | x13 | x14 | x16 | x19 | x22 | x9
  unsigned long v14; // stack - 0x120 | stack - 0x78 | stack - 0x80 | stack - 0xb0 | stack - 0xd8 | x10 | x11 | x14 | x20 | x21 | x23 | x28 | x3 | x9
  unsigned long v15; // stack - 0x70 | stack - 0x78 | stack - 0xa0 | stack - 0xc0 | stack - 0xe0 | stack - 0xe8 | x10 | x11 | x12 | x13 | x14 | x16 | x19 | x21 | x22 | x24 | x9
  unsigned long *v16; // x25 | x27 | x9
  unsigned long v17; // stack - 0x120 | stack - 0x78 | stack - 0x80 | stack - 0xb0 | stack - 0xd8 | x10 | x11 | x14 | x20 | x21 | x23 | x28 | x3 | x9
  unsigned long *v18; // x1 | x11 | x2 | x20 | x27 | x9
  unsigned long v19; // stack - 0x130 | stack - 0x70 | stack - 0x80 | stack - 0xd8 | x10 | x11 | x14 | x20 | x21 | x23
  unsigned long v20; // stack - 0x118 | stack - 0x70 | stack - 0xa0 | stack - 0xc0 | stack - 0xc8 | stack - 0xe8 | stack - 0xf8 | x10 | x11 | x12 | x13 | x14 | x16 | x19 | x22 | x9
  unsigned long v21; // stack - 0x70 | stack - 0x78 | stack - 0xe0 | x12 | x13 | x14 | x16 | x24 | x9
  unsigned long v22; // stack - 0x130 | stack - 0x70 | stack - 0x80 | stack - 0xd8 | x10 | x11 | x14 | x20 | x21 | x23
  unsigned long v23; // stack - 0x78 | stack - 0xa0 | stack - 0xe0 | x11 | x12 | x13 | x16 | x22 | x9
  unsigned long v24; // x19
  unsigned long v25; // stack - 0x108 | stack - 0xb0 | stack - 0xd8 | x11 | x20 | x23
  unsigned long v26; // stack - 0x110 | stack - 0x120 | stack - 0x130 | stack - 0x70 | stack - 0x78 | stack - 0x80 | stack - 0xb0 | stack - 0xd8 | x10 | x11 | x14 | x20 | x21 | x23 | x28 | x3 | x9
  unsigned long v27; // stack - 0x138 | x24
  unsigned long *v28; // stack - 0x148 | x0 | x25 | x9
  long v29; // stack - 0xf0 | x26
  unsigned long v30; // stack - 0xb0 | x23 | x28
  unsigned long v31; // stack - 0x78 | stack - 0xa0 | stack - 0xe0 | x11 | x12 | x13 | x16 | x9
  unsigned long v32; // stack - 0x70 | stack - 0x80 | stack - 0xd8 | x10 | x11 | x14 | x20 | x23
  unsigned long v33; // stack - 0x70 | stack - 0x78 | stack - 0xb8 | stack - 0xe0 | x12 | x13 | x14 | x16 | x9
  unsigned long v34; // stack - 0x78 | stack - 0x80 | stack - 0xb0 | stack - 0xd8 | x10 | x14 | x20 | x23 | x28 | x9
  unsigned long v35; // q0 | stack - 0x98 | x8
  unsigned long v36; // stack - 0x90 | x4 | x8
  unsigned long v37; // stack - 0x80 | stack - 0xd8 | x10 | x14 | x23
  unsigned long v38; // stack - 0x78 | stack - 0xe0 | x12 | x13 | x16 | x9
  
  if (a2) { // branch-flip
    v28 = &a1[5];
    v29 = *a1;
    if (v29) { // branch-flip
      v13 = a1[1];
      v11 = a1[2];
      v2 = -0x90;
      v18 = &v5;
    }
    else {
      v5 = a1[1];
      v7 = a1[2];
      v13 = a1[3];
      v11 = a1[4];
      v2 = -0x68;
      v18 = v6;
    }
    v12 = v5;
    *v18 = v13;
    *(unsigned long *)&(&Stackfffffffffffffff0)[v2] = v11;
    v8 = v5;
    v31 = v7;
    v32 = v6[0];
    v22 = v6[0];
    v23 = v7;
    if (a4) goto label_105ccfc6c;
    v11 = 0xffffffffffffffff;
    v5 = 0xffffffffffffffff;
    v18 = a3;
  }
  else {
    v29 = 0xffffffffffffffff;
    if (!a4) {
      v7 = 0;
      v35 = 8;
      v36 = 0;
      goto label_105cd010c;
    }
    v5 = v24;
    v28 = a1;
label_105ccfc6c:
    v11 = *a3;
    if ((v11 != 2) && (v11 != 1)) {
      v7 = a3[1];
      v6[0] = a3[2];
      v13 = a3[3];
      v12 = a3[4];
      v2 = -0x70;
      v3 = -0x68;
    }
    else {
      v13 = a3[1];
      v12 = a3[2];
      v2 = -0x60;
      v3 = -0x90;
    }
    *(unsigned long *)&(&Stackfffffffffffffff0)[v3] = v13;
    *(unsigned long *)&(&Stackfffffffffffffff0)[v2] = v12;
    v9 = v7;
    v33 = v6[0];
    v34 = v38;
    v13 = v7;
    v21 = v6[0];
    v12 = v5;
    v18 = &a3[5];
    v5 = v11;
  }
  v10 = 0;
  v2 = a4 * 5;
  v7 = 0;
  v35 = 8;
  v36 = 0;
  v14 = v38;
  do {
    v19 = v22;
    v20 = v13;
    v17 = v14;
    if (v29 != 0xffffffffffffffff) { // branch-flip
      if (v29 != 2) { // branch-flip
        if (1 <= v11) { // branch-flip
          if (v11 != 1) goto label_105ccfdc0;
          if (v29 & 1) { // branch-flip
            if (v12 != v13) goto label_105cd01a0;
            v15 = v21 - v13;
            if (v23 - v13 <= v21 - v13)
              v15 = v23 - v13;
            v15 += v13;
            v11 = 1;
            v29 = 1;
            v27 = 1;
            v12 = v15;
            v13 = v15;
            v8 = v15;
            v9 = v15;
          }
          else {
            if (v12 != v13) goto label_105cd017c;
            v29 = 0;
            v19 = v21 - v13;
            if (v23 - v13 <= v21 - v13)
              v19 = v23 - v13;
            v15 = v19 + v13;
            v19 += v22;
            v11 = 1;
            v27 = 2;
            v12 = v15;
            v25 = v19;
            v26 = v22;
            v13 = v15;
            v8 = v15;
            v32 = v19;
            v9 = v15;
          }
        }
        else {
          if (v11) goto label_105cd0140;
          if (v29 & 1) { // branch-flip
            if (v12 != v13) {
              __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v8,&v9,0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v11 = 0;
            v17 = v21 - v13;
            if (v23 - v13 <= v21 - v13)
              v17 = v23 - v13;
            v15 = v17 + v13;
            v17 += v14;
            v29 = 1;
            v27 = 3;
            v12 = v15;
            v25 = v17;
            v26 = v14;
            v13 = v15;
            v8 = v15;
            v9 = v15;
            v34 = v17;
          }
          else {
            if (v12 != v13) goto label_105cd0158;
            v11 = 0;
            v29 = 0;
            v27 = 0;
            v17 = v21 - v13;
            if (v23 - v13 <= v21 - v13)
              v17 = v23 - v13;
            v15 = v17 + v13;
            v19 = v17 + v22;
            v17 += v14;
            a4 = v14;
            v12 = v15;
            v25 = v19;
            v26 = v22;
            v13 = v15;
            v30 = v17;
            v8 = v15;
            v32 = v19;
            v9 = v15;
            v34 = v17;
          }
        }
      }
      else {
        v29 = 0xffffffffffffffff;
        v27 = 4;
        v15 = v23;
        v20 = v12;
      }
    }
    else {
      if (v11 != 2) {
label_105cd0140:
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: Equal/Delete should match up/created leaf should have a file versioncreated leaf should have a logical pathguarded above",0x8d,0x1099380c8);
label_105cd0158:
        __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v8,&v9,0);
label_105cd017c:
        __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v8,&v9,0);
label_105cd01a0:
        __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v8,&v9,0);
        __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&v8,&v9,0);
      }
label_105ccfdc0:
      v11 = 0xffffffffffffffff;
      v5 = 0xffffffffffffffff;
      v27 = 5;
      v15 = v21;
    }
    if (v10 == v7)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v7);
    v1 = (unsigned long *)(v35 + v10 * 0x38);
    *v1 = v27;
    v1[1] = v20;
    v1[2] = v15;
    v1[3] = v26;
    v1[4] = v25;
    v1[5] = a4;
    v1[6] = v30;
    v10 += 1;
    v14 = v17; // branch-flip
    if (1 <= v29) {
      if (v29 != 1) { // branch-flip
        if (v12 == v23) goto label_105ccfec4;
        v29 = 2;
      }
      else if (v12 != v23) // branch-flip
        v29 = 1;
      else {
label_105ccfec4:
        if (v28 != &a1[a2 * 5]) { // branch-flip
          v16 = &v28[5];
          v29 = *v28;
          if ((v29 != 2) && (v29 != 1)) {
            v6[0] = v28[1];
            v38 = v28[2];
            v12 = v28[3];
            v17 = v28[4];
            v3 = -0x78;
            v4 = -0x70;
          }
          else {
            v12 = v28[1];
            v17 = v28[2];
            v3 = -0x68;
            v4 = -0x60;
          }
          *(unsigned long *)&(&Stackfffffffffffffff0)[v4] = v12;
          *(unsigned long *)&(&Stackfffffffffffffff0)[v3] = v17;
          v19 = v37;
          v23 = v38;
          v12 = v6[0];
          v28 = v16;
          v8 = v6[0];
          v31 = v38;
          v32 = v37;
        }
        else {
          v29 = 0xffffffffffffffff;
          v28 = &a1[a2 * 5];
        }
      }
      if (1 <= v11) goto label_105ccff74;
label_105ccff4c:
      if ((v11 == 0xffffffffffffffff) || (v13 == v21)) goto label_105ccff94;
      v11 = 0;
    }
    else {
      if ((v29 == 0xffffffffffffffff) || (v12 == v23)) goto label_105ccfec4;
      v29 = 0;
      if (v11 <= 0) goto label_105ccff4c;
label_105ccff74:
      if (v11 != 1) { // branch-flip
        if (v13 != v21) // branch-flip
          v11 = 2;
        else {
label_105ccff94:
          if (v18 != &a3[v2]) { // branch-flip
            v16 = &v18[5];
            v11 = *v18;
            if ((v11 != 2) && (v11 != 1)) {
              v6[0] = v18[1];
              v38 = v18[2];
              v13 = v18[3];
              v14 = v18[4];
              v3 = -0x78;
              v4 = -0x70;
            }
            else {
              v13 = v18[1];
              v14 = v18[2];
              v3 = -0x68;
              v4 = -0x60;
            }
            *(unsigned long *)&(&Stackfffffffffffffff0)[v4] = v13;
            *(unsigned long *)&(&Stackfffffffffffffff0)[v3] = v14;
            v33 = v38;
            v9 = v6[0];
            v34 = v37;
            v21 = v38;
            v13 = v6[0];
            v14 = v37;
            v18 = v16;
            v5 = v11;
          }
          else {
            v11 = 0xffffffffffffffff;
            v5 = 0xffffffffffffffff;
            v18 = &a3[v2];
          }
        }
      }
      else {
        if (v13 == v21) goto label_105ccff94;
        v11 = 1;
      }
    }
    v22 = v19;
    v36 = v10;
  } while ((v11 & v29) != 0xffffffffffffffff);
label_105cd010c:
  *a0 = v7;
  a0[1] = v35;
  a0[2] = v36;
  return;
}

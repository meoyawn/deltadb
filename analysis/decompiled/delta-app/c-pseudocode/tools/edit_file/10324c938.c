// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::edit_file::apply_planned_replacement
// Address: 0x10324c938; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools9edit_file25apply_planned_replacement(unsigned long a0,char (*a1)[16],unsigned long a2,unsigned long a3,char (*a4)[16],unsigned long a5,unsigned long a6) // return-dupe
{
  unsigned long v1; // stack - 0xb0 | stack - 0xb8 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x11 | x16 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x27 | x28 | x5 | x7 | x8 | x9
  unsigned long *v2; // x8
  char (*v3)[16]; // stack - 0x108 | stack - 0x130 | stack - 0xe0 | x1 | x19 | x22 | x24 | x25 | x26 | x27 | x28 | x3 | x9
  unsigned long v4; // stack - 0x108 | stack - 0xc0 | x20 | x21 | x22 | x23 | x27 | x28 | x3 | x8 | x9
  unsigned long *v5; // stack - 0x138 | x0
  long v6; // x8
  bool v7; // tmpzr | zr
  char v8 [16]; // q0 | stack - 0x80 | stack - 0xa0 | x1:x0 | x8 | x9
  long v9; // stack - 0x70 | stack - 0x90 | x19 | x20 | x22 | x26 | x8 | x9
  long v10; // stack - 0x80 | x8 | x9
  unsigned long *v11; // stack - 0x100 | stack - 0x138 | stack - 0xd8 | x0 | x12 | x22 | x28
  char (*v12)[16]; // stack - 0x108 | stack - 0x130 | x1 | x19 | x22 | x24 | x25 | x26 | x27 | x28
  char (*v13)[16]; // stack - 0x120 | stack - 0xe0 | x19 | x20 | x22 | x24 | x25 | x3 | x4
  unsigned long v14; // stack - 0x108 | stack - 0x110 | stack - 0x118 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xe0 | stack - 0xf0 | x17 | x19 | x2 | x20 | x21 | x22 | x23 | x24 | x26 | x27 | x28 | x3 | x5 | x6 | x8 | x9
  unsigned long v15; // stack - 0xe8 | stack - 0xf8 | x11 | x16 | x19 | x21 | x22 | x25 | x26
  unsigned long v16; // x16
  unsigned long v17; // x17 | x23 | x24 | x5
  unsigned long v18; // x17
  unsigned long v19; // stack - 0xb0 | stack - 0xd0 | stack - 0xe8 | stack - 0xf8 | x11 | x16 | x19 | x20 | x21 | x22 | x24 | x25 | x26 | x8 | x9
  unsigned long v20; // stack - 0x108 | stack - 0xc0 | x20 | x21 | x22 | x23 | x27 | x28 | x3 | x8
  unsigned long v21; // stack - 0xb0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x11 | x16 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x5 | x7 | x8 | x9
  char (*v22)[16]; // stack - 0x108 | stack - 0x120 | stack - 0x130 | stack - 0xe0 | stack - 0xe8 | x1 | x19 | x20 | x22 | x24 | x25 | x26 | x27 | x28 | x3 | x4 | x9
  char (*v23)[16]; // stack - 0x108 | stack - 0x130 | x1 | x19 | x22 | x24 | x25 | x26 | x27 | x28 | x9
  unsigned char v24; // tmpzr | w27 | zr
  unsigned long v25; // stack - 0xb0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x11 | x16 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x28 | x5 | x7 | x8 | x9
  unsigned long v26; // stack - 0xc8 | x6
  unsigned long v27; // stack - 0xb8 | stack - 0xf0 | x2 | x5 | x9
  unsigned long v28; // stack - 0xb0 | stack - 0xe8 | stack - 0xf8 | x11 | x16 | x19 | x20 | x21 | x22 | x25 | x26 | x8 | x9
  unsigned long v29; // stack - 0x108 | stack - 0xa8 | stack - 0xc0 | x20 | x21 | x22 | x23 | x27 | x28 | x3 | x6 | x8 | x9
  unsigned long *v30; // stack - 0x78 | x8 | x9
  long v31; // stack - 0x70 | stack - 0x90 | x19 | x20 | x22 | x26 | x8 | x9
  
  v19 = 0;
  if (a2 <= a3)
    v19 = a3 - a2;
  v12 = a1;
  v13 = a4;
  v14 = a5;
  if (v19 == a5) {
    *(unsigned __int128 *)v8 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10matches_atCsjRfj4QlNGuc_5tools(a0,a2,a4,a5);
    v12 = SUB168(*(unsigned __int128 *)v8,8);
    v15 = v16;
    v17 = v18;
    if (SUB168(*(unsigned __int128 *)v8,0) & 1)
      return;
  }
  v7 = 0;
  v5 = *(unsigned long **)&(*a1)[8];
  v6 = *(long *)a1[1];
  v10 = 0;
  v30 = (unsigned long *)0x8;
  v31 = 0;
  v25 = 2;
  v24 = 2;
  v11 = v5;
  v19 = 0;
  v23 = NULL;
  while( true ) {
    v9 = v31;
    if (v25 == 2) {
      if (v11 != &v5[v6 * 4]) { // branch-flip
        v13 = (char (*)[16])*v11;
        v12 = (char (*)[16])v11[1];
        v26 = v11[2];
        v17 = v11[3];
        v11 = &v11[4];
        v25 = 1;
        v22 = v13;
        a6 = v26;
      }
      else {
        v25 = 0;
        v22 = v13;
        a6 = v26;
        v11 = &v5[v6 * 4];
      }
    }
    if (v24 == 2) {
      v1 = a2;
      v4 = a3;
      v29 = a3;
      v21 = a2;
      if (v7) {
        v1 = v27;
        v4 = v20;
        v29 = v20;
        v21 = v27;
      }
      v24 = !v7;
      v14 = a2;
      v7 = 1;
      v27 = v1;
      v20 = v4;
      v28 = v15;
      if ((bool)v24) {
        v15 = a5 + a2;
        v28 = a5 + a2;
      }
    }
    if (v25 & 1) { // branch-flip
      if (!(v24 & v14 <= v17)) {
        v1 = (long)v22 + (v19 - (long)v23);
        v19 = v1 + (v17 - a6);
        v23 = v12;
        if ((!(v17 - a6)) && (v25 = 2, v22 == v12)) continue;
        if (v31) { // branch-flip
          if (v22 <= (char (*)[16])v30[v31 * 4 + -3]) { // branch-flip
            v30[v31 * 4 + -3] = (unsigned long)v12;
            v30[v31 * 4 + -1] = v19;
          }
          else {
            if (v31 == v10)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
            v2 = &v30[v9 * 4];
            *v2 = (unsigned long)v22;
            v2[1] = (unsigned long)v12;
            v2[2] = v1;
            v2[3] = v19;
            v31 = v9 + 1;
          }
        }
        else {
          if (!v10)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
          *v30 = (unsigned long)v22;
          v30[1] = (unsigned long)v12;
          v30[2] = v1;
          v30[3] = v19;
          v31 = 1;
        }
        v25 = 2;
        continue;
      }
      if (a6 <= v29) {
        if (v14 <= a6) { // branch-flip
          v25 = v21 + (a6 - v14);
          v1 = v28;
          if (v25 <= v28)
            v1 = v25;
          v19 = (v21 - v19) + (long)v23;
          v3 = (char (*)[16])(v19 + (a6 - v14));
          v25 = v1;
          if ((a6 - v14) || (v21 != v1)) {
            if (v31) { // branch-flip
              if (v19 <= v30[v31 * 4 + -3]) { // branch-flip
                v30[v31 * 4 + -3] = (unsigned long)v3;
                v30[v31 * 4 + -1] = v1;
              }
              else {
                if (v31 == v10)
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
                v2 = &v30[v9 * 4];
                *v2 = v19;
                v2[1] = (unsigned long)v3;
                v2[2] = v21;
                v2[3] = v1;
                v9 += 1;
              }
            }
            else {
              if (!v10)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
              *v30 = v19;
              v30[1] = (unsigned long)v3;
              v30[2] = v21;
              v30[3] = v1;
              v31 = 1;
              v9 = v31;
            }
          }
        }
        else {
          v19 = (long)v22 + (v19 - (long)v23);
          v23 = (char (*)[16])((long)v22 + (v14 - a6));
          v3 = v12;
          if (v23 <= v12)
            v3 = v23;
          v1 = v19 + (v14 - a6);
          v25 = v21; // branch-flip
          a6 = v14;
          if (v31) {
            if (v22 <= (char (*)[16])v30[v31 * 4 + -3]) { // branch-flip
              v30[v31 * 4 + -3] = (unsigned long)v3;
              v30[v31 * 4 + -1] = v1;
              v22 = v3;
            }
            else {
              if (v31 == v10)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
              v2 = &v30[v9 * 4];
              *v2 = (unsigned long)v22;
              v2[1] = (unsigned long)v3;
              v2[2] = v19;
              v2[3] = v1;
              v9 += 1;
              v22 = v3;
            }
          }
          else {
            if (!v10)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
            *v30 = (unsigned long)v22;
            v30[1] = (unsigned long)v3;
            v30[2] = v19;
            v30[3] = v1;
            v31 = 1;
            v9 = v31;
            v22 = v3;
          }
        }
        v21 = v25;
        v19 = (long)v12 - (long)v22;
        v31 = v9;
        if (v17 <= v29) {
          v23 = (char (*)[16])&(*v3)[v19];
          v4 = v28 - v21;
          if (v17 - a6 <= v28 - v21)
            v4 = v17 - a6;
          v21 = v4 + v1;
          v14 = v17;
          if (v12 == v22) {
            v24 = 1;
            v25 = 2;
            v19 = v4 + v1;
            if (!v4) continue;
          }
          if (v9) { // branch-flip
            if (v3 <= (char (*)[16])v30[v9 * 4 + -3]) { // branch-flip
              v30[v9 * 4 + -3] = (unsigned long)v23;
              v30[v9 * 4 + -1] = v21;
            }
            else {
              if (v9 == v10)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
              v2 = &v30[v9 * 4];
              *v2 = (unsigned long)v3;
              v2[1] = (unsigned long)v23;
              v2[2] = v1;
              v2[3] = v21;
              v31 = v9 + 1;
            }
          }
          else {
            if (!v10)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
            *v30 = (unsigned long)v3;
            v30[1] = (unsigned long)v23;
            v30[2] = v1;
            v30[3] = v21;
            v31 = 1;
          }
          v24 = 1;
          v25 = 2;
          v19 = v21;
          continue;
        }
        v25 = v29 - a6;
        if (v19 <= v29 - a6)
          v25 = v19;
        v22 = (char (*)[16])&(*v3)[v25];
        v19 = (v28 - v21) + v1;
        v14 = a6;
        a6 = v29;
        v23 = v22;
        if (!v25) {
          v24 = 2;
          v25 = 1;
          if (v28 == v21) continue;
        }
        if (v9) { // branch-flip
          if (v3 <= (char (*)[16])v30[v9 * 4 + -3]) { // branch-flip
            v30[v9 * 4 + -3] = (unsigned long)v22;
            v30[v9 * 4 + -1] = v19;
          }
          else {
            if (v9 == v10)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
            v2 = &v30[v9 * 4];
            *v2 = (unsigned long)v3;
            v2[1] = (unsigned long)v22;
            v2[2] = v1;
            v2[3] = v19;
            v31 = v9 + 1;
          }
        }
        else {
          if (!v10)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
          *v30 = (unsigned long)v3;
          v30[1] = (unsigned long)v22;
          v30[2] = v1;
          v30[3] = v19;
          v31 = 1;
        }
        v24 = 2;
        v25 = 1;
        continue;
      }
    }
    else if (!(v24 & 1)) {
      *(unsigned long *)&v8[8] = (unsigned long)v30;
      *(unsigned long *)v8 = v10;
      if (*(long *)*a1)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,*(long *)*a1 << 5,8);
      *a1 = *(unsigned __int128 *)v8;
      *(long *)a1[1] = v9;
      __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCsjRfj4QlNGuc_5tools(a0,a2,a3,a4,a5);
      return;
    }
    v1 = (v21 - v19) + (long)v23;
    v23 = (char (*)[16])(v1 + (v29 - v14));
    v19 = v28;
    if ((!(v29 - v14)) && (v24 = 2, v21 == v28)) continue;
    if (v31) {
      if (v30[v31 * 4 + -3] < v1) {
        if (v31 == v10)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
        v2 = &v30[v9 * 4];
        *v2 = v1;
        v2[1] = (unsigned long)v23;
        v2[2] = v21;
        v2[3] = v28;
        v24 = 2;
        v31 = v9 + 1;
        continue;
      }
      v30[v31 * 4 + -3] = (unsigned long)v23;
      v30[v31 * 4 + -1] = v28;
      v24 = 2;
      continue;
    }
    if (!v10)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v10);
    *v30 = v1;
    v30[1] = (unsigned long)v23;
    v30[2] = v21;
    v30[3] = v28;
    v31 = 1;
    v24 = 2;
  }
}

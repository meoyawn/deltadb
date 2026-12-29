// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::patch::Patch<usize>>::compose::<alloc::vec::Vec<deltadb::patch::Edit<usize>>>
// Address: 0x104ccfda4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs1_NtCs3D23YHuNlAj_7deltadb5patchINtB6_5PatchjE7composeINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_4EditjEEECscs23McpvJh7_8language(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut i64) // return-dupe
{
  let mut v1: *mut u64; // stack - 0xb8 | x11 | x13
  let mut v2: *mut u64; // x8
  let mut v3: u64; // stack - 0xc8 | x19 | x22 | x23 | x26 | x28 | x8
  let mut v4: u64; // stack - 0x90 | x10 | x15 | x21 | x27 | x8 | x9
  let mut v5: u64; // stack - 0x98 | stack - 0xc8 | x19 | x23 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v6: u64; // stack - 0xe0 | x8
  let mut v7: *mut u64; // stack - 0x88 | stack - 0xe8 | x9
  let mut v8: [u8; 16]; // q0 | stack - 0x78 | x8 | x9
  let mut v9: i64; // stack - 0x68 | x20 | x21 | x8 | x9
  let mut v10: i64; // stack - 0x78 | x8 | x9
  let mut v11: i64; // x8
  let mut v12: *mut u64; // stack - 0xb8 | stack - 0xd0 | x11 | x13 | x20 | x21 | x23 | x24 | x28
  let mut v13: u64; // x14 | x16 | x21 | x22 | x23 | x24 | x25 | x28
  let mut v14: u64; // stack - 0x90 | stack - 0xa0 | x10 | x15 | x19 | x21 | x24 | x25 | x27 | x8 | x9
  let mut v15: u64; // stack - 0x80 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | x14 | x16 | x17 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v16: u64; // stack - 0xc8 | x19 | x26 | x28
  let mut v17: u8; // w20
  let mut v18: u64; // stack - 0x90 | x10 | x15 | x20 | x21 | x24 | x25 | x8 | x9
  let mut v19: u64; // stack - 0x80 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | x14 | x16 | x17 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v20: u64; // stack - 0x80 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | x14 | x16 | x17 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v21: u64; // stack - 0x98 | stack - 0xc8 | x19 | x23 | x25 | x26 | x27 | x28 | x8
  let mut v22: u64; // stack - 0xc8 | x19 | x20 | x25 | x26 | x28
  let mut v23: u64; // stack - 0xb0 | x22
  let mut v24: u64; // stack - 0xa8 | x16
  let mut v25: u64; // stack - 0xa0 | x15
  let mut v26: u64; // stack - 0x98 | x25
  let mut v27: u64; // stack - 0x90 | x10 | x21 | x8 | x9
  let mut v28: *mut u64; // stack - 0x88 | stack - 0xc0 | stack - 0xe8 | x12 | x8 | x9
  let mut v29: u64; // stack - 0x80 | x22 | x8 | x9
  let mut v30: *mut u64; // stack - 0x70 | x8 | x9
  let mut v31: i64; // stack - 0x68 | x20 | x21 | x8 | x9
  
  v12 = *((a1 as i64 + 8) as *mut *mut u64);
  v1 = &mut v12[*((a1 as i64 + 0x10) as *mut i64) * 4];
  v6 = *a2;
  v7 = a2[1] as *mut u64;
  v11 = a2[2];
  v10 = 0;
  v30 = 0x8 as *mut u64;
  v31 = 0;
  v17 = 2;
  v20 = 2;
  v18 = 0;
  v22 = 0;
  v28 = v7;
  loop {
    v9 = v31;
    if v20 != 2 { // branch-flip
// label_104ccfe80:
      if v17 != 2 {
        /* kuna: unstructured goto to label_104ccfec8 */ panic!("kuna: unstructured goto to label_104ccfec8");
      }
// label_104ccfe84:
      if v28 == &mut v7[v11 * 4] {
        v17 = 0;
        v28 = &mut v7[v11 * 4];
        v19 = v23;
        v21 = v26;
        /* kuna: unstructured goto to label_104ccfec8 */ panic!("kuna: unstructured goto to label_104ccfec8");
      }
      v19 = *v28;
      v13 = v28[1];
      v21 = v28[2];
      v16 = v28[3];
      v28 = &mut v28[4];
      v17 = 1;
      v23 = v19;
      v26 = v21;
      if v20 & 1 != 0 {
        /* kuna: unstructured goto to label_104ccfecc */ panic!("kuna: unstructured goto to label_104ccfecc");
      }
// label_104ccfe38:
      if v17 & 1 == 0 {
        v8._8_8_ = v30 as u64;
        v8._0_8_ = v10;
        *a0 = v8._0_16_;
        *(a0[1] as *mut i64) = v31;
        if v6 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6 << 5,8);
          return;
        }
        return;
      }
    }
    else {
      if v12 == v1 {
        v20 = 0;
        v12 = v1;
        v15 = v24;
        v14 = v25;
        /* kuna: unstructured goto to label_104ccfe80 */ panic!("kuna: unstructured goto to label_104ccfe80");
      }
      v14 = *v12;
      v27 = v12[1];
      v15 = v12[2];
      v29 = v12[3];
      v12 = &mut v12[4];
      v20 = 1;
      v24 = v15;
      v25 = v14;
      if v17 == 2 {
        /* kuna: unstructured goto to label_104ccfe84 */ panic!("kuna: unstructured goto to label_104ccfe84");
      }
// label_104ccfec8:
      if v20 & 1 == 0 {
        /* kuna: unstructured goto to label_104ccfe38 */ panic!("kuna: unstructured goto to label_104ccfe38");
      }
// label_104ccfecc:
      if v17 & (v19 <= v29) == 0 {
        v3 = (v14 - v18) + v22;
        v22 = v3 + (v29 - v15);
        v18 = v27;
        if (v29 - v15 == 0 && (v20 = 2, v14 == v27)) {
          continue;
        }
        if v31 != 0 {
          if v14 > v30[v31 * 4 + -3] {
            if v31 == v10 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            v2 = &mut v30[v9 * 4];
            *v2 = v14;
            v2[1] = v27;
            v2[2] = v3;
            v2[3] = v22;
            v31 = v9 + 1;
            v20 = 2;
            continue;
          }
          v30[v31 * 4 + -3] = v27;
          v30[v31 * 4 + -1] = v22;
          v20 = 2;
          continue;
        }
        if v10 == 0 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
        }
        *v30 = v14;
        v30[1] = v27;
        v30[2] = v3;
        v30[3] = v22;
        v31 = 1;
        v20 = 2;
        continue;
      }
      if v15 <= v13 {
        if v19 <= v15 { // branch-flip
          v20 = v21 + (v15 - v19);
          v3 = v16;
          if v20 <= v16 {
            v3 = v20;
          }
          v18 = (v21 - v22) + v18;
          v4 = v18 + (v15 - v19);
          v5 = v3;
          v20 = v15;
          if (v15 - v19 != 0 || (v21 != v3)) {
            if v31 != 0 { // branch-flip
              if v18 <= v30[v31 * 4 + -3] { // branch-flip
                v30[v31 * 4 + -3] = v4;
                v30[v31 * 4 + -1] = v3;
              }
              else {
                if v31 == v10 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
                }
                v2 = &mut v30[v9 * 4];
                *v2 = v18;
                v2[1] = v4;
                v2[2] = v21;
                v2[3] = v3;
                v9 += 1;
              }
            }
            else {
              if v10 == 0 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
              }
              *v30 = v18;
              v30[1] = v4;
              v30[2] = v21;
              v30[3] = v3;
              v31 = 1;
              v9 = v31;
            }
          }
        }
        else {
          v22 = (v14 - v18) + v22;
          v18 = v14 + (v19 - v15);
          v4 = v27;
          if v18 <= v27 {
            v4 = v18;
          }
          v3 = v22 + (v19 - v15);
          v5 = v21; // branch-flip
          v20 = v19;
          if v31 != 0 {
            if v14 <= v30[v31 * 4 + -3] { // branch-flip
              v30[v31 * 4 + -3] = v4;
              v30[v31 * 4 + -1] = v3;
              v14 = v4;
            }
            else {
              if v31 == v10 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
              }
              v2 = &mut v30[v9 * 4];
              *v2 = v14;
              v2[1] = v4;
              v2[2] = v22;
              v2[3] = v3;
              v14 = v4;
              v9 += 1;
            }
          }
          else {
            if v10 == 0 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            *v30 = v14;
            v30[1] = v4;
            v30[2] = v22;
            v30[3] = v3;
            v31 = 1;
            v14 = v4;
            v9 = v31;
          }
        }
        v21 = v5;
        v18 = v27 - v14;
        v31 = v9;
        if v29 > v13 {
          v5 = v13 - v20;
          if v18 <= v13 - v20 {
            v5 = v18;
          }
          v14 = v5 + v4;
          v22 = (v16 - v21) + v3;
          v15 = v13;
          v18 = v14;
          v19 = v20;
          if v5 == 0 {
            v17 = 2;
            v20 = 1;
            if v16 == v21 {
              continue;
            }
          }
          if v9 != 0 { // branch-flip
            if v4 <= v30[v9 * 4 + -3] { // branch-flip
              v30[v9 * 4 + -3] = v14;
              v30[v9 * 4 + -1] = v22;
            }
            else {
              if v9 == v10 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
              }
              v2 = &mut v30[v9 * 4];
              *v2 = v4;
              v2[1] = v14;
              v2[2] = v3;
              v2[3] = v22;
              v31 = v9 + 1;
            }
          }
          else {
            if v10 == 0 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            *v30 = v4;
            v30[1] = v14;
            v30[2] = v3;
            v30[3] = v22;
            v31 = 1;
          }
          v17 = 2;
          v20 = 1;
          continue;
        }
        v18 += v4;
        v5 = v16 - v21;
        if v29 - v20 <= v16 - v21 {
          v5 = v29 - v20;
        }
        v21 = v5 + v3;
        v15 = v20;
        if v27 == v14 {
          v17 = 1;
          v20 = 2;
          v19 = v29;
          v22 = v5 + v3;
          if v5 == 0 {
            continue;
          }
        }
        if v9 != 0 { // branch-flip
          if v4 <= v30[v9 * 4 + -3] { // branch-flip
            v30[v9 * 4 + -3] = v18;
            v30[v9 * 4 + -1] = v21;
          }
          else {
            if v9 == v10 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            v2 = &mut v30[v9 * 4];
            *v2 = v4;
            v2[1] = v18;
            v2[2] = v3;
            v2[3] = v21;
            v31 = v9 + 1;
          }
        }
        else {
          if v10 == 0 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
          }
          *v30 = v4;
          v30[1] = v18;
          v30[2] = v3;
          v30[3] = v21;
          v31 = 1;
        }
        v17 = 1;
        v20 = 2;
        v19 = v29;
        v22 = v21;
        continue;
      }
    }
    v3 = (v21 - v22) + v18;
    v18 = (v13 - v19) + v3;
    v22 = v16;
    if v13 - v19 == 0 {
      v17 = 2;
      if v21 == v16 {
        continue;
      }
    }
    if v31 != 0 { // branch-flip
      if v3 <= v30[v31 * 4 + -3] { // branch-flip
        v30[v31 * 4 + -3] = v18;
        v30[v31 * 4 + -1] = v16;
      }
      else {
        if v31 == v10 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
        }
        v2 = &mut v30[v9 * 4];
        *v2 = v3;
        v2[1] = v18;
        v2[2] = v21;
        v2[3] = v16;
        v31 = v9 + 1;
      }
    }
    else {
      if v10 == 0 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
      }
      *v30 = v3;
      v30[1] = v18;
      v30[2] = v21;
      v30[3] = v16;
      v31 = 1;
    }
    v17 = 2;
  }
}

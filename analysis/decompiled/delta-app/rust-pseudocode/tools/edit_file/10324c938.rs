// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::edit_file::apply_planned_replacement
// Address: 0x10324c938; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools9edit_file25apply_planned_replacement(mut a0: u64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: u64, mut a4: *mut [u8; 16], mut a5: u64, mut a6: u64) // return-dupe
{
  let mut v1: u64; // stack - 0xb0 | stack - 0xb8 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x11 | x16 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x27 | x28 | x5 | x7 | x8 | x9
  let mut v2: *mut u64; // x8
  let mut v3: *mut [u8; 16]; // stack - 0x108 | stack - 0x130 | stack - 0xe0 | x1 | x19 | x22 | x24 | x25 | x26 | x27 | x28 | x3 | x9
  let mut v4: u64; // stack - 0x108 | stack - 0xc0 | x20 | x21 | x22 | x23 | x27 | x28 | x3 | x8 | x9
  let mut v5: *mut u64; // stack - 0x138 | x0
  let mut v6: i64; // x8
  let mut v7: bool; // tmpzr | zr
  let mut v8: [u8; 16]; // q0 | stack - 0x80 | stack - 0xa0 | x1:x0 | x8 | x9
  let mut v9: i64; // stack - 0x70 | stack - 0x90 | x19 | x20 | x22 | x26 | x8 | x9
  let mut v10: i64; // stack - 0x80 | x8 | x9
  let mut v11: *mut u64; // stack - 0x100 | stack - 0x138 | stack - 0xd8 | x0 | x12 | x22 | x28
  let mut v12: *mut [u8; 16]; // stack - 0x108 | stack - 0x130 | x1 | x19 | x22 | x24 | x25 | x26 | x27 | x28
  let mut v13: *mut [u8; 16]; // stack - 0x120 | stack - 0xe0 | x19 | x20 | x22 | x24 | x25 | x3 | x4
  let mut v14: u64; // stack - 0x108 | stack - 0x110 | stack - 0x118 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xe0 | stack - 0xf0 | x17 | x19 | x2 | x20 | x21 | x22 | x23 | x24 | x26 | x27 | x28 | x3 | x5 | x6 | x8 | x9
  let mut v15: u64; // stack - 0xe8 | stack - 0xf8 | x11 | x16 | x19 | x21 | x22 | x25 | x26
  let mut v16: u64; // x16
  let mut v17: u64; // x17 | x23 | x24 | x5
  let mut v18: u64; // x17
  let mut v19: u64; // stack - 0xb0 | stack - 0xd0 | stack - 0xe8 | stack - 0xf8 | x11 | x16 | x19 | x20 | x21 | x22 | x24 | x25 | x26 | x8 | x9
  let mut v20: u64; // stack - 0x108 | stack - 0xc0 | x20 | x21 | x22 | x23 | x27 | x28 | x3 | x8
  let mut v21: u64; // stack - 0xb0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x11 | x16 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x5 | x7 | x8 | x9
  let mut v22: *mut [u8; 16]; // stack - 0x108 | stack - 0x120 | stack - 0x130 | stack - 0xe0 | stack - 0xe8 | x1 | x19 | x20 | x22 | x24 | x25 | x26 | x27 | x28 | x3 | x4 | x9
  let mut v23: *mut [u8; 16]; // stack - 0x108 | stack - 0x130 | x1 | x19 | x22 | x24 | x25 | x26 | x27 | x28 | x9
  let mut v24: u8; // tmpzr | w27 | zr
  let mut v25: u64; // stack - 0xb0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x11 | x16 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x26 | x28 | x5 | x7 | x8 | x9
  let mut v26: u64; // stack - 0xc8 | x6
  let mut v27: u64; // stack - 0xb8 | stack - 0xf0 | x2 | x5 | x9
  let mut v28: u64; // stack - 0xb0 | stack - 0xe8 | stack - 0xf8 | x11 | x16 | x19 | x20 | x21 | x22 | x25 | x26 | x8 | x9
  let mut v29: u64; // stack - 0x108 | stack - 0xa8 | stack - 0xc0 | x20 | x21 | x22 | x23 | x27 | x28 | x3 | x6 | x8 | x9
  let mut v30: *mut u64; // stack - 0x78 | x8 | x9
  let mut v31: i64; // stack - 0x70 | stack - 0x90 | x19 | x20 | x22 | x26 | x8 | x9
  
  v19 = 0;
  if a2 <= a3 {
    v19 = a3 - a2;
  }
  v12 = a1;
  v13 = a4;
  v14 = a5;
  if v19 == a5 {
    v8._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10matches_atCsjRfj4QlNGuc_5tools(a0,a2,a4,a5);
    v12 = SUB168(v8._0_16_,8);
    v15 = v16;
    v17 = v18;
    if SUB168(v8._0_16_,0) & 1 != 0 {
      return;
    }
  }
  v7 = 0;
  v5 = *(&mut (*a1)[8] as *mut *mut u64);
  v6 = *(a1[1] as *mut i64);
  v10 = 0;
  v30 = 0x8 as *mut u64;
  v31 = 0;
  v25 = 2;
  v24 = 2;
  v11 = v5;
  v19 = 0;
  v23 = core::ptr::null_mut__;
  loop {
    v9 = v31;
    if v25 == 2 {
      if v11 != &mut v5[v6 * 4] { // branch-flip
        v13 = *v11 as *mut [u8; 16];
        v12 = v11[1] as *mut [u8; 16];
        v26 = v11[2];
        v17 = v11[3];
        v11 = &mut v11[4];
        v25 = 1;
        v22 = v13;
        a6 = v26;
      }
      else {
        v25 = 0;
        v22 = v13;
        a6 = v26;
        v11 = &mut v5[v6 * 4];
      }
    }
    if v24 == 2 {
      v1 = a2;
      v4 = a3;
      v29 = a3;
      v21 = a2;
      if v7 {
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
      if v24 as bool {
        v15 = a5 + a2;
        v28 = a5 + a2;
      }
    }
    if v25 & 1 != 0 { // branch-flip
      if v24 & (v14 <= v17) == 0 {
        v1 = v22 as i64 + (v19 - v23 as i64);
        v19 = v1 + (v17 - a6);
        v23 = v12;
        if (v17 - a6 == 0 && (v25 = 2, v22 == v12)) {
          continue;
        }
        if v31 != 0 { // branch-flip
          if v22 <= (v30[v31 * 4 + -3] as *mut [u8; 16]) { // branch-flip
            v30[v31 * 4 + -3] = v12 as u64;
            v30[v31 * 4 + -1] = v19;
          }
          else {
            if v31 == v10 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            v2 = &mut v30[v9 * 4];
            *v2 = v22 as u64;
            v2[1] = v12 as u64;
            v2[2] = v1;
            v2[3] = v19;
            v31 = v9 + 1;
          }
        }
        else {
          if v10 == 0 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
          }
          *v30 = v22 as u64;
          v30[1] = v12 as u64;
          v30[2] = v1;
          v30[3] = v19;
          v31 = 1;
        }
        v25 = 2;
        continue;
      }
      if a6 <= v29 {
        if v14 <= a6 { // branch-flip
          v25 = v21 + (a6 - v14);
          v1 = v28;
          if v25 <= v28 {
            v1 = v25;
          }
          v19 = (v21 - v19) + v23 as i64;
          v3 = (v19 + (a6 - v14)) as *mut [u8; 16];
          v25 = v1;
          if (a6 - v14 != 0 || (v21 != v1)) {
            if v31 != 0 { // branch-flip
              if v19 <= v30[v31 * 4 + -3] { // branch-flip
                v30[v31 * 4 + -3] = v3 as u64;
                v30[v31 * 4 + -1] = v1;
              }
              else {
                if v31 == v10 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
                }
                v2 = &mut v30[v9 * 4];
                *v2 = v19;
                v2[1] = v3 as u64;
                v2[2] = v21;
                v2[3] = v1;
                v9 += 1;
              }
            }
            else {
              if v10 == 0 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
              }
              *v30 = v19;
              v30[1] = v3 as u64;
              v30[2] = v21;
              v30[3] = v1;
              v31 = 1;
              v9 = v31;
            }
          }
        }
        else {
          v19 = v22 as i64 + (v19 - v23 as i64);
          v23 = (v22 as i64 + (v14 - a6)) as *mut [u8; 16];
          v3 = v12;
          if v23 <= v12 {
            v3 = v23;
          }
          v1 = v19 + (v14 - a6);
          v25 = v21; // branch-flip
          a6 = v14;
          if v31 != 0 {
            if v22 <= (v30[v31 * 4 + -3] as *mut [u8; 16]) { // branch-flip
              v30[v31 * 4 + -3] = v3 as u64;
              v30[v31 * 4 + -1] = v1;
              v22 = v3;
            }
            else {
              if v31 == v10 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
              }
              v2 = &mut v30[v9 * 4];
              *v2 = v22 as u64;
              v2[1] = v3 as u64;
              v2[2] = v19;
              v2[3] = v1;
              v9 += 1;
              v22 = v3;
            }
          }
          else {
            if v10 == 0 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            *v30 = v22 as u64;
            v30[1] = v3 as u64;
            v30[2] = v19;
            v30[3] = v1;
            v31 = 1;
            v9 = v31;
            v22 = v3;
          }
        }
        v21 = v25;
        v19 = v12 as i64 - v22 as i64;
        v31 = v9;
        if v17 <= v29 {
          v23 = &mut (*v3)[v19] as *mut [u8; 16];
          v4 = v28 - v21;
          if v17 - a6 <= v28 - v21 {
            v4 = v17 - a6;
          }
          v21 = v4 + v1;
          v14 = v17;
          if v12 == v22 {
            v24 = 1;
            v25 = 2;
            v19 = v4 + v1;
            if v4 == 0 {
              continue;
            }
          }
          if v9 != 0 { // branch-flip
            if v3 <= (v30[v9 * 4 + -3] as *mut [u8; 16]) { // branch-flip
              v30[v9 * 4 + -3] = v23 as u64;
              v30[v9 * 4 + -1] = v21;
            }
            else {
              if v9 == v10 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
              }
              v2 = &mut v30[v9 * 4];
              *v2 = v3 as u64;
              v2[1] = v23 as u64;
              v2[2] = v1;
              v2[3] = v21;
              v31 = v9 + 1;
            }
          }
          else {
            if v10 == 0 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            *v30 = v3 as u64;
            v30[1] = v23 as u64;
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
        if v19 <= v29 - a6 {
          v25 = v19;
        }
        v22 = &mut (*v3)[v25] as *mut [u8; 16];
        v19 = (v28 - v21) + v1;
        v14 = a6;
        a6 = v29;
        v23 = v22;
        if v25 == 0 {
          v24 = 2;
          v25 = 1;
          if v28 == v21 {
            continue;
          }
        }
        if v9 != 0 { // branch-flip
          if v3 <= (v30[v9 * 4 + -3] as *mut [u8; 16]) { // branch-flip
            v30[v9 * 4 + -3] = v22 as u64;
            v30[v9 * 4 + -1] = v19;
          }
          else {
            if v9 == v10 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
            }
            v2 = &mut v30[v9 * 4];
            *v2 = v3 as u64;
            v2[1] = v22 as u64;
            v2[2] = v1;
            v2[3] = v19;
            v31 = v9 + 1;
          }
        }
        else {
          if v10 == 0 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
          }
          *v30 = v3 as u64;
          v30[1] = v22 as u64;
          v30[2] = v1;
          v30[3] = v19;
          v31 = 1;
        }
        v24 = 2;
        v25 = 1;
        continue;
      }
    }
    else if v24 & 1 == 0 {
      v8._8_8_ = v30 as u64;
      v8._0_8_ = v10;
      if *(*a1 as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,*(*a1 as *mut i64) << 5,8);
      }
      *a1 = v8._0_16_;
      *(a1[1] as *mut i64) = v9;
      __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCsjRfj4QlNGuc_5tools(a0,a2,a3,a4,a5);
      return;
    }
    v1 = (v21 - v19) + v23 as i64;
    v23 = (v1 + (v29 - v14)) as *mut [u8; 16];
    v19 = v28;
    if (v29 - v14 == 0 && (v24 = 2, v21 == v28)) {
      continue;
    }
    if v31 != 0 {
      if v30[v31 * 4 + -3] < v1 {
        if v31 == v10 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
        }
        v2 = &mut v30[v9 * 4];
        *v2 = v1;
        v2[1] = v23 as u64;
        v2[2] = v21;
        v2[3] = v28;
        v24 = 2;
        v31 = v9 + 1;
        continue;
      }
      v30[v31 * 4 + -3] = v23 as u64;
      v30[v31 * 4 + -1] = v28;
      v24 = 2;
      continue;
    }
    if v10 == 0 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v10);
    }
    *v30 = v1;
    v30[1] = v23 as u64;
    v30[2] = v21;
    v30[3] = v28;
    v31 = 1;
    v24 = 2;
  }
}

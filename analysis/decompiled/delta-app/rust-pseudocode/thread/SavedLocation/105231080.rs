// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::SavedLocation>::is_range
// Address: 0x105231080; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsg_Csd3o7nXBhynO_6threadNtB5_13SavedLocation8is_range(mut a0: *mut u8) -> u32
{
  let mut v1: *mut u8; // x1 | x12 | x13 | x19
  let mut v2: u64; // x10 | x9
  let mut v3: *mut u8; // x0 | x10 | x11 | x8
  let mut v4: i64; // x10
  let mut v5: u32; // w0 | w8
  let mut v6: u32; // w0 | w8 | w9
  let mut v7: *mut (); // x0
  let mut v8: *mut (); // x1
  let mut v9: u64; // x2 | x8 | x9
  let mut v10: u8; // w20 | w21 | w8 | w9
  let mut v11: i64; // x8 | x9
  let mut v12: u64; // x8
  let mut v13: u8; // w21 | w8 | w9
  let mut v14: u64; // x9
  
  v13 = *a0;
  v10 = v13 - 3;
  if v13 <= 2 {
    v10 = 4;
  }
  if 3 <= v10 {
    if 4 < v10 {
      if v10 != 5 {
        return 2;
      }
      v10 = a0[8];
      if 1 < v10 {
        v6 = 0;
        if v10 != 2 {
          v6 = 2;
        }
        return v6;
      }
      if v10 != 0 {
        if *(&mut a0[0x98] as *mut i64) != *(&mut a0[0x128] as *mut i64) || *(&mut a0[0x90] as *mut i64) != *(&mut a0[0x120] as *mut i64) {
          return 1;
        }
        return __RNvXs5_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB5_12BufferAnchorNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[0x10],&mut a0[0xa0]) ^ 1;
      }
      v10 = a0[0x58];
      v13 = a0[0x148];
      if v10 != 2 { // branch-flip
        if v13 == 2 {
          return 1;
        }
        if *(&mut a0[0x50] as *mut i64) != *(&mut a0[0x140] as *mut i64) {
          return 1;
        }
        if v10 != v13 {
          return 1;
        }
        if v10 & 1 != 0 { // branch-flip
          if *(&mut a0[0x61] as *mut i64) != *(&mut a0[0x151] as *mut i64) || *(&mut a0[0x59] as *mut i64) != *(&mut a0[0x149] as *mut i64) {
            return 1;
          }
        }
        else if (*(&mut a0[0x59] as *mut i64) != *(&mut a0[0x149] as *mut i64) || *(&mut a0[0x61] as *mut i64) != *(&mut a0[0x151] as *mut i64)) || *(&mut a0[0x69] as *mut i32) != *(&mut a0[0x159] as *mut i32) {
          return 1;
        }
        v11 = *(&mut a0[0x70] as *mut i64);
        v9 = *(&mut a0[0x78] as *mut u64);
        v4 = *(&mut a0[0x160] as *mut i64);
        if (v11 != v4 && (v9 == *(&mut a0[0x168] as *mut u64))) {
          if memcmp((v11 + 0x10) as *mut (),(v4 + 0x10) as *mut (),v9) != 0 {
            return 1;
          }
        }
        else {
          v6 = 0;
          if (v11 != v4 || (v9 != *(&mut a0[0x168] as *mut u64))) {
            return v6 ^ 1; // return-dupe
          }
        }
      }
      else if v13 != 2 {
        return 1;
      }
      v10 = a0[0x10];
      v13 = a0[0x100];
      if v10 != 2 { // branch-flip
        if v13 == 2 {
          return 1;
        }
        if v10 != v13 {
          return 1;
        }
        if v10 & 1 != 0 { // branch-flip
          v12 = *(&mut a0[0x38] as *mut u64);
          v9 = *(&mut a0[0x20] as *mut u64);
          if v12 <= 1 {
            v9 = v12;
          }
          v14 = *(&mut a0[0x128] as *mut u64);
          v2 = *(&mut a0[0x110] as *mut u64);
          if v14 <= 1 {
            v2 = v14;
          }
          if v9 != v2 {
            return 1;
          }
          v1 = *(&mut a0[0x108] as *mut *mut u8);
          if v14 <= 1 {
            v1 = &mut a0[0x108];
          }
          v3 = *(&mut a0[0x18] as *mut *mut u8);
          if v12 <= 1 {
            v3 = &mut a0[0x18];
          }
          if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v3,v1,v9) & 1 == 0 {
            return 1;
          }
        }
        else if (*(&mut a0[0x11] as *mut i64) != *(&mut a0[0x101] as *mut i64) || *(&mut a0[0x19] as *mut i64) != *(&mut a0[0x109] as *mut i64)) || *(&mut a0[0x21] as *mut i32) != *(&mut a0[0x111] as *mut i32) {
          return 1;
        }
        if *(&mut a0[0x40] as *mut i64) != *(&mut a0[0x130] as *mut i64) {
          return 1;
        }
        if a0[0x48] != a0[0x138] {
          return 1;
        }
      }
      else if v13 != 2 {
        return 1;
      }
      v10 = a0[0x80];
      v11 = v10 as u64 - 2;
      if v10 <= 2 {
        v11 = 0;
      }
      v13 = a0[0x170];
      v4 = 0;
      if 3 <= v13 {
        v4 = v13 as u64 - 2;
      }
      if v11 != v4 {
        return 1;
      }
      if 2 <= v11 {
        if v11 != 2 {
          v9 = *(&mut a0[0x98] as *mut u64);
          if v9 != *(&mut a0[0x188] as *mut u64) {
            return 1;
          }
          v8 = *(&mut a0[0x180] as *mut *mut ());
          v7 = *(&mut a0[0x90] as *mut *mut ());
          return (memcmp(v7,v8,v9) == 0) ^ 1;
        }
        if a0[0x88] != a0[0x178] {
          return 1;
        }
        if a0[0x88] != 0 { // branch-flip
          v12 = *(&mut a0[0xb0] as *mut u64);
          v9 = *(&mut a0[0x98] as *mut u64);
          if v12 <= 1 {
            v9 = v12;
          }
          v14 = *(&mut a0[0x1a0] as *mut u64);
          v2 = *(&mut a0[0x188] as *mut u64);
          if v14 <= 1 {
            v2 = v14;
          }
          if v9 != v2 {
            return 1;
          }
          v1 = *(&mut a0[0x180] as *mut *mut u8);
          if v14 <= 1 {
            v1 = &mut a0[0x180];
          }
          v3 = *(&mut a0[0x90] as *mut *mut u8);
          if v12 <= 1 {
            v3 = &mut a0[0x90];
          }
          if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v3,v1,v9) & 1 == 0 {
            return 1;
          }
        }
        else if (*(&mut a0[0x89] as *mut i64) != *(&mut a0[0x179] as *mut i64) || *(&mut a0[0x91] as *mut i64) != *(&mut a0[0x181] as *mut i64)) || *(&mut a0[0x99] as *mut i32) != *(&mut a0[0x189] as *mut i32) {
          return 1;
        }
        if *(&mut a0[0xb8] as *mut i64) != *(&mut a0[0x1a8] as *mut i64) {
          return 1;
        }
        return (a0[0xc0] == a0[0x1b0]) ^ 1;
      }
      if (v11 != 0 || (2 < v13)) {
        return 0;
      }
      if v10 != v13 {
        return 1;
      }
      v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[0x88],&mut a0[0x178]);
      v6 = 0;
      if v10 == 2 {
        if v5 == 0 {
          return v6 ^ 1;
        }
        if a0[0xf8] != a0[0x1e8] {
          return 1;
        }
        if *(&mut a0[0xd8] as *mut i64) != *(&mut a0[0x1c8] as *mut i64) {
          return 1;
        }
        if a0[0xe0] != a0[0x1d0] {
          return 1;
        }
        if a0[0xe0] != 0 { // branch-flip
          if *(&mut a0[0xe9] as *mut i64) != *(&mut a0[0x1d9] as *mut i64) || *(&mut a0[0xe1] as *mut i64) != *(&mut a0[0x1d1] as *mut i64) {
            return 1;
          }
        }
        else if (*(&mut a0[0xe1] as *mut i64) != *(&mut a0[0x1d1] as *mut i64) || *(&mut a0[0xe9] as *mut i64) != *(&mut a0[0x1d9] as *mut i64)) || *(&mut a0[0xf1] as *mut i32) != *(&mut a0[0x1e1] as *mut i32) {
          return 1;
        }
        if *(&mut a0[0xd0] as *mut i64) != *(&mut a0[0x1c0] as *mut i64) {
          return 1;
        }
        v10 = a0[0x81];
        v13 = a0[0x171];
        return (v10 == v13) ^ 1; // return-dupe
      }
      v6 = v5;
      return v6 ^ 1;
    }
    if v10 != 3 {
      if v13 != a0[0x110] {
        return 1;
      }
      v6 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[8],&mut a0[0x118]);
      if (v13 != 2 || (v6 == 0)) {
        v5 = 0;
        if v13 != 2 {
          v5 = v6;
        }
        if v5 & 1 == 0 {
          return 1;
        }
      }
      else {
        if a0[0x78] != a0[0x188] {
          return 1;
        }
        if *(&mut a0[0x58] as *mut i64) != *(&mut a0[0x168] as *mut i64) {
          return 1;
        }
        if a0[0x60] != a0[0x170] {
          return 1;
        }
        if a0[0x60] != 0 { // branch-flip
          if *(&mut a0[0x69] as *mut i64) != *(&mut a0[0x179] as *mut i64) || *(&mut a0[0x61] as *mut i64) != *(&mut a0[0x171] as *mut i64) {
            return 1;
          }
        }
        else if (*(&mut a0[0x61] as *mut i64) != *(&mut a0[0x171] as *mut i64) || *(&mut a0[0x69] as *mut i64) != *(&mut a0[0x179] as *mut i64)) || *(&mut a0[0x71] as *mut i32) != *(&mut a0[0x181] as *mut i32) {
          return 1;
        }
        if *(&mut a0[0x50] as *mut i64) != *(&mut a0[0x160] as *mut i64) {
          return 1;
        }
        if a0[1] != a0[0x111] {
          return 1;
        }
      }
      if *(&mut a0[0x108] as *mut i64) != *(&mut a0[0x218] as *mut i64) || *(&mut a0[0x100] as *mut i64) != *(&mut a0[0x210] as *mut i64) {
        return 1;
      }
      v10 = a0[0x80];
      if v10 != a0[400] {
        return 1;
      }
      v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[0x88],&mut a0[0x198]);
      if v10 != 2 { // branch-flip
        v6 = v5;
      }
      else {
        v6 = 0;
        if v5 != 0 {
          if a0[0xf8] != a0[0x208] {
            return 1;
          }
          if *(&mut a0[0xd8] as *mut i64) != *(&mut a0[0x1e8] as *mut i64) {
            return 1;
          }
          if a0[0xe0] != a0[0x1f0] {
            return 1;
          }
          if a0[0xe0] != 0 { // branch-flip
            if *(&mut a0[0xe9] as *mut i64) != *(&mut a0[0x1f9] as *mut i64) || *(&mut a0[0xe1] as *mut i64) != *(&mut a0[0x1f1] as *mut i64) {
              return 1;
            }
          }
          else if (*(&mut a0[0xe1] as *mut i64) != *(&mut a0[0x1f1] as *mut i64) || *(&mut a0[0xe9] as *mut i64) != *(&mut a0[0x1f9] as *mut i64)) || *(&mut a0[0xf1] as *mut i32) != *(&mut a0[0x201] as *mut i32) {
            return 1;
          }
          if *(&mut a0[0xd0] as *mut i64) != *(&mut a0[0x1e0] as *mut i64) {
            return 1;
          }
          v10 = a0[0x81];
          v13 = a0[0x191];
          return (v10 == v13) ^ 1;
        }
      }
      return v6 ^ 1;
    }
    v10 = 0x98;
    v11 = 8;
// label_10523126c:
    v1 = &mut a0[v11];
    a0 = &mut a0[v10];
    if *(&mut v1[0x88] as *mut i64) != *(&mut a0[0x88] as *mut i64) || *(&mut v1[0x80] as *mut i64) != *(&mut a0[0x80] as *mut i64) {
      return 1;
    }
    v10 = *v1;
    if v10 != *a0 { // branch-flip
      v6 = 0;
    }
    else {
      v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v1[8],&mut a0[8]);
      if v10 != 2 { // branch-flip
        v6 = v5;
      }
      else {
        v6 = 0;
        if v5 != 0 {
          if v1[0x78] != a0[0x78] {
            return 1;
          }
          if *(&mut v1[0x58] as *mut i64) != *(&mut a0[0x58] as *mut i64) {
            return 1;
          }
          if v1[0x60] != a0[0x60] {
            return 1;
          }
          if v1[0x60] != 0 { // branch-flip
            if *(&mut v1[0x69] as *mut i64) != *(&mut a0[0x69] as *mut i64) || *(&mut v1[0x61] as *mut i64) != *(&mut a0[0x61] as *mut i64) {
              return 1;
            }
          }
          else if (*(&mut v1[0x61] as *mut i64) != *(&mut a0[0x61] as *mut i64) || *(&mut v1[0x69] as *mut i64) != *(&mut a0[0x69] as *mut i64)) || *(&mut v1[0x71] as *mut i32) != *(&mut a0[0x71] as *mut i32) {
            return 1;
          }
          if *(&mut v1[0x50] as *mut i64) != *(&mut a0[0x50] as *mut i64) {
            return 1;
          }
          v10 = v1[1];
          v13 = a0[1];
          return (v10 == v13) ^ 1;
        }
      }
    }
    return v6 ^ 1;
  }
  v11 = 0x38;
  if v10 != 0 {
    if v10 != 1 {
      v10 = 200;
      /* kuna: unstructured goto to label_10523126c */ panic!("kuna: unstructured goto to label_10523126c");
    }
    v11 = 8;
  }
  a0 = &mut a0[v11];
  v10 = *a0;
  if v10 == a0[0x80] {
    v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[8],&mut a0[0x88]);
    v6 = v5;
    if v10 == 2 {
      v6 = 0;
    }
    if v10 != 2 || v5 == 0 {
      return v6 ^ 1;
    }
    if ((a0[0x78] == a0[0xf8] && (*(&mut a0[0x58] as *mut i64) == *(&mut a0[0xd8] as *mut i64))) && (a0[0x60] == a0[0xe0])) {
      if a0[0x60] != 0 { // branch-flip
        if *(&mut a0[0x69] as *mut i64) != *(&mut a0[0xe9] as *mut i64) || *(&mut a0[0x61] as *mut i64) != *(&mut a0[0xe1] as *mut i64) {
          return 1;
        }
      }
      else if (*(&mut a0[0x61] as *mut i64) != *(&mut a0[0xe1] as *mut i64) || *(&mut a0[0x69] as *mut i64) != *(&mut a0[0xe9] as *mut i64)) || *(&mut a0[0x71] as *mut i32) != *(&mut a0[0xf1] as *mut i32) {
        return 1;
      }
      if *(&mut a0[0x50] as *mut i64) == *(&mut a0[0xd0] as *mut i64) {
        v10 = a0[1];
        v13 = a0[0x81];
        return (v10 == v13) ^ 1;
      }
    }
  }
  return 1;
}

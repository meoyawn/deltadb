// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::transcript::parse_message_range
// Address: 0x10508ff00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread10transcript19parse_message_range(mut a0: *mut u64, mut a1: *mut u8, mut a2: i64)
{
  let mut v1: [u32; 2]; // stack - 0x78 | w8
  let mut v2: *mut u8; // stack - 0x60 | x0 | x10 | x20
  let mut v3: u64; // x0
  let mut v4: u8; // w11 | w8
  let mut v5: u32; // w0 | w8
  let mut v6: u64; // x8
  let mut v7: *mut u8; // stack - 0x60 | x0 | x10 | x20
  let mut v8: *mut u8; // x10 | x11
  let mut v9: u64; // x11 | x8
  let mut v10: u64; // x11
  let mut v11: u64; // x12 | x9
  let mut v12: u32; // w13 | w14
  let mut v13: i64; // stack - 0x48 | stack - 0x58 | stack - 0x70 | x1 | x21 | x9
  let mut v14: i64; // stack - 0x68 | x8
  let mut v15: i64; // stack - 0x48 | stack - 0x58 | x1 | x21 | x9
  let mut v16: u64; // stack - 0x50
  let mut v17: i64; // stack - 0x48 | stack - 0x58 | x1 | x21 | x9
  let mut v18: u64; // stack - 0x40
  let mut v19: u8; // stack - 0x38
  
  v16 = 0;
  v19 = 1;
  v18 = 0x2d0000002d;
  v2 = a1;
  v15 = a2;
  v17 = a2;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v1,&mut v2);
  if v1[0] & 1 != 0 { // branch-flip
    a2 -= v14;
    v7 = &mut a1[v14];
    if v13 == 1 {
      /* kuna: unstructured goto to label_10508ff80 */ panic!("kuna: unstructured goto to label_10508ff80");
    }
// label_10508ff64:
    if v13 != 0 {
      v4 = *a1;
      /* kuna: unstructured goto to label_10508ff98 */ panic!("kuna: unstructured goto to label_10508ff98");
    }
// label_105090110:
    v5 = 0;
  }
  else {
    v7 = a1;
    v13 = a2;
    if a2 != 1 {
      /* kuna: unstructured goto to label_10508ff64 */ panic!("kuna: unstructured goto to label_10508ff64");
    }
// label_10508ff80:
    v4 = *a1;
    v5 = 1;
    if (v4 != 0x2b && (v4 != 0x2d)) {
// label_10508ff98:
      if v4 == 0x2b {
        a1 = &mut a1[1];
      }
      v11 = v13 - (v4 == 0x2b) as u64;
      if 0x11 <= v11 { // branch-flip
        v6 = 0;
        loop {
          if v11 == 0 {
            /* kuna: unstructured goto to label_10508ffdc */ panic!("kuna: unstructured goto to label_10508ffdc");
          }
          v8 = &mut a1[1];
          v12 = *a1 as u32;
          if SUB168(ZEXT816(v6) * ZEXT816(10),8) != 0 {
            /* kuna: unstructured goto to label_105090154 */ panic!("kuna: unstructured goto to label_105090154");
          }
          v12 -= 0x30;
          if 10 <= v12 {
            /* kuna: unstructured goto to label_105090108 */ panic!("kuna: unstructured goto to label_105090108");
          }
          v9 = v6 * 10;
          v6 = v9 + v12;
          v11 -= 1;
          a1 = v8;
          if !(!CARRY8(v9,v12 as u64)) {
            break;
          }
        }
      }
      else {
        v6 = 0;
        while v11 != 0 {
          v8 = &mut a1[1];
          if 9 < *a1 as u32 - 0x30 {
            /* kuna: unstructured goto to label_105090108 */ panic!("kuna: unstructured goto to label_105090108");
          }
          v6 = v6 * 10 + (*a1 as u32 - 0x30) as u64;
          v11 -= 1;
          a1 = v8;
        }
// label_10508ffdc:
        if a2 != 1 { // branch-flip
          if a2 == 0 {
            /* kuna: unstructured goto to label_105090110 */ panic!("kuna: unstructured goto to label_105090110");
          }
          v4 = *v7;
        }
        else {
          v4 = *v7;
          v5 = 1;
          if (v4 == 0x2b || (v4 == 0x2d)) {
            /* kuna: unstructured goto to label_105090114 */ panic!("kuna: unstructured goto to label_105090114");
          }
        }
        if v4 == 0x2b {
          v7 = &mut v7[1];
        }
        v11 = a2 - (v4 == 0x2b) as u64;
        if v11 <= 0x10 {
          if v11 != 0 {
            v9 = 0;
            loop {
              v8 = &mut v7[1];
              if 9 < *v7 as u32 - 0x30 {
                /* kuna: unstructured goto to label_105090108 */ panic!("kuna: unstructured goto to label_105090108");
              }
              v9 = v9 * 10 + (*v7 as u32 - 0x30) as u64;
              v11 -= 1;
              v7 = v8;
              if !(v11 != 0) {
                break;
              }
            }
// label_10509008c:
            if (v6 - 1 < v9 && (v9 - v6 <= 0x13)) {
              a0[1] = v6;
              a0[2] = v9;
              *a0 = 0;
              return;
            }
          }
          v3 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsd3o7nXBhynO_6thread(_message_range_must_contain_1_to_20_positive_message_numbersa_buffer_anchor_always_encodes_,0x3b);
          /* kuna: unstructured goto to label_105090118 */ panic!("kuna: unstructured goto to label_105090118");
        }
        v9 = 0;
        loop {
          if v11 == 0 {
            /* kuna: unstructured goto to label_10509008c */ panic!("kuna: unstructured goto to label_10509008c");
          }
          v8 = &mut v7[1];
          v12 = *v7 as u32;
          if SUB168(ZEXT816(v9) * ZEXT816(10),8) != 0 {
            /* kuna: unstructured goto to label_105090154 */ panic!("kuna: unstructured goto to label_105090154");
          }
          v12 -= 0x30;
          if 10 <= v12 {
            /* kuna: unstructured goto to label_105090108 */ panic!("kuna: unstructured goto to label_105090108");
          }
          v10 = v9 * 10;
          v9 = v10 + v12;
          v11 -= 1;
          v7 = v8;
          if !(!CARRY8(v10,v12 as u64)) {
            break;
          }
        }
      }
      v5 = 2;
    }
  }
  /* kuna: unstructured goto to label_105090114 */ panic!("kuna: unstructured goto to label_105090114");
// label_105090108:
  v5 = 1;
  /* kuna: unstructured goto to label_105090114 */ panic!("kuna: unstructured goto to label_105090114");
// label_105090154:
  v5 = 1;
  if v12 - 0x30 <= 9 {
    v5 = 2;
  }
// label_105090114:
  v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error13ParseIntErrorE4fromCsd3o7nXBhynO_6thread(v5);
// label_105090118:
  *a0 = 1;
  a0[1] = v3;
  return;
}

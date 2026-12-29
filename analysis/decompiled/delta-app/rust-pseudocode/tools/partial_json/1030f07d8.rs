// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::partial_json::IncrementalJsonFixer>::push_str
// Address: 0x1030f07d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsjRfj4QlNGuc_5tools12partial_jsonNtB2_20IncrementalJsonFixer8push_str(mut a0: *mut struct_128, mut a1: *mut u8, mut a2: i64) // return-dupe
{
  let mut v1: *mut u8; // x20
  let mut v2: u8; // w9
  let mut v3: u32; // w10
  let mut v4: u32; // w10 | w8
  let mut v5: i64; // x22 | x8
  let mut v6: *mut u8; // x1 | x9
  
  if a2 == 0 {
    return;
  }
  v1 = &mut a1[a2];
  loop {
    v6 = &mut a1[1];
    v4 = *a1 as u32;
    if b'\0' <= (*a1 as u8) { // branch-flip
      v2 = (*a0).field_0x19;
      a1 = v6;
// label_1030f0868:
      if v2 & 1 == 0 {
        /* kuna: unstructured goto to label_1030f0898 */ panic!("kuna: unstructured goto to label_1030f0898");
      }
// label_1030f07fc:
      (*a0).field_0x19 = 0;
    }
    else {
      if v4 <= 0xdf {
        v6 = &mut a1[2];
        v4 = a1[1] & 0x3f | (v4 & 0x1f) << 6;
        v2 = (*a0).field_0x19;
        a1 = v6;
        /* kuna: unstructured goto to label_1030f0868 */ panic!("kuna: unstructured goto to label_1030f0868");
      }
      v3 = a1[2] & 0x3f | (a1[1] & 0x3f) << 6;
      if 0xf0 <= v4 {
        v6 = &mut a1[4];
        v4 = a1[3] & 0x3f | v3 << 6 | (v4 & 7) << 0x12;
        v2 = (*a0).field_0x19;
        a1 = v6;
        /* kuna: unstructured goto to label_1030f0868 */ panic!("kuna: unstructured goto to label_1030f0868");
      }
      a1 = &mut a1[3];
      v4 = v3 | (v4 & 0x1f) << 0xc;
      if (*a0).field_0x19 & 1 != 0 {
        /* kuna: unstructured goto to label_1030f07fc */ panic!("kuna: unstructured goto to label_1030f07fc");
      }
// label_1030f0898:
      v2 = (*a0).field_0x18;
      if (v4 != 0x5c || (v2 & 1 == 0)) {
        if v4 != 0x22 { // branch-flip
          if v2 & 1 == 0 {
            if 0x7b <= v4 { // branch-flip
              if v4 == 0x7b {
                v5 = (*a0).field_0x10;
                if v5 == (*a0).field_0x0 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsjRfj4QlNGuc_5tools12partial_json9DelimiterE8grow_oneBQ_(a0);
                }
                *(((*a0).field_0x8 + v5) as *mut u8) = 0;
                /* kuna: unstructured goto to label_1030f0990 */ panic!("kuna: unstructured goto to label_1030f0990");
              }
              if ((v4 == 0x7d && (v5 = (*a0).field_0x10, v5 != 0)) && (*(((*a0).field_0x8 + v5 + -1) as *mut u8) & 1 == 0)) {
                /* kuna: unstructured goto to label_1030f0928 */ panic!("kuna: unstructured goto to label_1030f0928");
              }
            }
            else if v4 != 0x5b { // branch-flip
              if ((v4 == 0x5d && (v5 = (*a0).field_0x10, v5 != 0)) && (*(((*a0).field_0x8 + v5 + -1) as *mut u8) == 0x1)) {
// label_1030f0928:
                (*a0).field_0x10 = v5 + -1;
              }
            }
            else {
              v5 = (*a0).field_0x10;
              if v5 == (*a0).field_0x0 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsjRfj4QlNGuc_5tools12partial_json9DelimiterE8grow_oneBQ_(a0);
              }
              *(((*a0).field_0x8 + v5) as *mut u8) = 1;
// label_1030f0990:
              (*a0).field_0x10 = v5 + 1;
            }
          }
        }
        else {
          (*a0).field_0x18 = v2 ^ 1;
        }
      }
      else {
        (*a0).field_0x19 = 1;
      }
    }
    if a1 == v1 {
      return;
    }
  }
}

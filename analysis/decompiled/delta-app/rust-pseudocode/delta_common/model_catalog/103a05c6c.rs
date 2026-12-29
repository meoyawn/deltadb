// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::model_catalog::infer_vendor_from_model_id
// Address: 0x103a05c6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common13model_catalog26infer_vendor_from_model_id(mut a0: *mut u32, mut a1: u64) -> u32 // return-dupe x6
{
  let mut v1: *mut u32; // x9
  let mut v2: u32; // w11 | w12 | w8
  let mut v3: u32; // w10 | w8 | w9
  let mut v4: *mut u32; // x8
  
  if 6 <= a1 { // branch-flip
    if *a0 == 0x75616c63 && *(&mut a0[1] as *mut i16) == 0x6564 {
      return 0;
    }
// label_103a05ca8:
    if *(a0 as *mut i16) == 0x7067 && *((a0 as i64 + 2) as *mut u8) == b't' {
      return 2;
    }
    if 7 <= a1 { // branch-flip
      if *a0 == 0x74616863 && *((a0 as i64 + 3) as *mut i32) == 0x74706774 {
        return 2;
      }
    }
    else if a1 <= 4 {
      /* kuna: unstructured goto to label_103a05d24 */ panic!("kuna: unstructured goto to label_103a05d24");
    }
    if *a0 == 0x65646f63 && *(&mut a0[1] as *mut u8) == b'x' {
      return 2;
    }
  }
  else {
    if 3 <= a1 {
      /* kuna: unstructured goto to label_103a05ca8 */ panic!("kuna: unstructured goto to label_103a05ca8");
    }
    if a1 == 0 {
      return 0xff;
    }
  }
// label_103a05d24:
  v1 = (a0 as i64 + a1) as *mut u32;
  v4 = (a0 as i64 + 1) as *mut u32;
  v3 = *(a0 as *mut u8) as u32;
  if b'\0' <= (*(a0 as *mut u8) as u8) { // branch-flip
    if v3 != 0x6f || v4 == v1 {
      /* kuna: unstructured goto to label_103a05e54 */ panic!("kuna: unstructured goto to label_103a05e54");
    }
  }
  else {
    v2 = *((a0 as i64 + 1) as *mut u8) & 0x3f;
    if 0xe0 <= v3 { // branch-flip
      v2 = *((a0 as i64 + 2) as *mut u8) & 0x3f | v2 << 6;
      if 0xf0 <= v3 { // branch-flip
        v4 = &mut a0[1];
        if *((a0 as i64 + 3) as *mut u8) & 0x3f | v2 << 6 | (v3 & 7) << 0x12 != 0x6f || v4 == v1 {
          /* kuna: unstructured goto to label_103a05e54 */ panic!("kuna: unstructured goto to label_103a05e54");
        }
      }
      else {
        v4 = (a0 as i64 + 3) as *mut u32;
        if v2 | (v3 & 0x1f) << 0xc != 0x6f || v4 == v1 {
          /* kuna: unstructured goto to label_103a05e54 */ panic!("kuna: unstructured goto to label_103a05e54");
        }
      }
    }
    else {
      v4 = (a0 as i64 + 2) as *mut u32;
      if v2 | (v3 & 0x1f) << 6 != 0x6f || v4 == v1 {
        /* kuna: unstructured goto to label_103a05e54 */ panic!("kuna: unstructured goto to label_103a05e54");
      }
    }
  }
  v3 = *(v4 as *mut u8) as u32;
  if (*(v4 as *mut u8) as u8) < b'\0' {
    v2 = *((v4 as i64 + 1) as *mut u8) & 0x3f;
    if v3 <= 0xdf {
      if (v2 | (v3 & 0x1f) << 6) - 0x30 <= 9 {
        return 2;
      }
      /* kuna: unstructured goto to label_103a05e54 */ panic!("kuna: unstructured goto to label_103a05e54");
    }
    v2 = *((v4 as i64 + 2) as *mut u8) & 0x3f | v2 << 6;
    if 0xf0 <= v3 {
      if (*((v4 as i64 + 3) as *mut u8) & 0x3f | v2 << 6 | (v3 & 7) << 0x12) - 0x30 <= 9 {
        return 2;
      }
      /* kuna: unstructured goto to label_103a05e54 */ panic!("kuna: unstructured goto to label_103a05e54");
    }
    v3 = v2 | (v3 & 0x1f) << 0xc;
  }
  if v3 - 0x30 <= 9 {
    return 2;
  }
// label_103a05e54:
  if 6 <= a1 { // branch-flip
    if *a0 == 0x696d6567 && *(&mut a0[1] as *mut i16) == 0x696e {
      return 3;
    }
  }
  else if a1 <= 3 {
    return 0xff;
  }
  v3 = (*a0 & 0xff00ff00) >> 8 | (*a0 & 0xff00ff) << 8;
  v2 = v3 >> 0x10 | v3 << 0x10;
  v3 = (v2 < 0x67726f6b) as u32;
  if 0x67726f6c <= v2 {
    v3 = 0xffffffff;
  }
  if v3 == 0 {
    return 4;
  }
  return 0xffffffff;
}

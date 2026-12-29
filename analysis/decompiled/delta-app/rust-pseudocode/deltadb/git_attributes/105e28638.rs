// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::git_attributes::PathAttributes>::conversion_mode
// Address: 0x105e28638; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14PathAttributes15conversion_mode(mut a0: *mut (), mut a1: u64, mut a2: u32) -> [u8; 16]
{
  let mut v1: u8; // w0 | w10 | w9
  let mut v2: u8; // w8
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: u64; // x0
  let mut v5: [u8; 16]; // w1 | w2 | w9 | x1:x0
  let mut v6: u64; // x0
  
  v1 = *((a0 as i64 + 0x33) as *mut u8);
  if *((a0 as i64 + 0x32) as *mut u8) != 0 {
    v1 = *((a0 as i64 + 0x32) as *mut u8);
  }
  v2 = *((a0 as i64 + 0x31) as *mut u8);
  if a1 & 0xff != 0 { // branch-flip
    if a1 as u32 & 0xff != 1 { // branch-flip
      a2 = 0;
      if v1 < 2 {
        if v1 != 0 {
          /* kuna: unstructured goto to label_105e286f4 */ panic!("kuna: unstructured goto to label_105e286f4");
        }
        if v2 == b'\0' {
          return ZEXT816(1);
        }
        return ZEXT116(v2 == 0x2) << 0x40; // return-dupe
      }
    }
    else {
      a2 = 1;
      if v1 <= 1 {
        if v1 != 0 {
// label_105e286f4:
          if v2 != b'\0' {
            a2 = (v2 == 0x2) as u32;
          }
          return ZEXT416(a2) << 0x40;
        }
        if v2 == b'\0' {
          v3._8_8_ = 1;
          v3._0_8_ = 1;
          return v3._0_16_;
        }
        return ZEXT116(v2 == 0x2) << 0x40;
      }
    }
  }
  else if v1 <= 1 {
    if v1 != 0 {
      /* kuna: unstructured goto to label_105e286f4 */ panic!("kuna: unstructured goto to label_105e286f4");
    }
    if v2 == b'\0' {
      v4 = 2;
      return v4;
    }
    return ZEXT116(v2 == 0x2) << 0x40;
  }
  if v1 == 2 {
    v6 = 2;
    return v6;
  }
  if v1 == 3 {
    if v2 != b'\0' {
      a2 = (v2 == 0x2) as u32;
    }
    v5._12_4_ = 0;
    v5._8_4_ = a2;
    v5._0_8_ = 1;
    return v5._0_16_;
  }
  return ZEXT116(v2 == 0x2) << 0x40;
}

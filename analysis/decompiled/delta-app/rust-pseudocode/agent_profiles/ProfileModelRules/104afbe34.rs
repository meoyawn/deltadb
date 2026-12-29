// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::ProfileModelRules>::choice_for_parent_provider
// Address: 0x104afbe34; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CshTRkAf01xzq_14agent_profilesNtB5_17ProfileModelRules26choice_for_parent_provider(mut a0: *mut i64, mut a1: *mut (), mut a2: u64) -> *mut i64
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x28 | x8
  let mut v3: u64; // x2 | x20 | x8
  let mut v4: *mut i64; // stack - 0x68 | x0 | x24 | x8
  let mut v5: u64; // x8
  let mut v6: u16; // tmp
  let mut v7: i32; // w0
  let mut v8: i64; // x19 | x28 | x8
  let mut v9: i64; // x22
  let mut v10: i64; // x23
  let mut v11: *mut i64; // x24
  let mut v12: u64; // x25 | x26
  let mut v13: i64; // x27
  
  v9 = a0[9];
  if v9 != 0 {
    v10 = a0[10];
    loop {
      v6 = *((v9 + 0x42a) as *mut u16);
      v11 = (v9 + 200) as *mut i64;
      v13 = v6 as u64 * 0x18;
      v12 = 0xffffffffffffffff;
      v8 = v9 + 8;
      loop {
        if v13 == 0 {
          v12 = v6 as u64;
          /* kuna: unstructured goto to label_104afbee0 */ panic!("kuna: unstructured goto to label_104afbee0");
        }
        v2 = v8 + 0x18;
        v5 = *((v8 + 0x10) as *mut u64);
        v3 = a2;
        if v5 <= a2 {
          v3 = v5;
        }
        v7 = memcmp(a1,*((v8 + 8) as *mut *mut ()),v3);
        v8 = a2 - v5;
        if v7 != 0 {
          v8 = v7 as i64;
        }
        v1 = 0 < v8;
        if v8 <= -1 {
          v1 = 0xff;
        }
        v11 = &mut v11[9];
        v12 += 1;
        v13 -= 0x18;
        v8 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        /* kuna: unstructured goto to label_104afbf04 */ panic!("kuna: unstructured goto to label_104afbf04");
      }
// label_104afbee0:
      if v10 == 0 {
        /* kuna: unstructured goto to label_104afbefc */ panic!("kuna: unstructured goto to label_104afbefc");
      }
      v9 = *((v9 + v12 * 8 + 0x430) as *mut i64);
      v10 -= 1;
    }
  }
  v11 = core::ptr::null_mut__;
// label_104afbf04:
  v4 = core::ptr::null_mut__;
  if *a0 != -1 {
    v4 = a0;
  }
  if v11 != core::ptr::null_mut__ {
    v4 = v11;
  }
  return v4;
// label_104afbefc:
  v11 = core::ptr::null_mut__;
  /* kuna: unstructured goto to label_104afbf04 */ panic!("kuna: unstructured goto to label_104afbf04");
}

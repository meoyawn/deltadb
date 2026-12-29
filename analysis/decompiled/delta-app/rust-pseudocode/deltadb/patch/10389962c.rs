// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::patch::Patch<usize>>::old_to_new
// Address: 0x10389962c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb5patchINtB5_5PatchjE10old_to_newCs5yj3heXl1W2_12delta_common(mut a0: *mut (), mut a1: u64) -> u64
{
  let mut v1: u64; // x13
  let mut v2: i64; // x8
  let mut v3: u64; // x11 | x9
  let mut v4: u64; // x10 | x13
  let mut v5: u64; // x11 | x9
  
  v3 = *((a0 as i64 + 0x10) as *mut u64);
  if v3 != 0 {
    v2 = *((a0 as i64 + 8) as *mut i64);
    if v3 != 1 { // branch-flip
      v4 = 0;
      v5 = v3;
      loop {
        v1 = (v5 >> 1) + v4;
        if *((v2 + v1 * 0x20) as *mut u64) <= a1 {
          v4 = v1;
        }
        v5 -= v5 >> 1;
        if !(1 < v5) {
          break;
        }
      }
    }
    else {
      v4 = 0;
    }
    v5 = *((v2 + v4 * 0x20) as *mut u64);
    if v5 != a1 {
      if v5 < a1 {
        v4 += 1;
      }
      if v4 == 0 {
        return a1;
      }
      v4 -= 1;
    }
    if v4 < v3 {
      v2 += v4 * 0x20;
      if a1 < *((v2 + 8) as *mut u64) {
        return *((v2 + 0x10) as *mut u64);
      }
      a1 = (a1 - *((v2 + 8) as *mut u64)) + *((v2 + 0x18) as *mut i64);
    }
  }
  return a1;
}

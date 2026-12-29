// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::WorktreeList>::label_for_name
// Address: 0x10521c69c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsB_Csd3o7nXBhynO_6threadNtB5_12WorktreeList14label_for_name(mut a0: *mut u8, mut a1: *mut (), mut a2: *mut (), mut a3: u64)
{
  let mut v1: i64; // x8
  let mut v2: *mut (); // x0
  let mut v3: i64; // x22
  let mut v4: i64; // x23
  let mut v5: i64; // x24
  let mut v6: *mut u64; // x24
  let mut v7: u64; // q0
  
  if *((a1 as i64 + 0x10) as *mut i64) != 0 {
    v4 = 0;
    v3 = *((a1 as i64 + 8) as *mut i64);
    v5 = *((a1 as i64 + 0x10) as *mut i64) * 0x30;
    while  {
      v1 = v3 + v4;
      (*((v1 + 0x10) as *mut u64) != a3 || (v2 = *((v1 + 8) as *mut *mut ()), memcmp(v2,a2,a3) != 0))
    } {
      v4 += 0x30;
      if v5 - v4 == 0 {
        /* kuna: unstructured goto to label_10521c758 */ panic!("kuna: unstructured goto to label_10521c758");
      }
    }
    v3 += v4;
    if v5 + -0x30 == v4 {
      /* kuna: unstructured goto to label_10521c770 */ panic!("kuna: unstructured goto to label_10521c770");
    }
    v4 = (v5 - v4) + -0x30;
    v6 = (v3 + 0x40) as *mut u64;
    while  {
      (*v6 != a3 || (v2 = v6[-1] as *mut (), memcmp(v2,a2,a3) != 0))
    } {
      v6 = &mut v6[6];
      v4 -= 0x30;
      if v4 == 0 {
// label_10521c770:
        v7 = *((v3 + 0x28) as *mut u64);
        *(&mut a0[1] as *mut u64) = *((v3 + 0x20) as *mut u64);
        *(&mut a0[9] as *mut u64) = v7;
        *a0 = 1;
        return;
      }
    }
  }
// label_10521c758:
  *a0 = 0;
  return;
}

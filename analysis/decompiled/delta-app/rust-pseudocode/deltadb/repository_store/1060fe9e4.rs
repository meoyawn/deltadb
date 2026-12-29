// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::repository_store::RepositoryStore>::newest
// Address: 0x1060fe9e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCs3D23YHuNlAj_7deltadb16repository_storeNtB5_15RepositoryStore6newest(mut a0: *mut u8, mut a1: *mut (), mut a2: u64)
{
  let mut v1: *mut u8; // x0
  let mut v2: u8; // w9
  let mut v3: i64; // x9
  let mut v4: i64; // x19
  let mut v5: u8; // wzr
  
  v4 = *((a1 as i64 + 0x80) as *mut i64);
  if *((v4 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v4 + 0x10,a2,0xffffffff);
    v3 = *((v4 + 0x28) as *mut i64);
    if v3 == 0 {
      v2 = 0;
      /* kuna: unstructured goto to label_1060fea2c */ panic!("kuna: unstructured goto to label_1060fea2c");
    }
  }
  else {
    *((v4 + 0x10) as *mut u8) = 0x1;
    v3 = *((v4 + 0x28) as *mut i64);
    v2 = 0;
    if v3 == 0 {
      /* kuna: unstructured goto to label_1060fea2c */ panic!("kuna: unstructured goto to label_1060fea2c");
    }
  }
  *(&mut a0[1] as *mut [u8; 16]) = *((*((v4 + 0x20) as *mut i64) + v3 * 0xb0 + -0x20) as *mut [u8; 16]);
  v2 = 1;
// label_1060fea2c:
  *a0 = v2;
  v1 = (v4 + 0x10) as *mut u8;
  if *v1 != 0x1 {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0); // tail-call
    return;
  }
  *v1 = v5;
  return;
}

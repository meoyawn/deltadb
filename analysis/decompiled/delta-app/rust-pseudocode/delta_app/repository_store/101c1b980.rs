// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::repository_store::RepositoryStore>::is_initialized
// Address: 0x101c1b980; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsf6Ugp14WWaS_9delta_app16repository_storeNtB5_15RepositoryStore14is_initialized(mut a0: *mut (), mut a1: u64, mut a2: u64) -> u64
{
  let mut v1: *mut u64; // x0
  let mut v2: u8; // tmp
  let mut v3: *mut *const (); // pc
  let mut v4: *mut i64; // stack - 0x30 | x20 | x8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: u64; // tmp_ldxn | x11 | x8
  let mut v7: *mut i64; // stack - 0x30 | x20
  let mut v8: i64; // stack - 0x28 | x8
  
  v7 = *((a0 as i64 + 0xe0) as *mut *mut i64);
  v5 = *v7;
  *v7 = v5 + 1;
  if v5 < 0 {
    v3 = SoftwareBreakpoint(1,0x101c1ba74) as *mut *const (); // jump-as-call
    return (*v3)();
  }
  v8 = *((a0 as i64 + 0xe8) as *mut u64);
  v6 = v7[2];
  v4 = v7;
  if v6 <= 0xffffffffffffffef && v6 & 8 == 0 {
    if v7[2] == v6 {
      v7[2] = v6 + 0x10;
      /* kuna: unstructured goto to label_101c1b9e8 */ panic!("kuna: unstructured goto to label_101c1b9e8");
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v7[2],0,a2,0xffffffff);
// label_101c1b9e8:
  v8 = v7[7];
  v2 = *(&mut v7[8] as *mut u8);
  v1 = &mut v7[2] as *mut u64;
  v6 = *v1;
  *v1 = v6 - 0x10;
  LORelease();
  if v6 & 0xfffffffffffffff2 != 0x12 { // branch-flip
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  else {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v1);
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  if v5 != 1 {
    return v2 as u64;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StatebEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v4);
  return v2 as u64;
}

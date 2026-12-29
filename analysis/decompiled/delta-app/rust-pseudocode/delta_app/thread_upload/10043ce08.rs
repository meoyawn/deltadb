// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_upload::ThreadUpload>::has_active_work
// Address: 0x10043ce08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8hsSsqM5tuH_9delta_app13thread_uploadNtB5_12ThreadUpload15has_active_work(mut a0: i64, mut a1: u64, mut a2: u64) -> u64
{
  let mut v1: *mut u64; // x0
  let mut v2: *mut *const (); // pc
  let mut v3: *mut i64; // stack - 0x30 | x19 | x8
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: u64; // tmp_ldxn | x11 | x8
  let mut v6: *mut i64; // stack - 0x30 | x19
  let mut v7: u64; // stack - 0x28 | x20
  let mut v8: i64; // stack - 0x28 | x20 | x8
  
  v6 = *((a0 + 0x1520) as *mut *mut i64);
  v5 = v6[2];
  if 0xfffffffffffffff0 <= v5 || v5 & 8 != 0 { // branch-flip
// label_10043ce30:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v6[2],0,a2,0xffffffff);
  }
  else {
    if v6[2] != v5 {
      /* kuna: unstructured goto to label_10043ce30 */ panic!("kuna: unstructured goto to label_10043ce30");
    }
    v6[2] = v5 + 0x10;
  }
  v7 = v6[0xe];
  v5 = v6[2];
  v6[2] = v5 - 0x10;
  LORelease();
  if v5 & 0xfffffffffffffff2 != 0x12 { // branch-flip
    v4 = *v6;
    *v6 = v4 + 1;
  }
  else {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(&mut v6[2]);
    v4 = *v6;
    *v6 = v4 + 1;
  }
  if v4 <= -1 {
    v2 = SoftwareBreakpoint(1,0x10043cf48) as *mut *const (); // jump-as-call
    return (*v2)();
  }
  v5 = v6[2];
  v3 = v6;
  if v5 <= 0xffffffffffffffef && v5 & 8 == 0 {
    if v6[2] == v5 {
      v6[2] = v5 + 0x10;
      /* kuna: unstructured goto to label_10043cecc */ panic!("kuna: unstructured goto to label_10043cecc");
    }
  }
  v8 = v7;
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v6[2],0,a2,0xffffffff);
// label_10043cecc:
  v8 = v6[0xe];
  v7 = v6[4];
  v1 = &mut v6[2] as *mut u64;
  v5 = *v1;
  *v1 = v5 - 0x10;
  LORelease();
  if v5 & 0xfffffffffffffff2 != 0x12 { // branch-flip
    v4 = *v3;
    *v3 = v4 + -1;
    LORelease();
  }
  else {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v1);
    v4 = *v3;
    *v3 = v4 + -1;
    LORelease();
  }
  if v4 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCs8hsSsqM5tuH_9delta_app13thread_upload17ThreadUploadStateEEE9drop_slowB2K_(&mut v3);
  }
  return (((v7 - 0xb) as u64) <= 4) as u64;
}

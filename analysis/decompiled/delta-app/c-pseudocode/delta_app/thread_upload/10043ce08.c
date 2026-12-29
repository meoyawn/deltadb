// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_upload::ThreadUpload>::has_active_work
// Address: 0x10043ce08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs0_NtCs8hsSsqM5tuH_9delta_app13thread_uploadNtB5_12ThreadUpload15has_active_work(long a0,unsigned long a1,unsigned long a2)
{
  unsigned long *v1; // x0
  void *v2; // pc
  long *v3; // stack - 0x30 | x19 | x8
  long v4; // tmp_ldxn | x8
  unsigned long v5; // tmp_ldxn | x11 | x8
  long *v6; // stack - 0x30 | x19
  unsigned long v7; // stack - 0x28 | x20
  long v8; // stack - 0x28 | x20 | x8
  
  v6 = *(long **)(a0 + 0x1520);
  v5 = v6[2];
  if (0xfffffffffffffff0 <= v5 || v5 & 8) { // branch-flip
label_10043ce30:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&v6[2],0,a2,0xffffffff);
  }
  else {
    if (v6[2] != v5) goto label_10043ce30;
    v6[2] = v5 + 0x10;
  }
  v7 = v6[0xe];
  v5 = v6[2];
  v6[2] = v5 - 0x10;
  LORelease();
  if ((v5 & 0xfffffffffffffff2) != 0x12) { // branch-flip
    v4 = *v6;
    *v6 = v4 + 1;
  }
  else {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(&v6[2]);
    v4 = *v6;
    *v6 = v4 + 1;
  }
  if (v4 <= -1) {
    v2 = (void *)SoftwareBreakpoint(1,0x10043cf48); // jump-as-call
    return (*v2)();
  }
  v5 = v6[2];
  v3 = v6;
  if (v5 <= 0xffffffffffffffef && !(v5 & 8)) {
    if (v6[2] == v5) {
      v6[2] = v5 + 0x10;
      goto label_10043cecc;
    }
  }
  v8 = v7;
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&v6[2],0,a2,0xffffffff);
label_10043cecc:
  v8 = v6[0xe];
  v7 = v6[4];
  v1 = (unsigned long *)&v6[2];
  v5 = *v1;
  *v1 = v5 - 0x10;
  LORelease();
  if ((v5 & 0xfffffffffffffff2) != 0x12) { // branch-flip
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
  if (v4 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCs8hsSsqM5tuH_9delta_app13thread_upload17ThreadUploadStateEEE9drop_slowB2K_(&v3);
  }
  return (unsigned long)(v7 - 0xbU) <= 4;
}

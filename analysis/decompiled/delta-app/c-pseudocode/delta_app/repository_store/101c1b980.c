// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::repository_store::RepositoryStore>::is_initialized
// Address: 0x101c1b980; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs1_NtCsf6Ugp14WWaS_9delta_app16repository_storeNtB5_15RepositoryStore14is_initialized(void *a0,unsigned long a1,unsigned long a2)
{
  unsigned long *v1; // x0
  unsigned char v2; // tmp
  void *v3; // pc
  long *v4; // stack - 0x30 | x20 | x8
  long v5; // tmp_ldxn | x8
  unsigned long v6; // tmp_ldxn | x11 | x8
  long *v7; // stack - 0x30 | x20
  long v8; // stack - 0x28 | x8
  
  v7 = ((long **)a0)[0x1c];
  v5 = *v7;
  *v7 = v5 + 1;
  if (v5 < 0) {
    v3 = (void *)SoftwareBreakpoint(1,0x101c1ba74); // jump-as-call
    return (*v3)();
  }
  v8 = ((unsigned long *)a0)[0x1d];
  v6 = v7[2];
  v4 = v7;
  if (v6 <= 0xffffffffffffffef && !(v6 & 8)) {
    if (v7[2] == v6) {
      v7[2] = v6 + 0x10;
      goto label_101c1b9e8;
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&v7[2],0,a2,0xffffffff);
label_101c1b9e8:
  v8 = v7[7];
  v2 = *(unsigned char *)&v7[8];
  v1 = (unsigned long *)&v7[2];
  v6 = *v1;
  *v1 = v6 - 0x10;
  LORelease();
  if ((v6 & 0xfffffffffffffff2) != 0x12) { // branch-flip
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
  if (v5 != 1)
    return v2;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StatebEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
  return v2;
}

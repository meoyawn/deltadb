// Generated c pseudocode; not original source.
// Address: 0x1062c4b08; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB3_19PersistenceRegistry7type_idNtNtB7_6client11ClientStateEB7_(unsigned long a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // ram 0x1099f7578 | tmp_ldxn | x8 | x9
  char *v2; // stack - 0x40
  char *v3; // sp | stack - 0x30 | x8
  long v4; // x0 | x19
  long v5; // x8
  long *v6; // x9
  long *v7; // x9
  unsigned long v8; // stack - 0x38
  void *v9; // stack - 0x28
  
  if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0,a2,0xffffffff);
  else {
    dat_1099f7578 += 0x10;
  }
  if (dat_1099f7590) {
    v4 = 0;
    v5 = dat_1099f7590 * 0x60;
    v6 = (long *)(dat_1099f7588 + 0x40);
    do {
      v7 = &v6[0xc];
      if (v6[1] == 0x6731e8c055586c05 && *v6 == 0x136809d435e9d531) goto label_1062c4bfc;
      v4 += 1;
      v5 -= 0x60;
      v6 = v7;
    } while (v5);
  }
  v2 = "deltadb::client::ClientStatedeltadb::history::StoredHistorybytes::bytes::Bytesdeltadb::repository::sync_server::RepositorySyncStoredeltadb::repository_store::legacy_import::RepositoryStoreDatadeltadb::client::repository::SqliteRepositorydeltadb::history::dag::HistoryDaginternal error: entered unreachable code";
  v8 = 0x1c;
  v9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  v3 = &v2;
  v4 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10943d04b,&v3,0x10994c960);
label_1062c4bfc:
  v1 = dat_1099f7578;
  dat_1099f7578 -= 0x10;
  LORelease();
  if ((v1 & 0xfffffffffffffff2) != 0x12)
    return v4;
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
  return v4;
}

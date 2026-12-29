// Generated c pseudocode; not original source.
// Address: 0x100820254; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend8transactCs8hsSsqM5tuH_9delta_app(char *a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // tmp
  unsigned long v2; // stack - 0x60 | x1
  unsigned long v3; // x1
  unsigned long v4; // x1
  unsigned long v5; // x1
  unsigned long v6; // x1
  unsigned long v7; // x1
  long *v8; // x23 | x8
  long v9; // x21 | x8
  long *v10; // x22 | x23
  long *v11; // x23
  unsigned long v12; // x21 | x26 | x8
  char v13; // wzr
  long v14; // d0 | tmp_ldxn | x8
  unsigned __int128 v15; // x1:x0
  unsigned long v16; // stack - 0x58 | x2
  
  v2 = a1;
  v16 = a2;
  v15 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection8transact(&a0[0x88],&v2,0x1095360a8);
  v5 = SUB168(v15,8);
  if (!SUB168(v15,0))
    return 0;
  if (*a0) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a0,v5,0xffffffff);
    v9 = *(long *)&a0[0x20];
    v5 = v6;
  }
  else {
    *a0 = '\x01';
    v9 = *(long *)&a0[0x20];
  }
  if (v9) {
    v10 = *(long **)&a0[8];
    v11 = &v10[1];
    v14 = *v10;
    v12 = CONCAT17(-(0 <= v14),CONCAT16(-('\0' <= (char)((unsigned long)v14 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v14 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v14 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v14 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v14 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v14 >> 8)),-('\0' <= (char)v14)))))))) & 0x8080808080808080;
    do {
      while (!v12) {
        v8 = &v11[1];
        v14 = *v11;
        v10 = &v10[-0x18];
        v12 = CONCAT17(-(0 <= v14),CONCAT16(-('\0' <= (char)((unsigned long)v14 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v14 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v14 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v14 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v14 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v14 >> 8)),-('\0' <= (char)v14)))))))) & 0x8080808080808080;
        v11 = v8;
      }
      v1 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v8 = (long *)v10[-(int)((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) * 3L + -1];
      v14 = *v8;
      *v8 = v14 + -1;
      LORelease();
      if (v14 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v10[-(int)((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) * 3L + -1]);
        v5 = v3;
      }
      v12 = v12 - 1 & v12;
      v9 -= 1;
    } while (v9);
    v12 = *(unsigned long *)&a0[0x10];
    if (v12) { // branch-flip
      _quirks_memset.memset(*(unsigned long *)&a0[8],0xff,v12 + 9);
      if (8 <= v12)
        v12 = (v12 + 1 >> 3) * 7;
      v5 = v4;
    }
    else {
      v12 = 0;
    }
    *(unsigned long *)&a0[0x18] = v12;
    a0[0x20] = '\0';
    a0[0x21] = '\0';
    a0[0x22] = '\0';
    a0[0x23] = '\0';
    a0[0x24] = '\0';
    a0[0x25] = '\0';
    a0[0x26] = '\0';
    a0[0x27] = '\0';
  }
  if (*a0 != '\x01') { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a0,0);
    v5 = v7;
    if (a0[0x38]) {
label_100820440:
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&a0[0x38],v5,0xffffffff);
      v9 = *(long *)&a0[0x58];
      goto label_100820394;
    }
    a0[0x38] = '\x01';
  }
  else {
    *a0 = v13;
    if (a0[0x38]) goto label_100820440;
    a0[0x38] = '\x01';
  }
  v9 = *(long *)&a0[0x58];
label_100820394:
  if (v9) {
    v12 = *(unsigned long *)&a0[0x48];
    if (v12) { // branch-flip
      _quirks_memset.memset(*(unsigned long *)&a0[0x40],0xff,v12 + 9);
      if (8 <= v12)
        v12 = (v12 + 1 >> 3) * 7;
    }
    else {
      v12 = 0;
    }
    *(unsigned long *)&a0[0x50] = v12;
    a0[0x58] = '\0';
    a0[0x59] = '\0';
    a0[0x5a] = '\0';
    a0[0x5b] = '\0';
    a0[0x5c] = '\0';
    a0[0x5d] = '\0';
    a0[0x5e] = '\0';
    a0[0x5f] = '\0';
  }
  a0 = &a0[0x38];
  if (*a0 != '\x01') // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a0,0);
  else {
    *a0 = v13;
  }
  return SUB168(v15,0);
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::remote::TestDeltaRemote>::remove_history_wide_connection_states
// Address: 0x10628ae10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote37remove_history_wide_connection_states(void *a0,unsigned long a1,unsigned long a2) // return-dupe
{
  char *v1; // x21
  long v2; // tmp
  unsigned long v3; // stack - 0x98 | x21
  char (*v4)[16]; // stack - 0x90 | x20 | x23
  unsigned long v5; // stack - 0xa0 | x1
  long v6; // stack - 0x98 | x21
  char *v7; // sp | stack - 0x60 | x8
  char v8 [16]; // q0 | stack - 0x80
  char v9 [16]; // q1 | stack - 0x70
  char (*v10)[16]; // stack - 0x90 | x20 | x23
  char (*v11)[16]; // x23
  char v12; // wzr
  char (*v13)[16]; // stack - 0x90 | x20 | x23
  long v14; // stack - 0x88 | x8
  unsigned long v15; // stack - 0x58 | x2 | x22
  long *v16; // stack - 0x50 | x8
  
  v6 = 0;
  v13 = (char (*)[16])0x1;
  v14 = 0;
  v1 = &((char *)a0)[0xf8];
  v5 = a1; // branch-flip
  if (*v1)
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0xf8,a1,0xffffffff);
  else {
    *v1 = '\x01';
  }
  v16 = &v6;
  v7 = &v5;
  v15 = a2;
  __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBT_5delta9ActorUuidENtNtBT_6remote30TestHistoryWideConnectionStateNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6retainNCNvMsb_B1X_NtB1X_15TestDeltaRemote37remove_history_wide_connection_states0EBT_((long)a0 + 0x100,&v7);
  if (*v1 != '\x01') { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0xf8,0);
    v3 = v6;
    v4 = v13;
  }
  else {
    *v1 = v12;
    v3 = v6;
    v4 = v13;
  }
  v6 = v3;
  v13 = v4;
  if (v14) {
    v2 = v14 * 2;
    v10 = v4;
    do {
      v11 = &v10[2];
      *(unsigned __int128 *)v8 = *v10;
      *(unsigned __int128 *)v9 = v10[1];
      v7 = NULL;
      __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote39broadcast_history_wide_connection_state(a0,v8,v9,&v7);
      v10 = v11;
    } while (v11 != &v4[v2]);
  }
  if (v3) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3 << 5,1);
    return;
  }
  return;
}

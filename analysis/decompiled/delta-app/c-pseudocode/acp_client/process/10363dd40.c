// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::process::ProcessHandle>::request_shutdown
// Address: 0x10363dd40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCslNuI3ivjBNK_10acp_client7processNtB4_13ProcessHandle16request_shutdown(long *a0,unsigned long a1) // return-dupe
{
  char *v1; // x0
  char v2; // tmp_ldwn | w8
  char v3 [16]; // q0 | ram 0x107eb5115 | ram 0x107eb511b
  long *v4; // stack - 0x48 | x21 | x8
  long v5; // tmp_ldxn | x8
  long v6; // x20
  long *v7; // stack - 0x48 | x21
  char v8; // wzr
  unsigned long *v9; // stack - 0x40 | x0
  unsigned long v10; // stack - 0x38
  
  v6 = *a0;
  if (*(char *)(v6 + 0x10)) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v6 + 0x10,a1,0xffffffff);
    v7 = *(long **)(v6 + 0x18);
    *(unsigned long *)(v6 + 0x18) = 0;
  }
  else {
    *(char *)(v6 + 0x10) = '\x01';
    v7 = *(long **)(v6 + 0x18);
    *(unsigned long *)(v6 + 0x18) = 0;
  }
  if (!v7) {
    v1 = (char *)(v6 + 0x10);
    if (*v1 == '\x01') {
      *v1 = v8;
      return;
    }
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0); // tail-call
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a,1);
  if (!v9)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1a); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *v9 = dat_107eb510b;
  v9[1] = CONCAT62(dat_107eb5115,dat_107eb5113);
  memcpy(&v3[6],&dat_107eb511b,10);
  memcpy(&v3,&dat_107eb5115,6);
  *(char (*)[16])((long)v9 + 10) = *(unsigned __int128 *)v3;
  v4 = (long *)0x1a;
  v10 = 0x1a;
  __RINvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_13ConnectionLog9push_textNtNtCshxvaOLs88l5_5alloc6string6StringEB7_(&a0[2],5,&v4);
  ((char *)v7)[0x42] = 1;
  LOAcquire();
  v2 = *(char *)&v7[4];
  *(char *)&v7[4] = '\x01';
  LORelease();
  v4 = v7;
  if (!v2) {
    v5 = v7[2];
    v7[2] = 0;
    *(char *)&v7[4] = v8;
    if (v5)
      (**(void **)(v5 + 8))(v7[3]);
  }
  LOAcquire();
  v2 = *(char *)&v7[7];
  *(char *)&v7[7] = '\x01';
  LORelease();
  if (v2) { // branch-flip
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  else {
    v5 = v7[5];
    v7[5] = 0;
    if (v5)
      (**(void **)(v5 + 0x18))(v7[6]);
    *(char *)&v7[7] = v8;
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  if (v5 != 1) { // branch-flip
    v2 = *(char *)(v6 + 0x10);
    if (v2 == '\x01')
      *(char *)(v6 + 0x10) = v8;
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InneruEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(&v4);
    v2 = *(char *)(v6 + 0x10);
    if (v2 == '\x01')
      *(char *)(v6 + 0x10) = v8;
  }
  if (v2 == '\x01')
    return;
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v6 + 0x10,0);
  return;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::connection_log::ConnectionLog>::subscribe
// Address: 0x10365cc40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog9subscribe(unsigned long a0,long *a1,unsigned long a2)
{
  char *v1; // x20
  long v2; // x19
  char v3; // wzr
  
  v2 = *a1;
  v1 = (char *)(v2 + 0x10);
  if (*v1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v2 + 0x10,a2,0xffffffff);
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateyE9subscribeCslNuI3ivjBNK_10acp_client(a0,v2 + 0x50,*(unsigned long *)(v2 + 0x60));
    if (*v1 == '\x01') {
      *v1 = v3;
      return;
    }
  }
  else {
    *v1 = '\x01';
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateyE9subscribeCslNuI3ivjBNK_10acp_client(v2 + 0x50,*(unsigned long *)(v2 + 0x60));
    if (*v1 == '\x01') {
      *v1 = v3;
      return;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2 + 0x10,0); // tail-call
  return;
}

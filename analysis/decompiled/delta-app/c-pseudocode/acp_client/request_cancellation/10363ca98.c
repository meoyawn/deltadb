// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::request_cancellation::QueuedRequestCancellation>::is_cancelled
// Address: 0x10363ca98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

char __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation12is_cancelled(long *a0,unsigned long a1)
{
  char *v1; // x20
  char v2; // w0 | w20
  long v3; // x19
  char v4; // wzr
  
  v3 = *a0;
  v1 = (char *)(v3 + 0x10);
  if (*v1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,a1,0xffffffff);
    v2 = *(char *)(v3 + 0x48);
    if (*v1 == '\x01') {
      *v1 = v4;
      return v2;
    }
  }
  else {
    *v1 = '\x01';
    v2 = *(char *)(v3 + 0x48);
    if (*v1 == '\x01') {
      *v1 = v4;
      return v2;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v3 + 0x10,0);
  return v2;
}

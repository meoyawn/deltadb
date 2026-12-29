// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::connection_log::ConnectionLog>::clear
// Address: 0x10365cb94; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog5clear(long *a0,unsigned long a1)
{
  long v1; // x1
  char *v2; // x0
  long v3; // x19
  char v4; // wzr
  
  v3 = *a0;
  if (*(char *)(v3 + 0x10)) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,a1,0xffffffff);
  else {
    *(char *)(v3 + 0x10) = '\x01';
  }
  __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeINtNtB9_4sync3ArcNtNtCslNuI3ivjBNK_10acp_client14connection_log9LogRecordEE8truncateB1q_(v3 + 0x18,0);
  *(unsigned long *)(v3 + 0x28) = 0;
  *(unsigned long *)(v3 + 0x68) = 0;
  v1 = *(long *)(v3 + 0x80) + 1;
  *(long *)(v3 + 0x80) = v1;
  if (__RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderyE4sendCslNuI3ivjBNK_10acp_client(v3 + 0x48,v1)) // branch-flip
    v2 = (char *)__RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: log retains its notification receiverinvalid keysessionIdACP log entry exceeds byte limitReady polled after completionUndefinedValue`Ready` polled after completionAbsPathAbsPathBufdescription() is deprecated; use Display",0x9f,0x1096f33c0);
  else {
    v2 = (char *)(v3 + 0x10);
    if (*v2 == '\x01') {
      *v2 = v4;
      return;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2,0); // tail-call
  return;
}

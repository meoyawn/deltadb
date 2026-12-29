// Generated c pseudocode; not original source.
// Address: 0x106286618; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext12record_delta(void *a0,unsigned long a1)
{
  long v1; // x10
  long v2; // x12 | x9
  bool v3; // tmp
  long v4; // tmp_ldxn | x12 | x8 | x9
  unsigned long v5; // x0
  long *v6; // x1 | x19 | x2
  
  v6 = NULL;
  if (*(long *)((long)a0 + 0x28))
    v6 = (long *)((long)a0 + 0x28);
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline12record_delta(((unsigned long *)a0)[1],a1,v6);
  v5 = ((unsigned long *)a0)[3];
  v6 = *(long **)(((long *)a0)[1] + 0x498);
  if (v6) {
    v4 = v6[5];
    do {
      if (v4 == 0x3fffffffffffffff) {
        v5 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("cannot clone `Sender` -- too many outstanding senders",0x35,0x109947180);
        (*(void *)SoftwareBreakpoint(1,0x1062866b0))(v5); // jump-as-call, return-dupe
        return;
      }
      v1 = v4 + 1;
      v2 = v6[5];
      v3 = v2 != v4;
      v4 = v2;
    } while (v3);
    v6[5] = v1;
    v4 = *v6;
    *v6 = v4 + 1;
    if (v4 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1062866b0))(v5);
      return;
    }
  }
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline9wake_sync(v5,v6); // tail-call
  return;
}

// Generated c pseudocode; not original source.
// Address: 0x1062866b0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext13next_delta_id(char (*a0)[16],void *a1)
{
  char *v1; // x21
  unsigned long v2; // x1
  long v3; // x20
  char v4; // wzr
  char v5 [16]; // q1
  
  __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext34stamp_serialized_version_if_needed();
  v3 = *(long *)(*((long **)a1)[2] + 0x538);
  v1 = (char *)(v3 + 0x10);
  if (*v1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,v2,0xffffffff);
  else {
    *v1 = '\x01';
  }
  v5 = *(char (*)[16])(v3 + 0x28);
  *a0 = *(char (*)[16])(v3 + 0x18);
  a0[1] = v5;
  *(long *)(v3 + 0x18) = *(long *)(v3 + 0x18) + 1;
  if (*v1 == '\x01') {
    *v1 = v4;
    return;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v3 + 0x10,0); // tail-call
  return;
}

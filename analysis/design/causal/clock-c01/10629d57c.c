// Generated c pseudocode; not original source.
// Address: 0x10629d57c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock4next(char (*a0)[16],long *a1,unsigned long a2)
{
  char *v1; // x20
  long v2; // x19
  char v3; // wzr
  char v4 [16]; // q1
  
  v2 = *a1;
  v1 = (char *)(v2 + 0x10);
  if (*v1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v2 + 0x10,a2,0xffffffff);
  else {
    *v1 = '\x01';
  }
  v4 = *(char (*)[16])(v2 + 0x28);
  *a0 = *(char (*)[16])(v2 + 0x18);
  a0[1] = v4;
  *(long *)(v2 + 0x18) = *(long *)(v2 + 0x18) + 1;
  if (*v1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2 + 0x10,0); // tail-call
    return;
  }
  *v1 = v3;
  return;
}

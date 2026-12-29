// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::delta::Clock>::actor_id
// Address: 0x10629d78c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock8actor_id(char (*a0)[16],long *a1,unsigned long a2)
{
  char *v1; // x20
  long v2; // x19
  char v3; // wzr
  
  v2 = *a1;
  v1 = (char *)(v2 + 0x10);
  if (*v1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v2 + 0x10,a2,0xffffffff);
  else {
    *v1 = '\x01';
  }
  *a0 = *(char (*)[16])(v2 + 0x20);
  *(unsigned long *)((long)*a0 + 0xd) = *(unsigned long *)(v2 + 0x2d);
  if (*v1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2 + 0x10,0); // tail-call
    return;
  }
  *v1 = v3;
  return;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::ErrorReport>::with_thread_version
// Address: 0x1038f2798; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport19with_thread_version(void *a0,void *a1,unsigned long *a2)
{
  unsigned long v1; // q0
  unsigned long v2; // d1
  unsigned long v3; // q1
  
  if ((((long *)a1)[4]) && (2 <= ((unsigned long *)a1)[9]))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)a1)[5],((unsigned long *)a1)[9] << 5,8);
  ((unsigned long *)a1)[4] = 1;
  v1 = a2[1];
  v2 = a2[2];
  v3 = a2[3];
  ((unsigned long *)a1)[5] = *a2;
  ((unsigned long *)a1)[6] = v1;
  ((unsigned long *)a1)[7] = v2;
  ((unsigned long *)a1)[8] = v3;
  ((unsigned long *)a1)[9] = a2[4];
  memcpy(a0,a1,0x130); // tail-call
  return;
}

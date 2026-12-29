// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::ThreadId>::from_replica
// Address: 0x10520bfe0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_Csd3o7nXBhynO_6threadNtB5_8ThreadId12from_replica(unsigned long *a0,void *a1)
{
  long v1; // x9
  unsigned long v2; // q0
  unsigned long v3; // d1
  unsigned long v4; // q1
  unsigned long v5; // d2
  unsigned long v6; // q2
  
  v1 = ((long *)a1)[0x130];
  if (*(unsigned long *)(v1 + 0x10) <= 0x7ffffffffffffffe) {
    v5 = *(unsigned long *)(v1 + 0x460);
    v6 = *(unsigned long *)(v1 + 0x468);
    v2 = *(unsigned long *)(v1 + 0xb0);
    v3 = *(unsigned long *)(v1 + 0xb8);
    v4 = *(unsigned long *)(v1 + 0xc0);
    *a0 = *(unsigned long *)(v1 + 0xa8);
    a0[1] = v2;
    a0[2] = v3;
    a0[3] = v4;
    a0[4] = v5;
    a0[5] = v6;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aac98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

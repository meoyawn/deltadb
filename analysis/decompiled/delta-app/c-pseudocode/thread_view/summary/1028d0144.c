// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::summary::soft_compaction_maximum_bytes
// Address: 0x1028d0144; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs8IpwkmZUuEM_11thread_view7summary29soft_compaction_maximum_bytes(unsigned long a0,unsigned long a1)
{
  long v1; // stack - 0x140 | x8
  long v2; // stack - 0x138 | x8
  unsigned long v3; // stack - 0x130 | x1
  unsigned long v4; // stack - 0x128 | x2
  unsigned long v5; // stack - 0x120 | x0
  char v6; // stack - 0xe8 | w20
  
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&v1);
  if (v1 != -1) {
    if (v1 == 3)
      (**(void **)(v2 + 0x20))(v5,v3,v4);
    if (v6) {
      if (0x1f400 <= a1)
        a1 = 0x1f400;
      return a1;
    }
  }
  if (0x10000 <= a1)
    a1 = 0x10000;
  return a1;
}

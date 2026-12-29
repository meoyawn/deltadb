// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::harness::effective_thread_runner
// Address: 0x102873f10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned int __RNvNtCs8IpwkmZUuEM_11thread_view7harness23effective_thread_runner(unsigned int a0,unsigned int a1)
{
  unsigned int v1; // w8 | w9
  
  v1 = 0;
  if ((a1 & 0xff) != 2)
    v1 = a1 >> 8 & 1;
  return a0 & v1;
}

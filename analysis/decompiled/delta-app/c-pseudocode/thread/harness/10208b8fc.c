// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::harness::AcpAgentId>::new::<&str>
// Address: 0x10208b8fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RINvMs0_NtCsd3o7nXBhynO_6thread7harnessNtB6_10AcpAgentId3newReECskBvt0J3yUNa_11acp_harness(void *a0,unsigned long a1)
{
  unsigned long *v1; // x0 | x21 | x22 | x8
  unsigned long *v2; // x0 | x22
  char v3 [16]; // x19 | x1:x0
  long v4; // x1 | x21
  
  *(unsigned __int128 *)v3 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1);
  v4 = SUB168(*(unsigned __int128 *)v3,8);
  v2 = SUB168(*(unsigned __int128 *)v3,0);
  v1 = v2;
  if (v4) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v2);
  }
  if (!v1)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v2,v4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *v1 = 1;
  v1[1] = 1;
  memcpy(&v1[2],a0,a1);
  *(unsigned long *)&v3[8] = a1;
  *(unsigned long *)v3 = (unsigned long)v1;
  return *(unsigned __int128 *)v3;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::blocks::CompactionBlock>::provider_id
// Address: 0x10522bb90; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMs_NtCsd3o7nXBhynO_6thread6blocksNtB4_15CompactionBlock11provider_id(unsigned long *a0,unsigned long a1)
{
  char v1 [16]; // x1
  void *v2; // pc
  long v3; // tmp_ldxn | x8
  long v4; // x8 | x9
  
  v4 = *a0 ^ 0x8000000000000000;
  if (0 <= (long)*a0)
    v4 = 3;
  if (v4 <= 2) {
    if (v4) { // branch-flip
      v3 = *(long *)a0[3];
      *(long *)a0[3] = v3 + 1;
      if (0 <= v3)
        return *(char (*)[16])&a0[3];
    }
    else {
      v3 = *(long *)a0[1];
      *(long *)a0[1] = v3 + 1;
      if (0 <= v3)
        return *(char (*)[16])&a0[1];
    }
    v2 = (void *)SoftwareBreakpoint(1,0x10522bbf8); // jump-as-call
    return (*v2)();
  }
  *(unsigned long *)&v1[8] = 0;
  *(unsigned long *)v1 = a1;
  return *(unsigned __int128 *)v1 << 0x40;
}

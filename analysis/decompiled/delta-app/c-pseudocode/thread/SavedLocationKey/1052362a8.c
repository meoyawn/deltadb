// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::SavedLocationKey>::as_bytes
// Address: 0x1052362a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMsh_Csd3o7nXBhynO_6threadNtB5_16SavedLocationKey8as_bytes(long *a0)
{
  unsigned long v1; // x1 | x10 | x8
  long *v2; // x0
  char v3 [16]; // x10 | x1:x0 | x8
  
  v1 = a0[1];
  v2 = (long *)*a0;
  if ((unsigned long)a0[2] <= 0xc) {
    v1 = a0[2];
    v2 = a0;
  }
  *(unsigned long *)&v3[8] = v1;
  *(unsigned long *)v3 = (unsigned long)v2;
  return *(unsigned __int128 *)v3;
}

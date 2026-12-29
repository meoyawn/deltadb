// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::repository::dag::RepositoryDeltaVersion>::iter
// Address: 0x105c3d1f4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB5_22RepositoryDeltaVersion4iter(unsigned long *a0)
{
  unsigned long v1; // x10 | x8
  unsigned long *v2; // x0 | x9
  char v3 [16]; // x1:x0
  
  v1 = a0[1];
  v2 = (unsigned long *)*a0;
  if ((unsigned long)a0[4] <= 1) {
    v1 = a0[4];
    v2 = a0;
  }
  *(unsigned long *)&v3[8] = (unsigned long)&v2[v1 * 4];
  *(unsigned long *)v3 = (unsigned long)v2;
  return *(unsigned __int128 *)v3;
}

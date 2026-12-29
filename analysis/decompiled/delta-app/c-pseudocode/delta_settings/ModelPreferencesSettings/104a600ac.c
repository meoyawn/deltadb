// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::ModelPreferencesSettings>::is_expanded
// Address: 0x104a600ac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMsb_Cse8sEpx4w0MC_14delta_settingsNtB5_24ModelPreferencesSettings11is_expanded(void *a0,void *a1,unsigned long a2)
{
  void *v1; // x0
  long v2; // x21
  unsigned long *v3; // x22
  
  if (!((long *)a0)[2])
    return 0;
  v2 = ((long *)a0)[2] * 0x18;
  v3 = (unsigned long *)(((long *)a0)[1] + 0x10);
  while ((*v3 != a2 || (v1 = (void *)v3[-1], memcmp(v1,a1,a2)))) {
    v3 = &v3[3];
    v2 -= 0x18;
    if (!v2)
      return 0;
  }
  return 1;
}

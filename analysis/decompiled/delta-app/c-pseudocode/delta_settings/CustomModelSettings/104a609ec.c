// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::CustomModelSettings>::supports_thinking
// Address: 0x104a609ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(void *a0)
{
  unsigned long *v1; // tmp
  long v2; // x12
  long v3; // x10
  long v4; // x11 | x12
  
  v3 = ((long *)a0)[4];
  v2 = ((long *)a0)[5] * 0x18;
  do {
    v4 = v2;
    if ((!v4) || (*(long *)(v3 + 0x10) != 3)) break;
    v1 = (unsigned long *)(v3 + 8);
    v3 += 0x18;
    v2 = v4 + -0x18;
  } while (*(short *)*v1 == 0x666f && *(char *)&((short *)*v1)[1] == 'f');
  return v4 != 0;
}

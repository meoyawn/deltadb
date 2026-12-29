// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::ModelContextWindow>::for_model
// Address: 0x102647874; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsn_Cs8IpwkmZUuEM_11thread_viewNtB5_18ModelContextWindow9for_model(unsigned long *a0,void *a1)
{
  unsigned int v1; // tmp
  unsigned long v2; // x13 | x9
  unsigned long v3; // x9
  unsigned long v4; // x11
  
  v3 = ((unsigned long *)a1)[0x23];
  v4 = ((unsigned long *)a1)[3];
  v2 = 0;
  if (v4 <= v3)
    v2 = v3 - v4;
  v1 = ((unsigned int *)a1)[4] & (unsigned int)(v4 && v4 < v3);
  if (!v1)
    v2 = v3;
  a0[1] = v4;
  a0[2] = v2;
  *a0 = v1;
  return;
}

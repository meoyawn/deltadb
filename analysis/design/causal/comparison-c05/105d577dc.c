// Generated c pseudocode; not original source.
// Address: 0x105d577dc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion13max_timestamp(unsigned long *a0)
{
  unsigned long v1; // x10 | x8
  unsigned long *v2; // x0 | x9
  
  v1 = a0[1];
  v2 = (unsigned long *)*a0;
  if ((unsigned long)a0[4] <= 1) {
    v1 = a0[4];
    v2 = a0;
  }
  if (v1 && &v2[v1 * 4 + -4])
    return v2[v1 * 4 + -4];
  return 0;
}

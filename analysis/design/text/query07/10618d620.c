// Generated c pseudocode; not original source.
// Address: 0x10618d620; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(unsigned long a0,unsigned long a1,long a2,unsigned long a3,unsigned long *a4)
{
  unsigned long v1; // x8 | x9
  unsigned long v2; // x1 | x3
  
  v2 = a1;
  if (a1 <= a0) {
    if (a2 != 1)
      return 1;
    v2 = a3;
    if (a3 <= a0)
      return 0;
  }
  v1 = v2 - a0;
  if (*a4 <= v2 - a0)
    v1 = *a4;
  *a4 = v1;
  return a1 <= a0;
}

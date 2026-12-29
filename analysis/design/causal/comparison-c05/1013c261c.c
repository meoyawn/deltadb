// Generated c pseudocode; not original source.
// Address: 0x1013c261c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvXsv_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7ActorIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(unsigned char *a0,unsigned char *a1)
{
  if (*a0 != *a1)
    return 0;
  if (*a0 & 1)
    return *(long *)&a0[1] == *(long *)&a1[1] && *(long *)&a0[9] == *(long *)&a1[9];
  return (*(long *)&a0[1] == *(long *)&a1[1] && *(long *)&a0[9] == *(long *)&a1[9]) && *(int *)&a0[0x11] == *(int *)&a1[0x11];
}

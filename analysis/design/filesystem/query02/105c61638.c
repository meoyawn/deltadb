// Generated c pseudocode; not original source.
// Address: 0x105c61638; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtB2_10EquivalentBq_E10equivalentBu_(long *a0,long *a1)
{
  if (((*(int *)&a0[4] == *(int *)&a1[4]) && (*a0 == *a1)) && (*(char *)&a0[1] == *(char *)&a1[1])) {
    if (*(char *)&a0[1])
      return *(long *)((long)a0 + 9) == *(long *)((long)a1 + 9) && *(long *)((long)a0 + 0x11) == *(long *)((long)a1 + 0x11);
    return (*(long *)((long)a0 + 9) == *(long *)((long)a1 + 9) && *(long *)((long)a0 + 0x11) == *(long *)((long)a1 + 0x11)) && *(int *)((long)a0 + 0x19) == *(int *)((long)a1 + 0x19);
  }
  return 0;
}

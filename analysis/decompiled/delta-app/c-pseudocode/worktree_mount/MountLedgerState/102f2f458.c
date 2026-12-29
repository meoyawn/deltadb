// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountLedgerState>::checkout_bindings
// Address: 0x102f2f458; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_Cs22YO9kUvf1T_14worktree_mountNtB5_16MountLedgerState17checkout_bindings(long *a0,struct_114 *a1,long a2,long a3)
{
  long *v1; // x9
  long v2; // x10
  long v3; // d0 | x9
  
  v1 = a1->field_0x0;
  v2 = a1->field_0x8;
  *a0 = (long)v1;
  v3 = *v1;
  a0[1] = CONCAT17(-(0 <= v3),CONCAT16(-('\0' <= (char)((unsigned long)v3 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v3 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v3 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v3 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v3 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v3 >> 8)),-('\0' <= (char)v3)))))))) & 0x8080808080808080;
  a0[2] = (long)&v1[1];
  v3 = a1->field_0x18;
  a0[3] = (long)v1 + v2 + 1;
  a0[4] = v3;
  a0[5] = a2;
  a0[6] = a3;
  return;
}

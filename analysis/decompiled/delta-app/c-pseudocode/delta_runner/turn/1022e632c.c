// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::turn::RepeatedToolTracker>::new
// Address: 0x1022e632c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs8_NtCs9gzNNEMJy83_12delta_runner4turnNtB5_19RepeatedToolTracker3new(void *a0)
{
  unsigned long v1; // q0 | ram 0x10961d148
  unsigned long v2; // d1 | ram 0x10961d150
  unsigned long v3; // q1 | ram 0x10961d158
  
  __RNvMs8_CsjRfj4QlNGuc_5toolsNtB5_15ToolEnvironment17worktree_versions();
  v3 = dat_10961d158;
  v2 = dat_10961d150;
  v1 = dat_10961d148;
  ((unsigned long *)a0)[6] = dat_10961d140;
  ((unsigned long *)a0)[7] = v1;
  ((unsigned long *)a0)[8] = v2;
  ((unsigned long *)a0)[9] = v3;
  ((unsigned long *)a0)[3] = 0xffffffffffffffff;
  return;
}

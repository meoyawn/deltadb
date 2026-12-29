// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::turn::RepeatedToolTracker>::new
// Address: 0x1022e632c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_NtCs9gzNNEMJy83_12delta_runner4turnNtB5_19RepeatedToolTracker3new(mut a0: *mut ())
{
  let mut v1: u64; // q0 | ram 0x10961d148
  let mut v2: u64; // d1 | ram 0x10961d150
  let mut v3: u64; // q1 | ram 0x10961d158
  
  __RNvMs8_CsjRfj4QlNGuc_5toolsNtB5_15ToolEnvironment17worktree_versions();
  v3 = dat_10961d158;
  v2 = dat_10961d150;
  v1 = dat_10961d148;
  *((a0 as i64 + 0x30) as *mut u64) = dat_10961d140;
  *((a0 as i64 + 0x38) as *mut u64) = v1;
  *((a0 as i64 + 0x40) as *mut u64) = v2;
  *((a0 as i64 + 0x48) as *mut u64) = v3;
  *((a0 as i64 + 0x18) as *mut u64) = 0xffffffffffffffff;
  return;
}

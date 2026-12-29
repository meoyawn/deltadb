// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::repository::dag::RepositoryDeltaVersion>::iter
// Address: 0x105c3d1f4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB5_22RepositoryDeltaVersion4iter(mut a0: *mut u64) -> [u8; 16]
{
  let mut v1: u64; // x10 | x8
  let mut v2: *mut u64; // x0 | x9
  let mut v3: [u8; 16]; // x1:x0
  
  v1 = a0[1];
  v2 = *a0 as *mut u64;
  if (a0[4] as u64) <= 1 {
    v1 = a0[4];
    v2 = a0;
  }
  v3._8_8_ = &mut v2[v1 * 4] as u64;
  v3._0_8_ = v2 as u64;
  return v3._0_16_;
}

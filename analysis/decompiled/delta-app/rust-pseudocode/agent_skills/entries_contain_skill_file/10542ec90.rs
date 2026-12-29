// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::entries_contain_skill_file
// Address: 0x10542ec90; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills26entries_contain_skill_file(mut a0: *mut (), mut a1: i64) -> u64
{
  let mut v1: *mut u64; // x20
  let mut v2: [u8; 16]; // x1:x0
  
  if a1 == 0 {
    return 0;
  }
  a1 *= 0x18;
  v1 = (a0 as i64 + 0x10) as *mut u64;
  loop {
    if v1[-2] == 0 {
      v2 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v1[-1] + 0x10,*v1);
      if (SUB168(v2,0) != core::ptr::null_mut__ && SUB168(v2,8) == 8 && (*SUB168(v2,0) == 0x646d2e4c4c494b53)) {
        return 1;
      }
    }
    v1 = &mut v1[3];
    a1 -= 0x18;
    if a1 == 0 {
      return 0;
    }
  }
}

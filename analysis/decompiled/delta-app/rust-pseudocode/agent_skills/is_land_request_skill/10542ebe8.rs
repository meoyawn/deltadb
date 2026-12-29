// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::is_land_request_skill
// Address: 0x10542ebe8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills21is_land_request_skill(mut a0: *mut ()) -> bool // return-dupe
{
  let mut v1: *mut i64; // x8
  
  v1 = *((a0 as i64 + 0x30) as *mut *mut i64);
  if *((a0 as i64 + 0x38) as *mut i64) != 0x11 { // branch-flip
    if *((a0 as i64 + 0x38) as *mut i64) != 0xb {
      return 0;
    }
    if *v1 != 0x6c2d70752d746573 || *((v1 as i64 + 3) as *mut i64) != 0x646e616c2d70752d {
      return 0;
    }
  }
  else if (*v1 != 0x6c2d65736f6f6863 || v1[1] != 0x6c696b732d646e61) || *(&mut v1[2] as *mut u8) != b'l' {
    return 0;
  }
  return *((a0 as i64 + 0x88) as *mut i64) == -0x8000000000000000;
}

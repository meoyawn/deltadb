// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::BuiltInProfile>::from_id
// Address: 0x104afbb20; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7from_id(mut a0: *mut u64, mut a1: i64) -> u64 // return-dupe x3
{
  let mut v1: u64; // tmp
  let mut v2: u32; // w8
  let mut v3: u64; // x8
  
  if a1 == 5 {
    v3 = (*(a0 as *mut [u8; 5]) as u64 & 0xff00ff00ff00ff00) >> 8 | (*(a0 as *mut [u8; 5]) as u64 & 0xff00ff00ff00ff) << 8;
    v1 = v3 & 0xffff0000ffff;
    v3 = v1 >> 0x10 | ((v3 & 0xffff0000ffff0000) >> 0x10 | v1 << 0x10) << 0x20;
    v2 = (v3 < 0x73636f7574000000) as u32;
    if 0x73636f7574000001 <= v3 {
      v2 = 0xffffffff;
    }
    if v2 != 0 {
      return 0xff;
    }
    return 1;
  }
  if a1 != 8 {
    if a1 != 6 {
      return 0xff;
    }
    v3 = (*(a0 as *mut [u8; 6]) as u64 & 0xff00ff00ff00ff00) >> 8 | (*(a0 as *mut [u8; 6]) as u64 & 0xff00ff00ff00ff) << 8;
    v1 = v3 & 0xffff0000ffff;
    v3 = v1 >> 0x10 | ((v3 & 0xffff0000ffff0000) >> 0x10 | v1 << 0x10) << 0x20;
    v2 = (v3 < 0x776f726b65720000) as u32;
    if 0x776f726b65720001 <= v3 {
      v2 = 0xffffffff;
    }
    if v2 != 0 {
      return 0xff;
    }
    return 0;
  }
  v3 = (*a0 & 0xff00ff00ff00ff00) >> 8 | (*a0 & 0xff00ff00ff00ff) << 8;
  v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
  v3 = v3 >> 0x20 | v3 << 0x20;
  v2 = (v3 < 0x7265766965776572) as u32;
  if 0x7265766965776573 <= v3 {
    v2 = 0xffffffff;
  }
  if v2 != 0 {
    return 0xff;
  }
  return 2;
}

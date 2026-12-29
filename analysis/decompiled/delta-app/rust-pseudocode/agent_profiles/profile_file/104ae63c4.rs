// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::profile_file::profile_id_from_file_name
// Address: 0x104ae63c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file25profile_id_from_file_name(mut a0: *mut u64, mut a1: i64, mut a2: u64)
{
  let mut v1: i64; // stack - 0x80 | x0
  let mut v2: i64; // stack - 0x70 | x8
  let mut v3: u8; // stack - 0x41 | stack - 0x68 | w8
  let mut v4: u64; // stack - 0x60 | x9
  let mut v5: *mut u8; // sp | stack - 0x40 | x8
  let mut v6: u64; // stack - 0x78 | x1
  let mut v7: u8; // stack - 0x68 | w8
  let mut v8: [u8; 7]; // stack - 0x67
  let mut v9: u64; // stack - 0x58 | x8
  let mut v10: u64; // stack - 0x50 | x10
  let mut v11: *mut *const (); // stack - 0x38
  let mut v12: *mut u8; // stack - 0x30 | x8
  let mut v13: *mut *const (); // stack - 0x28
  
  if ((4 <= a2 && (*((a1 + a2 + -4) as *mut i32) == 0x6c6d6f74 && a2 != 4)) && (*((a1 + a2 + -5) as *mut u8) == b'.')) {
    v1 = a1;
    v6 = a2;
    __RNvXs0_CshTRkAf01xzq_14agent_profilesNtB5_14AgentProfileIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v2,a1,a2 - 5);
    if v2 != 0 {
      *a0 = 0xffffffffffffffff;
      a0[1] = v2;
      a0[2] = CONCAT71(v8,v7);
      return;
    }
    v3 = v7;
    v11 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshTRkAf01xzq_14agent_profiles;
    v12 = &mut v3;
    v13 = __RNvXsm_CshTRkAf01xzq_14agent_profilesNtB5_16InvalidProfileIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v5 = &mut v1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4,0x1093eeffe,&mut v5);
    *a0 = v4;
    a0[1] = v9;
    a0[2] = v10;
    return;
  }
  *a0 = 0xfffffffffffffffe;
  return;
}

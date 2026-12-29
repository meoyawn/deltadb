// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::SkillLoadFailure>::skill_directory_name
// Address: 0x10542ef74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_CswNYa5su7Pa_12agent_skillsNtB5_16SkillLoadFailure20skill_directory_name(mut a0: *mut struct_19) -> *mut i64
{
  let mut v1: *mut i64; // stack - 0x40 | x0
  let mut v2: i64; // stack - 0x48 | x8
  let mut v3: i64; // stack - 0x38 | x0 | x1 | x20
  let mut v4: *mut i64; // stack - 0x40 | x0 | x19
  let mut v5: i64; // x1
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: *mut i64; // stack - 0x40 | x0 | x19
  let mut v8: i64; // stack - 0x38 | x20
  
  v3 = (*a0).field_0x10;
  v5 = (*a0).field_0x18;
  if (*a0).field_0x0 != 1 { // branch-flip
    if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_name(v3,v5) == 0 {
      return core::ptr::null_mut__;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v2);
    v4 = v7;
    if v2 == 1 {
      return core::ptr::null_mut__;
    }
    v6 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent((*a0).field_0x10,(*a0).field_0x18);
    if SUB168(v6,0) == 0 {
      return core::ptr::null_mut__;
    }
    if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_name(SUB168(v6,0),SUB168(v6,8)) == 0 {
      return core::ptr::null_mut__;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v2);
    v3 = v8;
    if v2 == 1 {
      return core::ptr::null_mut__;
    }
  }
  else {
    v6 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v3,v5);
    v3 = SUB168(v6,8);
    v4 = SUB168(v6,0);
    if v4 == core::ptr::null_mut__ {
      return core::ptr::null_mut__;
    }
    v6 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent((*a0).field_0x10,(*a0).field_0x18);
    if SUB168(v6,0) == 0 {
      return core::ptr::null_mut__;
    }
    v7 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(SUB168(v6,0),SUB168(v6,8)) as *mut i64;
    if v7 == core::ptr::null_mut__ {
      return core::ptr::null_mut__;
    }
  }
  if v3 != 8 {
    return core::ptr::null_mut__;
  }
  v1 = core::ptr::null_mut__;
  if *v4 == 0x646d2e4c4c494b53 {
    v1 = v7;
  }
  return v1;
}

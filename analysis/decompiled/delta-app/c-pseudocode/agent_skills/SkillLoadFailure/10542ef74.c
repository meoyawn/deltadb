// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::SkillLoadFailure>::skill_directory_name
// Address: 0x10542ef74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long * __RNvMs0_CswNYa5su7Pa_12agent_skillsNtB5_16SkillLoadFailure20skill_directory_name(struct_19 *a0)
{
  long *v1; // stack - 0x40 | x0
  long v2; // stack - 0x48 | x8
  long v3; // stack - 0x38 | x0 | x1 | x20
  long *v4; // stack - 0x40 | x0 | x19
  long v5; // x1
  unsigned __int128 v6; // x1:x0
  long *v7; // stack - 0x40 | x0 | x19
  long v8; // stack - 0x38 | x20
  
  v3 = a0->field_0x10;
  v5 = a0->field_0x18;
  if (a0->field_0x0 != 1) { // branch-flip
    if (!__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_name(v3,v5))
      return NULL;
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v2);
    v4 = v7;
    if (v2 == 1)
      return NULL;
    v6 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(a0->field_0x10,a0->field_0x18);
    if (!SUB168(v6,0))
      return NULL;
    if (!__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_name(SUB168(v6,0),SUB168(v6,8)))
      return NULL;
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v2);
    v3 = v8;
    if (v2 == 1)
      return NULL;
  }
  else {
    v6 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v3,v5);
    v3 = SUB168(v6,8);
    v4 = SUB168(v6,0);
    if (!v4)
      return NULL;
    v6 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a0->field_0x10,a0->field_0x18);
    if (!SUB168(v6,0))
      return NULL;
    v7 = (long *)__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(SUB168(v6,0),SUB168(v6,8));
    if (!v7)
      return NULL;
  }
  if (v3 != 8)
    return NULL;
  v1 = NULL;
  if (*v4 == 0x646d2e4c4c494b53)
    v1 = v7;
  return v1;
}

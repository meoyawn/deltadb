// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::skill_file_path_for_directory
// Address: 0x10542ed2c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills29skill_file_path_for_directory(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: *mut *mut u8; // stack - 0x48 | x22
  let mut v2: *mut *const (); // stack - 0x40 | x2 | x20
  let mut v3: *mut *mut u8; // stack - 0x48 | x22 | x8
  let mut v4: *mut u8; // stack - 0x58
  let mut v5: *mut *const (); // stack - 0x40 | x0 | x2 | x20 | x21 | x3
  let mut v6: u64; // stack - 0x50
  let mut v7: *mut *const (); // stack - 0x40 | x2 | x20
  let mut v8: i64; // stack - 0x38 | x3
  
  v4 = _SKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_;
  v6 = 8;
  __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(&mut v3,_SKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_,8,0,0x1098b9ec8);
  v2 = v7;
  v1 = v3;
  v5 = v7;
  if v3 != 0xfffffffffffffffe as *mut *mut u8 {
    if v3 == 0xffffffffffffffff as *mut *mut u8 {
      if v7 != core::ptr::null_mut__ {
        __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath4join(a0,a1,a2,v7,v8); // tail-call
        return;
      }
      /* kuna: unstructured goto to label_10542edb8 */ panic!("kuna: unstructured goto to label_10542edb8");
    }
    v3 = &mut v4;
    v7 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCswNYa5su7Pa_12agent_skills;
    v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(&mut v3) as i64;
    if v1 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
    }
  }
  v8 = v5 as i64;
// label_10542edb8:
  *a0 = 0xffffffffffffffff;
  a0[1] = v8;
  return;
}

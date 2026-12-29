// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::initialize_mount_tables
// Address: 0x102f2e9b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount23initialize_mount_tables(mut a0: u64) -> i64
{
  let mut v1: i64; // tmp
  let mut v2: i32; // stack - 0x4c | w22
  let mut v3: *mut *const (); // stack - 0x48 | x19
  let mut v4: i64; // stack - 0x50 | w22 | w8 | x0 | x21 | x8
  let mut v5: u32; // stack - 0x4c | stack - 0x54 | w8
  let mut v6: i64; // x0
  let mut v7: u64; // x22
  let mut v8: *mut *const (); // stack - 0x48 | x19
  let mut v9: u64; // stack - 0x40
  let mut v10: *mut *const (); // stack - 0x38
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v4,a0);
  v3 = v8;
  v1 = v4 as i64;
  if v4 != core::ptr::null_mut__ {
    v7 = *((v8 as i64 + 0x38) as *mut u64);
    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v4,v4,v7,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
    if v4 as i32 != 1 {
      v5 = v4._4_4_;
      if 4 <= v4._4_4_ { // branch-flip
        v4 = &mut v5;
        v8 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v9 = 0x107e6aaa4;
        v10 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&mut v4);
      }
      else {
        v6 = __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12ensure_table(v1,v3);
        if v6 == 0 {
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v4,v1,v7,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
          if v4 as i32 == 1 {
            return v8 as i64;
          }
          v2 = v4._4_4_;
          v6 = __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables(v1,v3);
          if v6 == 0 {
            if v2 != 0 {
              return 0;
            }
            v6 = __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import6import(a0);
            if v6 == 0 {
              __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v4,a0);
              if v4 != core::ptr::null_mut__ {
                return __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v4,v8,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d,3); // tail-call
              }
              return v8 as i64;
            }
          }
        }
      }
      return v6;
    }
  }
  return v8 as i64;
}

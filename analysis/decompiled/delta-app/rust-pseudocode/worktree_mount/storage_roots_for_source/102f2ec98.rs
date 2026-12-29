// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::storage_roots_for_source
// Address: 0x102f2ec98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount24storage_roots_for_source(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: *mut u8, mut a4: u64, mut a5: u64, mut a6: u32)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x58 | x1:x0
  let mut v2: u64; // stack - 0x98 | x20
  let mut v3: *mut u8; // stack - 0x88 | x1 | x20 | x8
  let mut v4: *mut u8; // d0 | stack - 0x70 | stack - 0x78 | x21 | x22 | x8
  let mut v5: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0 | x0 | x20 | x21
  let mut v6: *mut u8; // stack - 0xb8 | x21
  let mut v7: u64; // q1 | stack - 0x58
  let mut v8: *mut (); // x0
  let mut v9: *mut (); // stack - 0x68 | stack - 0x80 | stack - 0xb0 | x0 | x20 | x21
  let mut v10: u64; // x0
  let mut v11: *mut u8; // stack - 0x70 | stack - 0x88 | stack - 0xb8 | x1 | x20 | x21
  let mut v12: *mut u8; // stack - 0x60 | stack - 0x78 | stack - 0xa8 | x22
  let mut v13: u64; // stack - 0xa0 | x21 | x23
  let mut v14: *mut (); // stack - 0xb0 | x20
  let mut v15: *mut u8; // stack - 0xa8 | x22
  let mut v16: *mut u8; // stack - 0x78 | stack - 0x90 | x8
  let mut v17: *mut (); // stack - 0x80 | x0 | x21 | x22
  let mut v18: *mut u8; // stack - 0x68 | stack - 0x78 | x1 | x22
  let mut v19: *mut (); // q0 | stack - 0x68 | x0 | x20 | x22
  let mut v20: *mut u8; // d1 | stack - 0x60 | stack - 0x78 | x22
  let mut v21: [u8; 16]; // q0 | stack - 0x50
  
  if a6 & 1 != 0 { // branch-flip
    if *a3 & 1 != 0 {
      __RNvCs1aoB3gXmycE_4dirs8home_dir(&mut v3);
      v11 = v3;
      if v3 == 0xffffffffffffffff as *mut u8 {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
        v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(_failed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x2d,&mut v4);
        *a0 = 0xffffffffffffffff;
        a0[1] = v10;
        return;
      }
      v12 = v18;
      v9 = v17;
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v4,v17,v18);
      if v4 == core::ptr::null_mut__ {
        if v11 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1);
        }
        v3 = _the_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________;
        v17 = 0x2a as *mut ();
        v18 = v19;
        v4 = 0xffffffffffffffff as *mut u8;
        v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs22YO9kUvf1T_14worktree_mount(&mut v3,&mut v4);
        *a0 = 0xffffffffffffffff;
        a0[1] = v10;
        return;
      }
      if 0 <= (v12 as i64) {
        if v12 != core::ptr::null_mut__ { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v13 = 1;
          v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1) as *mut ();
          if v8 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102f2ecf8 */ panic!("kuna: unstructured goto to label_102f2ecf8");
          }
          v4 = v12;
          v19 = v8;
          memcpy(v8,v9,v12 as u64);
          v20 = v12;
        }
        else {
          v4 = core::ptr::null_mut__;
          v19 = 0x1 as *mut ();
          v20 = core::ptr::null_mut__;
        }
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v3,v9,v12,__deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v7,v17,v18,_clonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
        v1._8_8_ = v7;
        v1._0_8_ = v20 as u64;
        *a0 = v4 as u64;
        a0[1] = v19 as u64;
        *(&mut a0[2] as *mut [u8; 16]) = v1._0_16_;
        *(&mut a0[4] as *mut [u8; 16]) = v21._0_16_;
        *(&mut a0[6] as *mut u8) = 1;
        if v3 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v3,1);
        }
        if v11 == core::ptr::null_mut__ {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1); // return-dupe
        return;
      }
      v13 = 0;
// label_102f2ecf8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,v12);
      /* kuna: unstructured goto to label_102f2ed04 */ panic!("kuna: unstructured goto to label_102f2ed04");
    }
    __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client27managed_git_repository_root(&mut v4);
    v9 = v19;
    if v4 == 0xffffffffffffffff as *mut u8 {
      /* kuna: unstructured goto to label_102f2ee08 */ panic!("kuna: unstructured goto to label_102f2ee08");
    }
    v11 = v4;
    v12 = v20;
  }
  else {
// label_102f2ed04:
    v1._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name(a4,a5);
    if ((SUB168(v1._0_16_,0) != core::ptr::null_mut__ && (SUB168(v1._0_16_,8) == 4)) && (*SUB168(v1._0_16_,0) == 0x7469672e)) {
      v1._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(a4,a5);
      if (SUB168(v1._0_16_,0) != 0 && (__RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&mut v3,SUB168(v1._0_16_,0),SUB168(v1._0_16_,8)), v3 != 0xffffffffffffffff as *mut u8)) {
        v5._8_8_ = v17 as u64;
        v5._0_8_ = v3 as u64;
        v16 = v18;
      }
      else {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
        v5._8_8_ = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount(_git_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x27,&mut v4);
        v5._0_8_ = 0xffffffffffffffff;
      }
    }
    else {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(v5,a4,a5);
    }
    v13 = v5._0_8_;
    v2 = v5._8_8_;
    v9 = v5._8_8_ as *mut ();
    if v5._0_8_ == -1 {
// label_102f2ee08:
      *a0 = 0xffffffffffffffff;
      a0[1] = v9 as u64;
      return;
    }
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v6,v5._8_8_,v16,__deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
    if v13 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v13,1);
    }
    v9 = v14;
    v11 = v6;
    v12 = v15;
  }
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v4,v9,v12,_worktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,9);
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v7,v9,v12,_clonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,6);
  *a0 = v4 as u64;
  a0[1] = v19 as u64;
  a0[2] = v20 as u64;
  a0[3] = v7;
  *(&mut a0[4] as *mut [u8; 16]) = v21._0_16_;
  *(&mut a0[6] as *mut u8) = 0;
  if v11 == core::ptr::null_mut__ {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1);
  return;
}

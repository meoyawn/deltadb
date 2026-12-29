// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::managed_mount_relative_path
// Address: 0x102f2f114; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount27managed_mount_relative_path(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64)
{
  let mut v1: u64; // d0 | stack - 0x68
  let mut v2: i64; // stack - 0x50 | x0 | x1
  let mut v3: i64; // stack - 0x38 | x0
  let mut v4: i64; // stack - 0x50 | x0
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: u64; // q0 | stack - 0x60
  let mut v7: u64; // stack - 0x58 | x8
  let mut v8: u64; // stack - 0x48 | x20
  let mut v9: u64; // stack - 0x40 | x2
  
  v1 = 0;
  v6 = 1;
  v7 = 0;
  v5 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name();
  if SUB168(v5,0) != 0 { // branch-flip
    v4 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v1,SUB168(v5,0),SUB168(v5,8));
    if v4 == 0 {
      __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(&mut v2,a3,a4);
      v3 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v1,v8,v9);
      if v3 == 0 {
        if 1 <= v2 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2,1);
        }
        *a0 = v1;
        a0[1] = v6;
        a0[2] = v7;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&mut v3,0x10967f9b0,0x10967f850); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v4 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_allocation_directory_has_a_nameallocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x1f,0x10967f8a8);
  }
  v2 = v4;
  v3 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_allocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x29,&mut v2,0x10967f9b0,0x10967f8c0);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&mut v3,0x10967f9b0,0x10967f850);
}

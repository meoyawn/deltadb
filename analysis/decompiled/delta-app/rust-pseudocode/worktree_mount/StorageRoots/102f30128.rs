// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::StorageRoots>::namespace_paths
// Address: 0x102f30128; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_Cs22YO9kUvf1T_14worktree_mountNtB4_12StorageRoots15namespace_paths(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut struct_3) // return-dupe x2
{
  let mut v1: u64; // x24
  let mut v2: u64; // x22
  let mut v3: [u8; 16]; // q1 | stack - 0x98 | stack - 0xa0
  let mut v4: [u8; 16]; // q0 | stack - 0x88 | stack - 0x90
  let mut v5: i64; // stack - 0xa0 | x20
  let mut v6: u64; // stack - 0x98 | x21
  let mut v7: u64; // stack - 0x90 | x23
  let mut v8: i64; // stack - 0xa0 | x20
  let mut v9: u64; // stack - 0x88
  let mut v10: u64; // d1 | stack - 0x70
  let mut v11: i64; // stack - 0x58 | x0
  let mut v12: u64; // stack - 0x98 | x21
  let mut v13: u64; // stack - 0x90 | x23
  let mut v14: u64; // d0 | stack - 0x80
  let mut v15: u64; // q0 | stack - 0x78
  let mut v16: u64; // q1 | stack - 0x68
  let mut v17: u64; // stack - 0x60 | x8
  
  if *((a1 as i64 + 0x30) as *mut u8) == 0x1 {
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    return;
  }
  v8 = 0;
  v12 = 1;
  v13 = 0;
  v11 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v8,(*a2).field_0x0 + 0x10,(*a2).field_0x8);
  v5 = v8;
  if v11 == 0 {
    v7 = v13;
    v6 = v12;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&mut v8,*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64),v12,v13);
    v1 = *((a1 as i64 + 0x20) as *mut u64);
    v2 = *((a1 as i64 + 0x28) as *mut u64);
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&mut v9,v1,v2,v6,v7);
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&mut v10,v1,v2,v6,v7);
    *(a0[2] as *mut u64) = v14;
    *(&mut a0[2][8] as *mut u64) = v15;
    *(a0[3] as *mut u64) = v10;
    *(&mut a0[3][8] as *mut u64) = v16;
    *(a0[4] as *mut u64) = v17;
    v3._8_8_ = v12;
    v3._0_8_ = v8;
    v4._8_8_ = v9;
    v4._0_8_ = v13;
    *a0 = v3._0_16_;
    a0[1] = v4._0_16_;
    if v5 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_namespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x28,&mut v11,0x10967f9b0,0x10967f938); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

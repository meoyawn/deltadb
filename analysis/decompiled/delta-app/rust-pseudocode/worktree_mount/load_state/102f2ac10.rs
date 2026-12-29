// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::load_state
// Address: 0x102f2ac10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount10load_state(mut a0: *mut i64, mut a1: u64)
{
  let mut v1: i64; // tmp
  let mut v2: *mut *const (); // stack - 0xd8 | x22
  let mut v3: i64; // stack - 0x58 | stack - 0xd0 | x23
  let mut v4: i64; // stack - 0x68 | stack - 0xe0 | w8 | x21 | x8 | x9
  let mut v5: *mut *const (); // stack - 0xd8 | x0 | x22 | x8
  let mut v6: [u8; 8]; // stack - 0x50
  let mut v7: i64; // stack - 0x64 | stack - 0x68 | x8
  let mut v8: i64; // x9
  let mut v9: i64; // d0 | stack - 0x58 | stack - 0xa0 | stack - 0xd0 | x23
  let mut v10: *mut *const (); // q0 | stack - 0x50 | stack - 0x98 | stack - 0xc8 | x8
  let mut v11: i64; // d1 | stack - 0x90 | stack - 0xc0 | x10
  let mut v12: i64; // q1 | stack - 0x88 | stack - 0xb8
  let mut v13: i64; // d0 | d1 | stack - 0x80 | stack - 0xb0
  let mut v14: i64; // q0 | q1 | stack - 0x78 | stack - 0xa8
  let mut v15: *mut *const (); // stack - 0x60 | stack - 0xd8 | x8
  let mut v16: i64; // stack - 0x48 | stack - 0xc0 | x10
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&mut v4);
  v1 = v4 as i64;
  if v4 == core::ptr::null_mut__ {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5);
    __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load(a0,a1);
    return;
  }
  v2 = v5;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v4,v4,v5,_worktree_mount_schema_version_deltafailed_to_determine_the_Runner_home_directorythe_Runner_home_directory_must_be_absoluteclonesworktreesINSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x1d);
  if v4 as i32 != 1 { // branch-flip
    v7 = CONCAT44(v7._4_4_,v4._4_4_);
    if 4 <= v4._4_4_ { // branch-flip
      v4 = &mut v7;
      v5 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
      v9 = 0x107e6aaa4;
      v10 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
      a0[1] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&mut v4);
    }
    else {
      (**(&mut v2[0x18] as *mut *mut *const ()))(&mut v4,v1,0x107e6a6fe,0x6b,8,0);
      v3 = v9;
      if v4 != 0xffffffffffffffff as *mut i64 {
        v16 = v11;
        v7 = v4 as i64;
        v15 = v5;
        v8 = *(v10 as *mut i64);
        *(v10 as *mut i64) = v8 + -1;
        if v8 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v6);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v7);
        if v7 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v7 * 0x28,8);
        }
        if v3 != 0 { // branch-flip
          __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state(v1,v2);
        }
        else {
          __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load(&mut v4,a1);
        }
        if v4 != core::ptr::null_mut__ {
          *a0 = v4 as i64;
          a0[1] = v5 as i64;
          a0[2] = v9;
          a0[3] = v10 as i64;
          a0[4] = v11;
          a0[5] = v12;
          a0[6] = v13;
          a0[7] = v14;
          return;
        }
      }
      a0[1] = v5 as i64;
    }
  }
  else {
    a0[1] = v5 as i64;
  }
  *a0 = 0;
  return;
}

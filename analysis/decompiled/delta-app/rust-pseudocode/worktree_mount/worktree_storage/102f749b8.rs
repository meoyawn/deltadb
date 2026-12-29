// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::worktree_storage::initialize_worktree_storage
// Address: 0x102f749b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage27initialize_worktree_storage(mut a0: u64, mut a1: u64) -> *mut i64
{
  let mut v1: [u8; 16]; // q1 | stack - 0x128 | stack - 0x12f | stack - 0x130 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b7 | stack - 0x1b8
  let mut v2: [u8; 16]; // q1 | stack - 0x128 | stack - 0x12f | stack - 0x130 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b7 | stack - 0x1b8
  let mut v3: *mut i64; // stack - 0x1c8 | x22
  let mut v4: i64; // stack - 0xa7 | x10
  let mut v5: [u8; 16]; // q0 | stack - 0x124 | stack - 0x128 | stack - 0x138 | stack - 0x1b8 | stack - 0x1f0 | stack - 0xb0 | x1:x0 | x9
  let mut v6: [u8; 8]; // q0 | stack - 0x128 | stack - 0x250 | x9
  let mut v7: i64; // stack - 0x9f | x9
  let mut v8: [u8; 16]; // q1 | stack - 0x128 | stack - 0x94
  let mut v9: [u8; 12]; // tmp
  let mut v10: u32; // stack - 0x1c4 | w22
  let mut v11: u8; // stack - 0x138 | w8
  let mut v12: [u8; 7]; // stack - 0x137 | stack - 0xa7
  let mut v13: u8; // stack - 0x128 | stack - 0x98
  let mut v14: u32; // stack - 0x124 | stack - 0x94 | w11
  let mut v15: u8; // stack - 0x140 | stack - 0x188 | w8
  let mut v16: i32; // stack - 0x1c8 | w8
  let mut v17: i64; // d0 | stack - 0x220 | stack - 0x260 | w8 | x8
  let mut v18: u8; // stack - 0x1f0 | w8
  let mut v19: [u8; 16]; // q0 | stack - 0x230 | stack - 0x270
  let mut v20: [u8; 16]; // q0 | stack - 0x230 | stack - 0x90 | x0 | x1 | x24 | x28
  let mut v21: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x1e8 | stack - 0x1f8 | stack - 0x208 | stack - 0x210 | x19 | x22 | x23 | x26 | x28 | x8
  let mut v22: u8; // stack - 0x128 | stack - 0x1b0
  let mut v23: *mut i64; // stack - 0xb0 | x22 | x24 | x28
  let mut v24: [u8; 16]; // q0 | stack - 0x1ec | stack - 0x230 | stack - 0x270 | stack - 0x90
  let mut v25: *mut i64; // stack - 0x124 | stack - 0x248 | w9 | x8
  let mut v26: u8; // stack - 0x100 | stack - 0x140 | stack - 0x188
  let mut v27: u8; // stack - 0x150 | stack - 0xc8
  let mut v28: u8; // stack - 0x120 | stack - 0x1a8
  let mut v29: bool; // tmpzr | zr
  let mut v30: *mut i64; // x0 | x19 | x24
  let mut v31: *mut i64; // stack - 0x140 | stack - 0x1c8 | stack - 0x1f8 | stack - 0x228 | stack - 0x230 | stack - 0x258 | stack - 0x288 | stack - 0xb0 | x0 | x1 | x10 | x19 | x22 | x23 | x24 | x26 | x27 | x8
  let mut v32: *mut i64; // stack - 0x1c0 | stack - 0x1e8 | stack - 0x208 | stack - 0x210 | stack - 0x218 | stack - 0x278 | stack - 0x288 | x0 | x10 | x19 | x22 | x23 | x26 | x28 | x8 | x9
  let mut v33: *mut i64; // stack - 0x1e8 | stack - 0xb0 | x0 | x23 | x24 | x28
  let mut v34: i64; // d0 | stack - 0x140 | stack - 0x1f0 | stack - 0x250 | stack - 0x90 | x1 | x27 | x28 | x8 | x9
  let mut v35: *mut *const (); // pc | stack - 0x278 | x22 | x27 | x9
  let mut v36: i64; // x0 | x20 | x9
  let mut v37: u64; // stack - 0x138 | x11
  let mut v38: i64; // stack - 0x128 | stack - 0x280 | x19 | x25 | x9
  let mut v39: *mut i64; // stack - 0x1f8 | stack - 0x208 | stack - 0x218 | stack - 0x228 | stack - 0x278 | stack - 0x288 | x10 | x22 | x23 | x26 | x27 | x28 | x8 | x9
  let mut v40: *mut [u8; 16]; // x25
  let mut v41: u64; // d1 | stack - 0xa0
  let mut v42: *mut i64; // q0 | stack - 0x228 | stack - 0x230 | stack - 0x258 | x19 | x24
  let mut v43: u64; // stack - 0x240 | x9
  let mut v44: i64; // stack - 0x220 | stack - 0x260 | x8
  let mut v45: *mut i64; // stack - 0x218 | stack - 0x278 | stack - 0x288 | x10 | x22 | x23 | x9
  let mut v46: i64; // d1 | stack - 0x1c8 | stack - 0x200 | x8
  let mut v47: *mut i64; // q1 | stack - 0x1d0 | stack - 0x1f8 | x22 | x26
  let mut v48: u8; // stack - 0x1ef
  let mut v49: u16; // stack - 0x1ee
  let mut v50: u32; // stack - 0x1ec
  let mut v51: *mut i64; // stack - 0x1e8 | x23
  let mut v52: u32; // stack - 0x1e0
  let mut v53: u32; // stack - 0x1dc
  let mut v54: u32; // stack - 0x1d8
  let mut v55: u32; // stack - 0x1d4 | stack - 0x244 | w9
  let mut v56: *mut i64; // q1 | stack - 0x1d0 | stack - 0x1f8
  let mut v57: u32; // stack - 0x1c4 | w22
  let mut v58: u8; // stack - 0x138 | stack - 0x1c0 | w11 | w8
  let mut v59: [u8; 7]; // stack - 0x137 | stack - 0x1bf
  let mut v60: u8; // stack - 0x130 | stack - 0x1b8
  let mut v61: [u8; 7]; // stack - 0x12f | stack - 0x1b7
  let mut v62: [u8; 7]; // stack - 0x1af
  let mut v63: [u8; 7]; // stack - 0x11f | stack - 0x1a7
  let mut v64: u8; // stack - 0x118 | stack - 0x1a0
  let mut v65: [u8; 7]; // stack - 0x117 | stack - 0x19f
  let mut v66: u8; // stack - 0x110 | stack - 0x198
  let mut v67: [u8; 7]; // stack - 0x10f | stack - 0x197
  let mut v68: u8; // stack - 0x108 | stack - 0x190
  let mut v69: [u8; 7]; // stack - 0x107 | stack - 0x18f
  let mut v70: [u8; 7]; // stack - 0x187 | stack - 0xff
  let mut v71: u8; // stack - 0x138 | stack - 0x180 | stack - 0xf8
  let mut v72: [u8; 7]; // stack - 0x137 | stack - 0x17f | stack - 0xf7
  let mut v73: u8; // stack - 0x178 | stack - 0xf0
  let mut v74: [u8; 7]; // stack - 0x177 | stack - 0xef
  let mut v75: u8; // stack - 0x170 | stack - 0xe8
  let mut v76: [u8; 7]; // stack - 0x16f | stack - 0xe7
  let mut v77: u8; // stack - 0x168 | stack - 0xe0
  let mut v78: [u8; 7]; // stack - 0x167 | stack - 0xdf
  let mut v79: u8; // stack - 0x160 | stack - 0xd8
  let mut v80: [u8; 7]; // stack - 0x15f | stack - 0xd7
  let mut v81: u8; // stack - 0x158 | stack - 0xd0
  let mut v82: [u8; 7]; // stack - 0x157 | stack - 0xcf
  let mut v83: [u8; 7]; // stack - 0x14f | stack - 0xc7
  let mut v84: u64; // q0 | stack - 0x148 | stack - 0xc0
  let mut v85: u8; // stack - 0x13f | w8
  let mut v86: [u8; 6]; // stack - 0x13e
  let mut v87: u8; // stack - 0x138 | stack - 0x180 | stack - 0x1c0 | w11 | w8
  let mut v88: [u8; 7]; // stack - 0x137 | stack - 0x17f | stack - 0x1bf | stack - 0xa7
  let mut v89: u8; // stack - 0x130 | stack - 0x1b8 | stack - 0xa0 | stack - 0xa8
  let mut v90: [u8; 7]; // stack - 0x12f | stack - 0x1b7 | stack - 0x9f | stack - 0xa7
  let mut v91: u32; // stack - 0x128 | stack - 0x98
  let mut v92: u32; // stack - 0x124 | stack - 0x94 | w11
  let mut v93: u8; // stack - 0x120 | stack - 0x1a8 | stack - 0x1b0
  let mut v94: [u8; 7]; // stack - 0x11f | stack - 0x1a7 | stack - 0x1af
  let mut v95: u8; // stack - 0x118 | stack - 0x1a0
  let mut v96: [u8; 7]; // stack - 0x117 | stack - 0x19f
  let mut v97: u8; // stack - 0x110 | stack - 0x198
  let mut v98: [u8; 7]; // stack - 0x10f | stack - 0x197
  let mut v99: u8; // stack - 0x108 | stack - 0x190
  let mut v100: [u8; 7]; // stack - 0x107 | stack - 0x18f
  let mut v101: u8; // stack - 0x100 | stack - 0x188
  let mut v102: [u8; 7]; // stack - 0x187 | stack - 0xff
  let mut v103: u8; // stack - 0x180 | stack - 0xf8
  let mut v104: [u8; 7]; // stack - 0x17f | stack - 0xf7
  let mut v105: u8; // stack - 0x178 | stack - 0xf0
  let mut v106: [u8; 7]; // stack - 0x177 | stack - 0xef
  let mut v107: u8; // stack - 0x170 | stack - 0xe8
  let mut v108: [u8; 7]; // stack - 0x16f | stack - 0xe7
  let mut v109: u8; // stack - 0x168 | stack - 0xe0
  let mut v110: [u8; 7]; // stack - 0x167 | stack - 0xdf
  let mut v111: u8; // stack - 0x160 | stack - 0xd8
  let mut v112: [u8; 7]; // stack - 0x15f | stack - 0xd7
  let mut v113: u8; // stack - 0x158 | stack - 0xd0
  let mut v114: [u8; 7]; // stack - 0x157 | stack - 0xcf
  let mut v115: u8; // stack - 0xc8
  let mut v116: [u8; 7]; // stack - 0xc7
  let mut v117: u64; // q0 | stack - 0xc0
  let mut v118: u8; // stack - 0x130 | stack - 0x138 | stack - 0xa8 | w8
  let mut v119: [u8; 7]; // stack - 0x12f | stack - 0x137 | stack - 0xa7
  let mut v120: u8; // stack - 0x130 | stack - 0xa0
  let mut v121: [u8; 7]; // stack - 0x12f | stack - 0x9f
  let mut v122: u32; // stack - 0x128 | stack - 0x98
  let mut v123: u32; // stack - 0x124 | stack - 0x94 | w11
  let mut v124: u64; // stack - 0x80
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&mut v15);
  v36 = CONCAT62(v86,CONCAT11(v85,v15));
  if v36 == 0 {
    return CONCAT71(v88,v87) as *mut i64;
  }
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v16,v36,CONCAT71(v88,v87) as *mut i64,_worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x1d);
  if v16 == 1 {
    return CONCAT71(v59,v58) as *mut i64;
  }
  v10 = v57;
  v30 = __RNvCs22YO9kUvf1T_14worktree_mount23initialize_mount_tables(a0) as *mut i64;
  if v30 != core::ptr::null_mut__ {
    return v30;
  }
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v15,a0);
  v36 = CONCAT62(v86,CONCAT11(v85,v15));
  v30 = CONCAT71(v88,v87) as *mut i64;
  if v36 == 0 {
    return v30;
  }
  v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables(v36,v30) as *mut i64;
  if v31 != core::ptr::null_mut__ {
    return v31;
  }
  if 3 <= v10 { // branch-flip
    v38 = v30[7];
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14);
    if v15 & 1 == 0 {
      if v85 & 1 == 0 {
        __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
        if v15 == 1 {
          return CONCAT71(v88,v87) as *mut i64;
        }
        if v85 & 1 == 0 {
          __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
          if v15 == 1 {
            return CONCAT71(v88,v87) as *mut i64;
          }
          if v85 != 1 {
            return core::ptr::null_mut__;
          }
        }
      }
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_legacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x53) as *mut i64; // tail-call
    }
  }
  else {
    v38 = v30[7];
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
    if v15 & 1 == 0 {
      if v85 == 1 {
        (*(v30[4] as *mut *const ()))(&mut v15,v36,_SELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x4f,8,0);
        v46 = CONCAT62(v86,CONCAT11(v85,v15));
        v21._8_8_ = CONCAT71(v88,v87) as *mut i64;
        if v46 == -1 {
          return v21._8_8_;
        }
        v34 = CONCAT71(v90,v89);
        v5._8_4_ = v91;
        v5._0_8_ = v34;
        v5._12_4_ = v92;
        v62 = SUB167(v5._0_16_,9);
        v22 = v91 as u8;
        v61 = v90;
        v60 = v89;
        v63 = v94;
        v28 = v93;
        v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
        v16 = v46 as i32;
        v59 = v88;
        v58 = v87;
        v31 = &mut v21._8_8_[v34 * 5];
        v21._0_8_ = v21._8_8_ as u64;
        v47 = v31;
        if v34 != 0 {
          v40 = (&mut v17 as u64 | 4) as *mut [u8; 16];
          v32 = v21._8_8_;
          loop {
            v39 = &mut v32[5];
            v34 = *v32;
            v5._0_16_ = *(&mut v32[1] as *mut [u8; 16]);
            v41 = *(*(&mut v32[3] as *mut [u8; 12]) as *mut u64);
            v9 = *(&mut v32[3] as *mut [u8; 12]);
            v119 = SUB167(v5._0_16_,9);
            v118 = SUB161(v5._0_16_,8);
            v23 = SUB168(v5._0_16_,0);
            v121 = ((v41 as u64) >> 8) as [u8; 7];
            v120 = v41 as u8;
            v123 = ((v32[4] as u64) >> 0x20) as u32;
            v122 = v32[4] as u32;
            if v34 == -1 {
              /* kuna: unstructured goto to label_102f74da0 */ panic!("kuna: unstructured goto to label_102f74da0");
            }
            v86 = ((v34 as u64) >> 0x10) as [u8; 6];
            v85 = ((v34 as u64) >> 8) as u8;
            v15 = v34 as u8;
            v8._12_4_ = v123;
            v8._0_12_ = v9;
            v88 = SUB167(v5._0_16_,1);
            v87 = SUB161(v5._0_16_,0);
            v94 = SUB167(v8._0_16_,9);
            v93 = SUB121(v9,8);
            v92 = SUB124(v9,4);
            v91 = SUB124(v9,0);
            v89 = v118;
            v90 = v119;
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v18,&mut v15,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if v34 == -1 {
              /* kuna: unstructured goto to label_102f74d60 */ panic!("kuna: unstructured goto to label_102f74d60");
            }
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v17,v51,CONCAT44(v53,v52));
            if v17 as i32 != -1 {
// label_102f75790:
              v21._8_8_ = v39;
              v24._0_16_ = *v40;
              v54 = SUB164(v6._0_16_,8);
              v53 = SUB164(v6._0_16_,4);
              v52 = SUB164(v24._0_16_,0xc);
              v51 = SUB168(v24._0_16_,4);
              v50 = SUB164(v24._0_16_,0);
              v55 = v25._4_4_;
              v49 = ((v17 as u64) >> 0x10) as u16;
              v48 = ((v17 as u64) >> 8) as u8;
              v18 = v17 as u8;
              v32 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsghpBqRFaYSg_4uuid5error5ErrorE4fromCs22YO9kUvf1T_14worktree_mount(&mut v18) as *mut i64;
// label_102f757dc:
              if v34 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              }
              /* kuna: unstructured goto to label_102f74d64 */ panic!("kuna: unstructured goto to label_102f74d64");
            }
            v19._0_16_ = *v40;
            v24._0_16_ = v19._0_16_;
            if v34 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
            }
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v18,&mut v15,0x107e6ba9c as *mut u8,0xd);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if v34 == -1 {
              /* kuna: unstructured goto to label_102f74d60 */ panic!("kuna: unstructured goto to label_102f74d60");
            }
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v17,v51,CONCAT44(v53,v52));
            if v17 as i32 != -1 {
              /* kuna: unstructured goto to label_102f75790 */ panic!("kuna: unstructured goto to label_102f75790");
            }
            v24._0_16_ = *v40;
            v20._0_16_ = v24._0_16_;
            if v34 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
            }
            v32 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,v19,v20) as *mut i64;
            if v32 != core::ptr::null_mut__ {
// label_102f74d60:
              v21._8_8_ = v39;
// label_102f74d64:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v15);
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v21);
              v36 = *(CONCAT71(v62,v22) as *mut i64) + -1;
              *(CONCAT71(v62,v22) as *mut i64) = v36;
              if v36 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v22);
                return v32;
              }
              return v32;
            }
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs22YO9kUvf1T_14worktree_mount(&mut v18,&mut v15,_cloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x11);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if v34 == -2 {
              /* kuna: unstructured goto to label_102f74d60 */ panic!("kuna: unstructured goto to label_102f74d60");
            }
            if v34 != -1 {
              __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v18,v51,CONCAT44(v53,v52));
              if v18 != 0x1 { // branch-flip
                v32 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity(v36,v30,v19,CONCAT44(v53,v52),CONCAT44(v55,v54)) as *mut i64;
                if v32 == core::ptr::null_mut__ {
                  if v34 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  }
                  /* kuna: unstructured goto to label_102f74bc8 */ panic!("kuna: unstructured goto to label_102f74bc8");
                }
                v21._8_8_ = v39;
              }
              else {
                v21._8_8_ = v39;
                v32 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorE4fromCs22YO9kUvf1T_14worktree_mount(v48) as *mut i64;
              }
              /* kuna: unstructured goto to label_102f757dc */ panic!("kuna: unstructured goto to label_102f757dc");
            }
// label_102f74bc8:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v15);
            v32 = v39;
            if !(v39 != v31) {
              break;
            }
          }
          v39 = v31;
// label_102f74da0:
          v21._8_8_ = v39;
        }
        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v21);
        v34 = *(CONCAT71(v62,v22) as *mut i64) + -1;
        *(CONCAT71(v62,v22) as *mut i64) = v34;
        if v34 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v22);
        }
      }
      __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
      if v15 & 1 == 0 {
        if v85 == 1 {
          v35 = v30[4] as *mut *const ();
          (*v35)(&mut v15,v36,_SELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x7d,8,0);
          v17 = CONCAT62(v86,CONCAT11(v85,v15));
          v31 = CONCAT71(v88,v87) as *mut i64;
          if v17 == -1 {
            return v31;
          }
          v34 = CONCAT71(v90,v89);
          v6._8_4_ = v91;
          v6._0_8_ = v34;
          v25._4_4_ = v92;
          v43 = CONCAT71(v94,v93);
          v32 = &mut v31[v34 * 5];
          v24._8_8_ = v31 as u64;
          v24._0_8_ = v31 as u64;
          v42 = v31;
          v44 = v17;
          v45 = v32;
          if v34 != 0 {
            loop {
              v39 = &mut v31[5];
              v34 = *v31;
              v21._0_16_ = *(&mut v31[1] as *mut [u8; 16]);
              v46 = v31[3];
              v47 = v31[4] as *mut i64;
              if v34 == -1 {
                /* kuna: unstructured goto to label_102f7512c */ panic!("kuna: unstructured goto to label_102f7512c");
              }
              v50 = ((v34 as u64) >> 0x20) as u32;
              v49 = ((v34 as u64) >> 0x10) as u16;
              v48 = ((v34 as u64) >> 8) as u8;
              v18 = v34 as u8;
              v53 = SUB164(v21._0_16_,0xc);
              v52 = SUB164(v21._0_16_,8);
              v51 = SUB168(v21._0_16_,0);
              v55 = ((v46 as u64) >> 0x20) as u32;
              v54 = v46 as u32;
              v56 = v47;
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v18,0x107e6bb43 as *mut u8,5);
              v33 = v23;
              v31 = CONCAT71(v119,v118) as *mut i64;
              if v23 == 0xffffffffffffffff as *mut i64 {
// label_102f75788:
                v24._8_8_ = v39 as u64;
                /* kuna: unstructured goto to label_102f7585c */ panic!("kuna: unstructured goto to label_102f7585c");
              }
              __RNvYNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22StoredRetainedWorktreeNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&mut v15,v31,CONCAT71(v121,v120));
              v3 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
              if v87 == 2 {
                v24._8_8_ = v39 as u64;
                v30 = v31;
                /* kuna: unstructured goto to label_102f75714 */ panic!("kuna: unstructured goto to label_102f75714");
              }
              v26 = v101;
              v69 = v100;
              v71 = v103;
              v70 = v102;
              v73 = v105;
              v72 = v104;
              v75 = v107;
              v74 = v106;
              v77 = v109;
              v76 = v108;
              v78 = v110;
              v80 = v112;
              v79 = v111;
              v82 = v114;
              v81 = v113;
              v60 = v89;
              v59 = v88;
              v22 = v91 as u8;
              v61 = v90;
              v62 = CONCAT43(v92,v91._1_3_);
              v28 = v93;
              v64 = v95;
              v63 = v94;
              v68 = v99;
              v67 = v98;
              v66 = v97;
              v65 = v96;
              v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
              v16 = v3 as i32;
              v58 = v87;
              if v33 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v33,1);
              }
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v18,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
              v34 = CONCAT62(v86,CONCAT11(v85,v15));
              v33 = CONCAT71(v88,v87) as *mut i64;
              v31 = v33;
              if v34 == -1 {
// label_102f756dc:
                v24._8_8_ = v39 as u64;
                /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
              }
              v88 = v72;
              v87 = v71;
              v86 = ((v70 as [u8; 7]) >> 8) as [u8; 6];
              v85 = v70 as u8;
              v15 = v26;
              if (CONCAT71(v90,v89) != 0x10 || (*v33 != CONCAT62(v86,CONCAT71(v70,v26) as i16) || v33[1] != CONCAT71(v72,v71))) {
                v24._8_8_ = v39 as u64;
                if v34 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1); // crossjump-dupe
                }
                /* kuna: unstructured goto to label_102f758fc */ panic!("kuna: unstructured goto to label_102f758fc");
              }
              if v34 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              }
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v20,&mut v18,_timeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xb);
              v34 = v20._0_8_;
              v33 = v20._8_8_ as *mut i64;
              v31 = v20._8_8_ as *mut i64;
              if v20._0_8_ == -1 {
                /* kuna: unstructured goto to label_102f756dc */ panic!("kuna: unstructured goto to label_102f756dc");
              }
              __RNvYNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs22YO9kUvf1T_14worktree_mount(&mut v15,v20._8_8_,v124);
              v12 = v88;
              v11 = v87;
              v31 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
              if v87 == 2 {
                v24._8_8_ = v39 as u64;
                if v34 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                }
                /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
              }
              v14 = v92;
              v13 = v91 as u8;
              v7 = CONCAT17(v91 as u8,v90);
              v4 = CONCAT17(v89,v88);
              v10 = (v91 as u32) >> 8;
              v123 = v92;
              v118 = v87;
              v122 = v91;
              v121 = v90;
              v120 = v89;
              v119 = v88;
              v1._1_7_ = v61;
              v1[0] = v60;
              v1[8] = v22;
              v1._9_7_ = v62;
              v88 = v59;
              v87 = v58;
              v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
              v85 = ((v16 as u32) >> 8) as u8;
              v15 = v16 as u8;
              v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
              v91 = SUB164(v1._0_16_,8);
              v23 = v31;
              if (CONCAT62(v86,v16 as i16) as *mut i64 != v31 || (v11 != v58)) {
                v24._8_8_ = v39 as u64;
                v89 = v60;
                v90 = v61;
                if v34 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                }
// label_102f758fc:
                v31 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_retained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x2d) as *mut i64;
                /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
              }
              if v11 & 1 != 0 { // branch-flip
                v29 = v4 == CONCAT17(v60,v59) && v7 == CONCAT17(v22,v61);
              }
              else {
                v123._0_1_ = v14 as u8;
                v29 = 0;
                if CONCAT17(v89,v12) == CONCAT17(v60,v59) && CONCAT17(v13,v90) == CONCAT17(v22,v61) {
                  v29 = CONCAT13(v123 as u8,v10 as [u8; 3]) == v62 as i32;
                }
              }
              v89 = v60;
              v90 = v61;
              v123 = v14;
              if v34 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              }
              if !v29 {
                v24._8_8_ = v39 as u64;
                /* kuna: unstructured goto to label_102f758fc */ panic!("kuna: unstructured goto to label_102f758fc");
              }
              v102 = v70;
              v101 = v26;
              v104 = v72;
              v103 = v71;
              v106 = v74;
              v105 = v73;
              v108 = v76;
              v107 = v75;
              v110 = v78;
              v109 = v77;
              v112 = v80;
              v111 = v79;
              v114 = v82;
              v113 = v81;
              v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
              v85 = ((v16 as u32) >> 8) as u8;
              v15 = v16 as u8;
              v88 = v59;
              v87 = v58;
              v90 = v61;
              v89 = v60;
              v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
              v91 = CONCAT71(v62,v22) as u32;
              v96 = v65;
              v95 = v64;
              v94 = v63;
              v93 = v28;
              v100 = v69;
              v99 = v68;
              v98 = v67;
              v97 = v66;
              v5._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxECs22YO9kUvf1T_14worktree_mount(&mut v18,_last_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xc);
              v31 = SUB168(v5._0_16_,8);
              if SUB168(v5._0_16_,0) & 1 != 0 {
                /* kuna: unstructured goto to label_102f756dc */ panic!("kuna: unstructured goto to label_102f756dc");
              }
              v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency(v36,v35,v30[8],&mut v15,v31) as *mut i64;
              if v31 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_102f75788 */ panic!("kuna: unstructured goto to label_102f75788");
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v18);
              v31 = v39;
              if !(v39 != v32) {
                break;
              }
            }
            v39 = v32;
// label_102f7512c:
            v24._8_8_ = v39 as u64;
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
          v34 = *v25;
          *v25 = v34 + -1;
          if v34 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
          }
          v5._0_16_ = (*(v30[8] as *mut *const ()))(v36,_DROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x21,8,0);
          if SUB168(v5._0_16_,0) == 1 {
            return SUB168(v5._0_16_,8);
          }
        }
        __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x16);
        if v15 & 1 == 0 {
          if v85 == 1 {
            v5._0_16_ = (*(v30[8] as *mut *const ()))(v36,_DROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x21,8,0);
            if SUB168(v5._0_16_,0) & 1 != 0 {
              return SUB168(v5._0_16_,8);
            }
          }
          __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&mut v15,v36,*((v38 + 0x18) as *mut u64),_app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT_history_id__state__last_used_at__repository_id__cloud_worktree_id_n_____________FROM_app_worktrees_WHERE_state_IS_NOT_NULL_ORDER_BY_history_idworktree_residency_requires_migration__open_the_database_for_writing_with_this_version_of_DeltaSELECT_cloud_worktree_id_FROM_app_worktrees_WHERE_history_id____worktree_history_is_not_retained_or_mountedcloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x14);
          if v15 & 1 == 0 {
            if v85 == 1 {
              v35 = v30[4] as *mut *const ();
              (*v35)(&mut v15,v36,_SELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x73,8,0);
              v17 = CONCAT62(v86,CONCAT11(v85,v15));
              v31 = CONCAT71(v88,v87) as *mut i64;
              if v17 == -1 {
                return v31;
              }
              v34 = CONCAT71(v90,v89);
              v6._8_4_ = v91;
              v6._0_8_ = v34;
              v25._4_4_ = v92;
              v43 = CONCAT71(v94,v93);
              v32 = &mut v31[v34 * 5];
              v24._8_8_ = v31 as u64;
              v24._0_8_ = v31 as u64;
              v42 = v31;
              v44 = v17;
              v45 = v32;
              if v34 != 0 {
                loop {
                  v39 = &mut v31[5];
                  v34 = *v31;
                  v21._0_16_ = *(&mut v31[1] as *mut [u8; 16]);
                  v46 = v31[3];
                  v47 = v31[4] as *mut i64;
                  if v34 == -1 {
                    /* kuna: unstructured goto to label_102f755b8 */ panic!("kuna: unstructured goto to label_102f755b8");
                  }
                  v50 = ((v34 as u64) >> 0x20) as u32;
                  v49 = ((v34 as u64) >> 0x10) as u16;
                  v48 = ((v34 as u64) >> 8) as u8;
                  v18 = v34 as u8;
                  v53 = SUB164(v21._0_16_,0xc);
                  v52 = SUB164(v21._0_16_,8);
                  v51 = SUB168(v21._0_16_,0);
                  v55 = ((v46 as u64) >> 0x20) as u32;
                  v54 = v46 as u32;
                  v56 = v47;
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v18,0x107e6bb43 as *mut u8,5);
                  v33 = v23;
                  v31 = CONCAT71(v119,v118) as *mut i64;
                  if v23 == 0xffffffffffffffff as *mut i64 {
// label_102f75898:
                    v24._8_8_ = v39 as u64;
                    /* kuna: unstructured goto to label_102f7585c */ panic!("kuna: unstructured goto to label_102f7585c");
                  }
                  __RNvYNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage19LegacyRegistryEntryNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&mut v15,v31,CONCAT71(v121,v120));
                  v3 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
                  if v87 == 2 {
                    v24._8_8_ = v39 as u64;
                    v30 = v31;
// label_102f75714:
                    v31 = v3;
                    if v33 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v33,1);
                    }
                    /* kuna: unstructured goto to label_102f7585c */ panic!("kuna: unstructured goto to label_102f7585c");
                  }
                  v73 = v105;
                  v72 = v104;
                  v75 = v107;
                  v74 = v106;
                  v77 = v109;
                  v76 = v108;
                  v79 = v111;
                  v78 = v110;
                  v81 = v113;
                  v80 = v112;
                  v82 = v114;
                  v83 = v116;
                  v27 = v115;
                  v84 = v117;
                  v60 = v89;
                  v59 = v88;
                  v22 = v91 as u8;
                  v61 = v90;
                  v62 = CONCAT43(v92,v91._1_3_);
                  v28 = v93;
                  v64 = v95;
                  v63 = v94;
                  v66 = v97;
                  v65 = v96;
                  v68 = v99;
                  v67 = v98;
                  v71 = v103;
                  v70 = v102;
                  v26 = v101;
                  v69 = v100;
                  v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
                  v16 = v3 as i32;
                  v58 = v87;
                  if v33 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v33,1);
                  }
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v18,_history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,10);
                  v34 = CONCAT62(v86,CONCAT11(v85,v15));
                  v33 = CONCAT71(v88,v87) as *mut i64;
                  v31 = v33;
                  if v34 == -1 {
                    /* kuna: unstructured goto to label_102f7584c */ panic!("kuna: unstructured goto to label_102f7584c");
                  }
                  v88 = v72;
                  v87 = v71;
                  v86 = ((v70 as [u8; 7]) >> 8) as [u8; 6];
                  v85 = v70 as u8;
                  v15 = v26;
                  if (CONCAT71(v90,v89) != 0x10 || (*v33 != CONCAT62(v86,CONCAT71(v70,v26) as i16) || v33[1] != CONCAT71(v72,v71))) {
                    v24._8_8_ = v39 as u64;
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1); // crossjump-dupe
                    }
                    /* kuna: unstructured goto to label_102f75970 */ panic!("kuna: unstructured goto to label_102f75970");
                  }
                  if v34 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  }
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v20,&mut v18,_timeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0xb);
                  v34 = v20._0_8_;
                  v33 = v20._8_8_ as *mut i64;
                  v31 = v20._8_8_ as *mut i64;
                  if v20._0_8_ == -1 {
                    /* kuna: unstructured goto to label_102f7584c */ panic!("kuna: unstructured goto to label_102f7584c");
                  }
                  __RNvYNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs22YO9kUvf1T_14worktree_mount(&mut v15,v20._8_8_,v124);
                  v12 = v88;
                  v11 = v87;
                  v31 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
                  if v87 == 2 {
                    v24._8_8_ = v39 as u64;
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    }
                    /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
                  }
                  v14 = v92;
                  v13 = v91 as u8;
                  v7 = CONCAT17(v91 as u8,v90);
                  v4 = CONCAT17(v89,v88);
                  v10 = (v91 as u32) >> 8;
                  v123 = v92;
                  v118 = v87;
                  v122 = v91;
                  v121 = v90;
                  v120 = v89;
                  v119 = v88;
                  v2._1_7_ = v61;
                  v2[0] = v60;
                  v2[8] = v22;
                  v2._9_7_ = v62;
                  v88 = v59;
                  v87 = v58;
                  v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
                  v85 = ((v16 as u32) >> 8) as u8;
                  v15 = v16 as u8;
                  v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
                  v91 = SUB164(v2._0_16_,8);
                  v23 = v31;
                  if (CONCAT62(v86,v16 as i16) as *mut i64 != v31 || (v11 != v58)) {
                    v24._8_8_ = v39 as u64;
                    v89 = v60;
                    v90 = v61;
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    }
// label_102f75970:
                    v31 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_legacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x2b) as *mut i64;
// label_102f75854:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBG_8worktree8WorktreeEECs22YO9kUvf1T_14worktree_mount(&mut v16);
// label_102f7585c:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v18);
                    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
                    v36 = *v25;
                    *v25 = v36 + -1;
                    if v36 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
                      return v31;
                    }
                    return v31;
                  }
                  if v11 & 1 != 0 { // branch-flip
                    v29 = v4 == CONCAT17(v60,v59) && v7 == CONCAT17(v22,v61);
                  }
                  else {
                    v123._0_1_ = v14 as u8;
                    v29 = 0;
                    if CONCAT17(v89,v12) == CONCAT17(v60,v59) && CONCAT17(v13,v90) == CONCAT17(v22,v61) {
                      v29 = CONCAT13(v123 as u8,v10 as [u8; 3]) == v62 as i32;
                    }
                  }
                  v89 = v60;
                  v90 = v61;
                  v123 = v14;
                  if v34 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  }
                  if !v29 {
                    v24._8_8_ = v39 as u64;
                    /* kuna: unstructured goto to label_102f75970 */ panic!("kuna: unstructured goto to label_102f75970");
                  }
                  v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,&mut v26,&mut v27) as *mut i64;
                  if v31 != core::ptr::null_mut__ {
// label_102f7584c:
                    v24._8_8_ = v39 as u64;
                    /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
                  }
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v18,_cloud_worktree_idUPDATE_app_worktrees_SET_cloud_worktree_id_____WHERE_history_id____worktree_history_already_has_another_Cloud_identitySELECT_history_id_FROM_app_worktrees_WHERE_history_id_____AND_state_IS_NOT_NULLCREATE_TABLE_IF_NOT_EXISTS_app_worktrees___n____________history_id_BLOB_PRIMARY_KEY_NOT_NULL__n____________repository_id_BLOB_NOT_NULL__n____________cloud_worktree_id_TEXT_UNIQUE__n____________last_used_at_INTEGER__n____________state_BLOB__n____________CHECK___last_used_at_IS_NULL_____state_IS_NULL___n_________history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE_app_worktrees_SET_state___NULL__last_used_at___NULL_n_________WHERE_history_id_____AND_last_used_at_____AND_state____worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x11);
                  v34 = CONCAT62(v86,CONCAT11(v85,v15));
                  v33 = CONCAT71(v88,v87) as *mut i64;
                  v31 = v33;
                  if v34 == -2 {
                    /* kuna: unstructured goto to label_102f7584c */ panic!("kuna: unstructured goto to label_102f7584c");
                  }
                  if v34 != -1 {
                    __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v15,v33,CONCAT71(v90,v89));
                    if v15 != 1 { // branch-flip
                      v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity(v36,v30,&mut v26,CONCAT71(v90,v89),CONCAT44(v92,v91)) as *mut i64;
                      if v31 == core::ptr::null_mut__ {
                        if v34 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                        }
                        /* kuna: unstructured goto to label_102f75548 */ panic!("kuna: unstructured goto to label_102f75548");
                      }
                      v24._8_8_ = v39 as u64;
                    }
                    else {
                      v24._8_8_ = v39 as u64;
                      v31 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorE4fromCs22YO9kUvf1T_14worktree_mount(v85) as *mut i64;
                    }
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    }
                    /* kuna: unstructured goto to label_102f75854 */ panic!("kuna: unstructured goto to label_102f75854");
                  }
// label_102f75548:
                  v102 = v70;
                  v101 = v26;
                  v104 = v72;
                  v103 = v71;
                  v106 = v74;
                  v105 = v73;
                  v108 = v76;
                  v107 = v75;
                  v110 = v78;
                  v109 = v77;
                  v112 = v80;
                  v111 = v79;
                  v114 = v82;
                  v113 = v81;
                  v86 = (CONCAT44(v57,v16) >> 0x10) as [u8; 6];
                  v85 = ((v16 as u32) >> 8) as u8;
                  v15 = v16 as u8;
                  v88 = v59;
                  v87 = v58;
                  v90 = v61;
                  v89 = v60;
                  v92 = ((v62 as [u8; 7]) >> 0x18) as u32;
                  v91 = CONCAT71(v62,v22) as u32;
                  v96 = v65;
                  v95 = v64;
                  v94 = v63;
                  v93 = v28;
                  v100 = v69;
                  v99 = v68;
                  v98 = v67;
                  v97 = v66;
                  v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency(v36,v35,v30[8],&mut v15,a1) as *mut i64;
                  if v31 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_102f75898 */ panic!("kuna: unstructured goto to label_102f75898");
                  }
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&mut v18);
                  v31 = v39;
                  if !(v39 != v32) {
                    break;
                  }
                }
                v39 = v32;
// label_102f755b8:
                v24._8_8_ = v39 as u64;
              }
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
              v34 = *v25;
              *v25 = v34 + -1;
              if v34 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v25);
              }
              v5._0_16_ = (*(v30[8] as *mut *const ()))(v36,_DROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x1f,8,0);
              if SUB168(v5._0_16_,0) == 1 {
                return SUB168(v5._0_16_,8);
              }
            }
            __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state(&mut v15,v36,v38);
            v31 = CONCAT62(v86,CONCAT11(v85,v15)) as *mut i64;
            if v31 == core::ptr::null_mut__ {
              return CONCAT71(v88,v87) as *mut i64;
            }
            v61 = v90;
            v60 = v89;
            v62 = (CONCAT44(v92,v91) >> 8) as [u8; 7];
            v22 = v91 as u8;
            v63 = v94;
            v28 = v93;
            v65 = v96;
            v64 = v95;
            v67 = v98;
            v66 = v97;
            v69 = v100;
            v68 = v99;
            v57 = ((v86 as [u8; 6]) >> 0x10) as u32;
            v16 = v31 as i32;
            v59 = v88;
            v58 = v87;
            v38 = v31 as i64 + (CONCAT71(v88,v87) as *mut i64) as i64 + 1;
            v34 = *v31;
            v37 = CONCAT17(-(0 <= v34),CONCAT16(-(b'\0' <= (((v34 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v34 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v34 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v34 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v34 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v34 as u64) >> 8) as u8)),-(b'\0' <= (v34 as u8))))))))) & 0x8080808080808080;
            v88 = (v37 >> 8) as [u8; 7];
            v87 = v37 as u8;
            v90 = ((&mut v31[1] as u64) >> 8) as [u8; 7];
            v89 = &mut v31[1] as u8;
            v94 = v62;
            v93 = v22;
            loop {
              loop {
                v92 = ((v38 as u64) >> 0x20) as u32;
                v91 = v38 as u32;
                v5._0_16_ = __RNvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_4IterNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBM_19WorktreeMountRecordENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextBM_(&mut v15);
                v34 = SUB168(v5._0_16_,8);
                v38 = CONCAT44(v92,v91);
                if SUB168(v5._0_16_,0) == 0 {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBR_(&mut v16);
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v28);
                  return __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v36,v30,_worktree_mount_schema_versionSELECT_history_id__repository_id__cloud_worktree_id_FROM_app_worktree_historiesSELECT_history_id__timeline_id__last_used_at__state_FROM_app_retained_worktrees_n_____________ORDER_BY_history_id__timeline_idDROP_TABLE_app_retained_worktreesDROP_TABLE_app_worktree_historiesSELECT_history_id__timeline_id__cloud_worktree_id__state_FROM_app_shared_worktrees_ORDER_BY_history_id__timeline_idDROP_TABLE_app_shared_worktreeslegacy_registry_key_does_not_match_its_stublast_used_atretained_worktree_key_does_not_match_its_stublegacy_worktree_registry_reappeared_after_migration__update_Delta_before_continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa_Display_implementation_returned_an_error_unexpectedlyErrorKeyleaf_decordotted_decor_,0x1d,3) as *mut i64;
                }
                if !(*((v34 + 200) as *mut u8) == 0x2) {
                  break;
                }
              }
              v17 = *((v34 + 0x100) as *mut i64);
              v42 = *((v34 + 0x108) as *mut *mut i64);
              v5._0_16_ = *((v34 + 0x138) as *mut [u8; 16]);
              v51 = SUB168(v5._0_16_,8);
              v50 = SUB164(v5._0_16_,4);
              v49 = SUB162(v5._0_16_,2);
              v48 = SUB161(v5._0_16_,1);
              v18 = SUB161(v5._0_16_,0);
              v31 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,&mut v17,&mut v18) as *mut i64;
              v38 = CONCAT44(v92,v91);
              if !(v31 == core::ptr::null_mut__) {
                break;
              }
            }
            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBR_(&mut v16);
            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v28);
            return v31;
          }
        }
      }
    }
  }
  return CONCAT71(v88,v87) as *mut i64;
}

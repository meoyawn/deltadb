// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::jujutsu_mount::JujutsuMount>::new
// Address: 0x102fcb3a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs22YO9kUvf1T_14worktree_mount13jujutsu_mountNtB4_12JujutsuMount3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: *mut u64)
{
  let mut v1: *mut [u8; 16]; // x0 | x25
  let mut v2: [u8; 16]; // d0 | q0
  let mut v3: u64; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
  if v1 != core::ptr::null_mut__ {
    v2._8_8_ = 1;
    v2._0_8_ = 1;
    *v1 = v2._0_16_;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(a0,a3,a4);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(a0 as i64 + 0x18,a3,a4,__jjEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finisheduser_nameuser_emailsigning_backendsigning_keyrevset_aliases___trunk______remote_exact_local__colocatestruct_MirroredRepositoryConfigstruct_SigningConfigstruct_RevsetAliasesstruct_UserConfiga_Display_implementation_returned_an_error_unexpectedlyErrorPoisonErrorat_least_self_has_to_be_reallocatedinternal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueordered_parent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__stack_frames_must_be_internal_nodesBTreeCursor::start_called_before_initializationparent_tracking_is_not_enabled_for_this_treeinternal_error__entered_unreachable_code__prev___ascent_should_land_on_internal_nodesinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsRightBTreeNodeIdinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_,3);
    *((a0 as i64 + 0x50) as *mut u64) = a2;
    *((a0 as i64 + 0x58) as *mut *mut [u8; 16]) = v1;
    *((a0 as i64 + 0x60) as *mut u64) = 0x109685658;
    v3 = a5[1];
    *((a0 as i64 + 0x30) as *mut u64) = *a5;
    *((a0 as i64 + 0x38) as *mut u64) = v3;
    *((a0 as i64 + 0x40) as *mut u64) = a5[2];
    *((a0 as i64 + 0x48) as *mut u64) = a1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

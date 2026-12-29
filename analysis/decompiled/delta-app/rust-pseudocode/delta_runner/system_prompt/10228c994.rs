// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::system_prompt::thread_request_context
// Address: 0x10228c994; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner13system_prompt22thread_request_context(mut a0: *mut (), mut a1: i64, mut a2: u64, mut a3: *mut u8)
{
  let mut v1: u8; // w8
  let mut v2: i64; // stack - 0x68 | x0
  let mut v3: i64; // stack - 0x58 | x1 | x22
  let mut v4: *mut i64; // stack - 0x40 | x8
  let mut v5: *mut u64; // stack - 0x50 | x0
  let mut v6: u8; // w20
  let mut v7: i64; // stack - 0x48 | x20
  let mut v8: i64; // stack - 0x58 | x22
  let mut v9: u64; // stack - 0x60 | x1
  let mut v10: [u8; 16]; // q0 | stack - 0x48 | stack - 0x50 | stack - 0x80 | x20 | x8
  let mut v11: *mut *const (); // stack - 0x38
  
  if ((a3 != core::ptr::null_mut__ && (v1 = *a3, v1 != b'\0')) && (a1 != 0)) {
    v3 = 0;
    v10._0_16_ = ZEXT816(1);
    v4 = &mut v2;
    v11 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs9gzNNEMJy83_12delta_runner;
    v2 = a1;
    v9 = a2;
    __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v3,0x109616660,0x107e081b2,&mut v4);
    v8 = v3;
    if v1 == 0x1 {
      v7 = v10._8_8_;
      if ((v3 - v10._8_8_) as u64) < 0x132 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v3,v10._8_8_,0x132,1,1);
        v7 = v10._8_8_;
      }
      v8 = v3;
      memcpy((v10._0_8_ + v7) as *mut (),___Only_include_the_link_when_the_pull_request_s__base__repository_is_private__Verify_with__gh_repo_view__owner___repo____json_visibility__immediately_before_creating_the_PR__The_base_repository_may_be_a_public_upstream_even_when__origin__is_a_private_fork__so_check_the_repository_the_PR_actually_targets__n_n___Agent_Skills_n_nYou_have_access_to_the_following_Skills___modular_capabilities_that_provide_specialized_instructions_for_specific_tasks__When_a_user_s_request_matches_a_Skill_s_description__use_the__skill__tool_to_retrieve_the_full_instructions__Only_invoke_skills_listed_here__prior_skill_invocations_or_references_in_other_instructions_do_not_establish_availability__n_n_available_skills__n___skill__nbuiltinglobalproject____skill__n__available_skills__n_nTo_use_a_Skill__n1__Identify_when_a_user_s_request_matches_a_Skill_s_description_n2__Use_the__skill__tool_with_the_Skill_s___name___to_get_detailed_instructions__Always_include___worktree___when_the_catalog_entry_has_a___worktree___field__n________3__Follow_the_instructions_in_the_Skill_n________4__If_the_Skill_references_additional_files_scripts__paths_resolve_relative_to_the_Skill_s_directory__the_parent_of___source_path_____For_skills_with_source_project__use__read_file__for_reading_files_and_use__terminal__for_running_scripts__For_skills_with_source_global__always_use_the_terminal_to_interact_with_additional_files__nWebSearchSchemaThreadSchema_,0x132);
      v10._8_8_ = v7 + 0x132;
    }
    if v8 != -1 {
      v6 = 0;
      v3 = v8;
      /* kuna: unstructured goto to label_10228cab8 */ panic!("kuna: unstructured goto to label_10228cab8");
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x83,1) as *mut u64;
  if v5 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x83); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *((v5 as i64 + 0x7f) as *mut u32) = 0xa2e6b6e;
  v5[8] = dat_107e02de5;
  v5[9] = dat_107e02ded;
  v5[10] = dat_107e02df5;
  v5[0xb] = dat_107e02dfd;
  v5[0xc] = dat_107e02e05;
  v5[0xd] = dat_107e02e0d;
  v5[0xe] = dat_107e02e15;
  v5[0xf] = dat_107e02e1d;
  *v5 = dat_107e02da5;
  v5[1] = dat_107e02dad;
  v5[2] = dat_107e02db5;
  v5[3] = dat_107e02dbd;
  *(&mut v5[4] as *mut [u8; 16]) = dat_107e02dc5;
  v5[6] = dat_107e02dd5;
  v5[7] = dat_107e02ddd;
  v3 = 0x83;
  v6 = 1;
  v10._8_8_ = 0x83;
  v10._0_8_ = v5 as u64;
// label_10228cab8:
  v4 = &mut v3;
  v11 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x107e080b8,&mut v4);
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10._0_8_,v3,1);
  }
  *((a0 as i64 + 0x18) as *mut u8) = v6;
  return;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::unavailable_worktree_label_error::<core::iter::adapters::copied::Copied<indexmap::map::iter::Keys<deltadb::worktree::WorktreeLabel, core::result::Result<deltadb::client::Replica<deltadb::worktree::Worktree>, alloc::sync::Arc<anyhow::Error>>>>>
// Address: 0x106e17d54; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCsjRfj4QlNGuc_5tools32unavailable_worktree_label_errorINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB13_6result6ResultINtNtB2A_6client7ReplicaNtB2y_8WorktreeEINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEB2_(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) -> u64
{
  let mut v1: i64; // stack - 0x48 | x8
  let mut v2: u64; // stack - 0x68 | x0 | x1 | x19
  let mut v3: i64; // stack - 0x98 | x1
  let mut v4: [u8; 24]; // stack - 0x80
  let mut v5: u64; // x0 | x19
  let mut v6: i64; // stack - 0x38 | x21
  let mut v7: *mut u64; // x22
  let mut v8: u64; // stack - 0x90 | x8
  let mut v9: i64; // stack - 0x88 | x8
  let mut v10: *mut *const (); // stack - 0x60
  let mut v11: *mut i64; // stack - 0x58 | x8
  let mut v12: *mut *const (); // stack - 0x50
  let mut v13: i64; // stack - 0x40 | x20
  let mut v14: i64; // stack - 0x38 | x21
  
  v2 = a1;
  v10 = a2 as *mut *const ();
  v11 = a3 as *mut i64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1I_6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1M_6result6ResultINtNtB3A_6client7ReplicaNtB3y_8WorktreeEINtNtB6_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENCINvCsjRfj4QlNGuc_5tools28describe_available_worktreesB2r_E0EE9from_iterB6e_(&mut v1,&mut v2);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(&mut v3,v13,v14,___No_Delta_worktrees_are_attached_to_this_thread__This_tool_operates_only_within_an_attached_worktree__project_files_must_be_attached_as_a_Delta_worktree_to_use_it_failed_to_set_parser_languagetree_sitter_parser_returned_no_treetools_,2);
  if v14 != 0 {
    v7 = (v13 + 8) as *mut u64;
    v6 = v14;
    loop {
      if v7[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v7,v7[-1],1);
      }
      v7 = &mut v7[3];
      v6 -= 1;
      if !(v6 != 0) {
        break;
      }
    }
  }
  if v1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v1 * 0x18,8);
  }
  if v9 != 0 { // branch-flip
    v11 = &mut v3;
    v12 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v5 = 0x1093ab1e4;
  }
  else {
    v11 = 0x109699c40 as *mut i64;
    v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
    v5 = 0x1093ab19b;
  }
  v10 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v2 = a0;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,v5,&mut v2);
  v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(v4);
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
  }
  return v5;
}

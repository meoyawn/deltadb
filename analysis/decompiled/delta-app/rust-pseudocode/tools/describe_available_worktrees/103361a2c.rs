// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::describe_available_worktrees::<core::iter::adapters::copied::Copied<indexmap::map::iter::Keys<deltadb::worktree::WorktreeLabel, core::result::Result<deltadb::client::Replica<deltadb::worktree::Worktree>, alloc::sync::Arc<anyhow::Error>>>>>
// Address: 0x103361a2c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCsjRfj4QlNGuc_5tools28describe_available_worktreesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtBZ_6result6ResultINtNtB2w_6client7ReplicaNtB2u_8WorktreeEINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEB2_(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x60 | x8
  let mut v2: u64; // stack - 0x48 | x1
  let mut v3: i64; // stack - 0x50 | x20
  let mut v4: *mut u64; // x21
  let mut v5: i64; // stack - 0x58 | x19
  let mut v6: i64; // stack - 0x50 | x20
  let mut v7: u64; // stack - 0x40 | x2
  let mut v8: u64; // stack - 0x38 | x3
  
  v2 = a1;
  v7 = a2;
  v8 = a3;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1I_6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1M_6result6ResultINtNtB3A_6client7ReplicaNtB3y_8WorktreeEINtNtB6_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENCINvCsjRfj4QlNGuc_5tools28describe_available_worktreesB2r_E0EE9from_iterB6e_(&mut v1,&mut v2);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(a0,v5,v6,___No_Delta_worktrees_are_attached_to_this_thread__This_tool_operates_only_within_an_attached_worktree__project_files_must_be_attached_as_a_Delta_worktree_to_use_it_failed_to_set_parser_languagetree_sitter_parser_returned_no_treetools_,2);
  if v6 != 0 {
    v4 = (v5 + 8) as *mut u64;
    v3 = v6;
    loop {
      if v4[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v4,v4[-1],1);
      }
      v4 = &mut v4[3];
      v3 -= 1;
      if !(v3 != 0) {
        break;
      }
    }
  }
  if v1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1 * 0x18,8);
  return;
}

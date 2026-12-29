// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::describe_available_worktrees::<core::iter::adapters::copied::Copied<indexmap::map::iter::Keys<deltadb::worktree::WorktreeLabel, core::result::Result<deltadb::client::Replica<deltadb::worktree::Worktree>, alloc::sync::Arc<anyhow::Error>>>>>
// Address: 0x103361a2c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvCsjRfj4QlNGuc_5tools28describe_available_worktreesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtBZ_6result6ResultINtNtB2w_6client7ReplicaNtB2u_8WorktreeEINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEB2_(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3) // return-dupe
{
  long v1; // stack - 0x60 | x8
  unsigned long v2; // stack - 0x48 | x1
  long v3; // stack - 0x50 | x20
  unsigned long *v4; // x21
  long v5; // stack - 0x58 | x19
  long v6; // stack - 0x50 | x20
  unsigned long v7; // stack - 0x40 | x2
  unsigned long v8; // stack - 0x38 | x3
  
  v2 = a1;
  v7 = a2;
  v8 = a3;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1I_6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1M_6result6ResultINtNtB3A_6client7ReplicaNtB3y_8WorktreeEINtNtB6_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENCINvCsjRfj4QlNGuc_5tools28describe_available_worktreesB2r_E0EE9from_iterB6e_(&v1,&v2);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(a0,v5,v6,", No Delta worktrees are attached to this thread. This tool operates only within an attached worktree; project files must be attached as a Delta worktree to use it.failed to set parser languagetree-sitter parser returned no treetools",2);
  if (v6) {
    v4 = (unsigned long *)(v5 + 8);
    v3 = v6;
    do {
      if (v4[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v4,v4[-1],1);
      v4 = &v4[3];
      v3 -= 1;
    } while (v3);
  }
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1 * 0x18,8);
  return;
}

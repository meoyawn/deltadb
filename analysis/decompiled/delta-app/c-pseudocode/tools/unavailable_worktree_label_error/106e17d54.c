// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::unavailable_worktree_label_error::<core::iter::adapters::copied::Copied<indexmap::map::iter::Keys<deltadb::worktree::WorktreeLabel, core::result::Result<deltadb::client::Replica<deltadb::worktree::Worktree>, alloc::sync::Arc<anyhow::Error>>>>>
// Address: 0x106e17d54; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RINvCsjRfj4QlNGuc_5tools32unavailable_worktree_label_errorINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB13_6result6ResultINtNtB2A_6client7ReplicaNtB2y_8WorktreeEINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEB2_(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3)
{
  long v1; // stack - 0x48 | x8
  unsigned long v2; // stack - 0x68 | x0 | x1 | x19
  long v3; // stack - 0x98 | x1
  char v4 [24]; // stack - 0x80
  unsigned long v5; // x0 | x19
  long v6; // stack - 0x38 | x21
  unsigned long *v7; // x22
  unsigned long v8; // stack - 0x90 | x8
  long v9; // stack - 0x88 | x8
  void *v10; // stack - 0x60
  long *v11; // stack - 0x58 | x8
  void *v12; // stack - 0x50
  long v13; // stack - 0x40 | x20
  long v14; // stack - 0x38 | x21
  
  v2 = a1;
  v10 = (void *)a2;
  v11 = (long *)a3;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtB6_6string6StringEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1I_6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1M_6result6ResultINtNtB3A_6client7ReplicaNtB3y_8WorktreeEINtNtB6_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENCINvCsjRfj4QlNGuc_5tools28describe_available_worktreesB2r_E0EE9from_iterB6e_(&v1,&v2);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(&v3,v13,v14,", No Delta worktrees are attached to this thread. This tool operates only within an attached worktree; project files must be attached as a Delta worktree to use it.failed to set parser languagetree-sitter parser returned no treetools",2);
  if (v14) {
    v7 = (unsigned long *)(v13 + 8);
    v6 = v14;
    do {
      if (v7[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v7,v7[-1],1);
      v7 = &v7[3];
      v6 -= 1;
    } while (v6);
  }
  if (v1)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v1 * 0x18,8);
  if (v9) { // branch-flip
    v11 = &v3;
    v12 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v5 = 0x1093ab1e4;
  }
  else {
    v11 = (long *)0x109699c40;
    v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
    v5 = 0x1093ab19b;
  }
  v10 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v2 = a0;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,v5,&v2);
  v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(v4);
  if (v3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
  return v5;
}

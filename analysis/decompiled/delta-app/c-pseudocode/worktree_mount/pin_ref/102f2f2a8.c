// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::pin_ref
// Address: 0x102f2f2a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount7pin_ref(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3) // return-dupe
{
  long v1; // stack - 0x90 | x1
  char *v2; // sp | stack - 0x60 | x8
  long v3; // stack - 0x78 | x1
  long *v4; // stack - 0x50 | x22
  unsigned long *v5; // x23
  unsigned long v6; // stack - 0x88
  unsigned long v7; // stack - 0x70
  void *v8; // stack - 0x58 | x21
  long *v9; // stack - 0x50 | x22 | x8
  void *v10; // stack - 0x48
  
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapNtNtCsbDOmPPY3Dh7_4path8rel_path17RelPathComponentsNvCs22YO9kUvf1T_14worktree_mount20escape_ref_componentEE9from_iterB3w_(&v2);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs22YO9kUvf1T_14worktree_mount(&v3,v8,v9,0x107e6a6f2,1);
  if (v9) {
    v5 = &((unsigned long *)v8)[1];
    v4 = v9;
    do {
      if (v5[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v5,v5[-1],1);
      v5 = &v5[3];
      v4 = (long)((long)v4 + -1);
    } while (v4);
  }
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,(long)v2 * 0x18,8);
  v2 = (long *)0x10967f868;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
  v9 = &v3;
  v10 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v1,0x1093a2ea1,&v2);
  if (v3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
  v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v10 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb3gitNtB5_9CommitOidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v2 = &v1;
  v9 = (long *)a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x109358348,&v2);
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1,1);
  return;
}

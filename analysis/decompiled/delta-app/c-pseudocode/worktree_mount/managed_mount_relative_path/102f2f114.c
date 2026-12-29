// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::managed_mount_relative_path
// Address: 0x102f2f114; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount27managed_mount_relative_path(unsigned long *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4)
{
  unsigned long v1; // d0 | stack - 0x68
  long v2; // stack - 0x50 | x0 | x1
  long v3; // stack - 0x38 | x0
  long v4; // stack - 0x50 | x0
  unsigned __int128 v5; // x1:x0
  unsigned long v6; // q0 | stack - 0x60
  unsigned long v7; // stack - 0x58 | x8
  unsigned long v8; // stack - 0x48 | x20
  unsigned long v9; // stack - 0x40 | x2
  
  v1 = 0;
  v6 = 1;
  v7 = 0;
  v5 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name();
  if (SUB168(v5,0)) { // branch-flip
    v4 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&v1,SUB168(v5,0),SUB168(v5,8));
    if (!v4) {
      __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(&v2,a3,a4);
      v3 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&v1,v8,v9);
      if (!v3) {
        if (1 <= v2)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2,1);
        *a0 = v1;
        a0[1] = v6;
        a0[2] = v7;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&v3,0x10967f9b0,0x10967f850); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v4 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("allocation directory has a nameallocation name is a valid path componentmount relative path has a leaf componentbumped mount name is a valid path componentJujutsu metadata component should be a valid relative pathgit common dir has no repository parentnamespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x1f,0x10967f8a8);
  }
  v2 = v4;
  v3 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("allocation name is a valid path componentmount relative path has a leaf componentbumped mount name is a valid path componentJujutsu metadata component should be a valid relative pathgit common dir has no repository parentnamespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x29,&v2,0x10967f9b0,0x10967f8c0);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&v3,0x10967f9b0,0x10967f850);
}

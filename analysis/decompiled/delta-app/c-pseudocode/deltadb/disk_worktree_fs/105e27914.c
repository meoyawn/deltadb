// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::disk_worktree_fs::RealFsDirectory>::new
// Address: 0x105e27914; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMNtCs3D23YHuNlAj_7deltadb16disk_worktree_fsNtB2_15RealFsDirectory3new(long *a0)
{
  unsigned long v1; // stack - 0x50 | x19 | x23
  long v2; // stack - 0x48 | x20 | x24
  unsigned long v3; // stack - 0x50 | x24
  char v4; // stack - 0x58
  unsigned long v5; // stack - 0x50 | x19 | x23 | x24 | x8
  unsigned long *v6; // x0 | x1 | x23
  unsigned long v7; // stack - 0x50 | x0 | x19 | x23
  char v8 [16]; // x1:x0 | x22
  long v9; // x21
  unsigned long v10; // x0 | x22
  char v11; // stack - 0x57
  char v12; // stack - 0x56
  undefined5 v13; // stack - 0x55
  long v14; // stack - 0x48 | x20 | x24
  
  v1 = a0[1];
  v2 = a0[2];
  v11 = 1;
  v4 = 0xff;
  v12 = 1;
  v6 = (unsigned long *)__RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&v4,v1,v2);
  if (v6) {
    if (*a0) { // branch-flip
      v10 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,*a0,1);
    }
    else {
      v10 = 1;
    }
    *(unsigned long *)&v8[8] = (unsigned long)v6; // return-dupe
    *(unsigned long *)v8 = v10;
    return *(unsigned __int128 *)v8;
  }
  __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(&v4,v1,v2);
  v7 = v5;
  v9 = CONCAT53(v13,CONCAT12(v12,CONCAT11(v11,v4)));
  if (v9 != -1) { // branch-flip
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v4,v5,v14);
    if (!CONCAT53(v13,CONCAT12(v12,CONCAT11(v11,v4)))) {
      v3 = v5;
      if (v9)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,1);
      v7 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtCs6SvTSpOxgPN_6anyhow5ErrorECs3D23YHuNlAj_7deltadb(0x29,v3);
      goto label_105e27a14;
    }
    if (*a0)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,*a0,1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
    v1 = v7;
    v2 = v14;
  }
  else {
label_105e27a14:
    v9 = *a0;
    if (2 <= (v7 & 3) - 2 && v7 & 3) { // branch-flip
      v5 = v7 - 1;
      v4 = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v5);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
    }
  }
  if (!v6)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v10 = 0;
  *v6 = 1;
  v6[1] = 1;
  v6[2] = v9;
  v6[3] = v1;
  v6[4] = v2;
  v6[5] = 3;
  *(unsigned long *)&v8[8] = (unsigned long)v6;
  *(unsigned long *)v8 = v10;
  return *(unsigned __int128 *)v8;
}
